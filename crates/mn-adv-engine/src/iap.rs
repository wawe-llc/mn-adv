//! Android Google Play Billing bridge and cross-platform IAP outcome queue.
//!
//! On Android, the Kotlin `BillingBridge` registers C-ABI callbacks via
//! `mn_adv_android_register_billing_bridge` and forwards purchase/restore results
//! through `mn_adv_android_on_iap_result` / `mn_adv_android_on_iap_restored`.
//! On desktop with `--features android-iap`, `MN_ADV_ANDROID_IAP_SIMULATE=approve|cancel`
//! allows verifying the full paywall UX locally without Play Services.
use bevy::prelude::*;
use std::{
    collections::HashMap,
    ffi::{CStr, CString, c_char},
    sync::{LazyLock, Mutex},
};

pub const ANDROID_SKUS: [&str; 6] = [
    "full_unlock",
    "dlc1",
    "dlc2",
    "dlc3",
    "dlc4",
    "season_pass",
];

pub type PurchaseBridgeFn = extern "C" fn(*const c_char);
pub type RestoreBridgeFn = extern "C" fn();

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PurchaseOutcome {
    Purchased(String),
    Restored(Vec<String>),
    Cancelled(String),
    Unavailable(String),
    Error(String),
}

#[derive(Default)]
struct BridgeState {
    purchase_fn: Option<PurchaseBridgeFn>,
    restore_fn: Option<RestoreBridgeFn>,
}

static BRIDGE: LazyLock<Mutex<BridgeState>> = LazyLock::new(|| Mutex::new(BridgeState::default()));
static PENDING_OUTCOMES: LazyLock<Mutex<Vec<PurchaseOutcome>>> =
    LazyLock::new(|| Mutex::new(Vec::new()));
static PRODUCT_PRICES: LazyLock<Mutex<HashMap<String, String>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn is_known_sku(product_id: &str) -> bool {
    ANDROID_SKUS.contains(&product_id)
}

fn push_outcome(outcome: PurchaseOutcome) {
    if let Ok(mut queue) = PENDING_OUTCOMES.lock() {
        queue.push(outcome);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn mn_adv_android_register_billing_bridge(
    purchase_fn: Option<PurchaseBridgeFn>,
    restore_fn: Option<RestoreBridgeFn>,
) {
    if let Ok(mut bridge) = BRIDGE.lock() {
        bridge.purchase_fn = purchase_fn;
        bridge.restore_fn = restore_fn;
    }
}

/// Status codes delivered from Android `BillingBridge.kt`:
/// `0` = Purchased, `1` = Cancelled, `2` = Store unavailable, anything else = Error.
#[unsafe(no_mangle)]
pub extern "C" fn mn_adv_android_on_iap_result(product_id: *const c_char, status: i32) {
    if product_id.is_null() {
        return;
    }
    let sku = unsafe { CStr::from_ptr(product_id) }
        .to_string_lossy()
        .into_owned();
    let outcome = match status {
        0 if is_known_sku(&sku) => PurchaseOutcome::Purchased(sku),
        0 => PurchaseOutcome::Error(format!("unknown SKU: {sku}")),
        1 => PurchaseOutcome::Cancelled(sku),
        2 => PurchaseOutcome::Unavailable(sku),
        _ => PurchaseOutcome::Error(sku),
    };
    push_outcome(outcome);
}

#[unsafe(no_mangle)]
pub extern "C" fn mn_adv_android_on_iap_restored(products_csv: *const c_char) {
    if products_csv.is_null() {
        return;
    }
    let csv = unsafe { CStr::from_ptr(products_csv) }.to_string_lossy();
    let owned: Vec<String> = csv
        .split(',')
        .map(str::trim)
        .filter(|sku| is_known_sku(sku))
        .map(str::to_owned)
        .collect();
    push_outcome(PurchaseOutcome::Restored(owned));
}

#[unsafe(no_mangle)]
pub extern "C" fn mn_adv_android_on_iap_price(
    product_id: *const c_char,
    formatted_price: *const c_char,
) {
    if product_id.is_null() || formatted_price.is_null() {
        return;
    }
    let sku = unsafe { CStr::from_ptr(product_id) }
        .to_string_lossy()
        .trim()
        .to_owned();
    let price = unsafe { CStr::from_ptr(formatted_price) }
        .to_string_lossy()
        .trim()
        .to_owned();
    if is_known_sku(&sku) && !price.is_empty() {
        if let Ok(mut prices) = PRODUCT_PRICES.lock() {
            prices.insert(sku, price);
        }
    }
}

/// Platform-neutral C-ABI aliases used by the iOS StoreKit 2 bridge.
#[unsafe(no_mangle)]
pub extern "C" fn mn_adv_iap_register_bridge(
    purchase_fn: Option<PurchaseBridgeFn>,
    restore_fn: Option<RestoreBridgeFn>,
) {
    mn_adv_android_register_billing_bridge(purchase_fn, restore_fn);
}

#[unsafe(no_mangle)]
pub extern "C" fn mn_adv_iap_on_result(product_id: *const c_char, status: i32) {
    mn_adv_android_on_iap_result(product_id, status);
}

#[unsafe(no_mangle)]
pub extern "C" fn mn_adv_iap_on_restored(products_csv: *const c_char) {
    mn_adv_android_on_iap_restored(products_csv);
}

#[unsafe(no_mangle)]
pub extern "C" fn mn_adv_iap_on_price(product_id: *const c_char, formatted_price: *const c_char) {
    mn_adv_android_on_iap_price(product_id, formatted_price);
}

#[derive(Resource, Default)]
pub struct IapService {
    pub busy: bool,
    pub manual_restore_pending: bool,
}

impl IapService {
    pub fn request_purchase(&mut self, product_id: &str) {
        self.manual_restore_pending = false;
        if !is_known_sku(product_id) {
            push_outcome(PurchaseOutcome::Error(format!("unknown SKU: {product_id}")));
            return;
        }
        let bridge_fn = BRIDGE.lock().ok().and_then(|b| b.purchase_fn);
        if let Some(func) = bridge_fn {
            if let Ok(c_sku) = CString::new(product_id) {
                self.busy = true;
                func(c_sku.as_ptr());
                return;
            }
        }
        if cfg!(all(
            feature = "iap-paywall",
            any(debug_assertions, test),
            not(any(target_os = "android", target_os = "ios", feature = "mac-app-store"))
        )) {
            match std::env::var("MN_ADV_ANDROID_IAP_SIMULATE")
                .ok()
                .as_deref()
                .map(str::trim)
            {
                Some("approve") => {
                    push_outcome(PurchaseOutcome::Purchased(product_id.to_string()));
                    return;
                }
                Some("cancel") => {
                    push_outcome(PurchaseOutcome::Cancelled(product_id.to_string()));
                    return;
                }
                _ => {}
            }
        }
        push_outcome(PurchaseOutcome::Unavailable(product_id.to_string()));
    }

    pub fn request_restore(&mut self) {
        self.manual_restore_pending = true;
        let restore_fn = BRIDGE.lock().ok().and_then(|b| b.restore_fn);
        if let Some(func) = restore_fn {
            self.busy = true;
            func();
            return;
        }
        if cfg!(all(
            feature = "iap-paywall",
            any(debug_assertions, test),
            not(any(target_os = "android", target_os = "ios", feature = "mac-app-store"))
        )) {
            if matches!(
                std::env::var("MN_ADV_ANDROID_IAP_SIMULATE")
                    .ok()
                    .as_deref()
                    .map(str::trim),
                Some("approve")
            ) {
                push_outcome(PurchaseOutcome::Restored(vec!["full_unlock".into()]));
                return;
            }
        }
        push_outcome(PurchaseOutcome::Unavailable("restore".into()));
    }

    pub fn drain_outcomes(&mut self) -> Vec<PurchaseOutcome> {
        let mut drained = Vec::new();
        if let Ok(mut queue) = PENDING_OUTCOMES.lock() {
            std::mem::swap(&mut drained, &mut *queue);
        }
        if !drained.is_empty() {
            self.busy = false;
        }
        drained
    }

    pub fn display_price(&self, product_id: &str) -> Option<String> {
        PRODUCT_PRICES
            .lock()
            .ok()
            .and_then(|prices| prices.get(product_id).cloned())
    }
}

#[cfg(target_os = "android")]
mod jni_bridge {
    use super::{
        mn_adv_android_on_iap_price, mn_adv_android_on_iap_restored, mn_adv_android_on_iap_result,
        mn_adv_android_register_billing_bridge,
    };
    use jni::{
        JNIEnv, JavaVM,
        objects::{GlobalRef, JObject, JString, JValue},
        sys::jint,
    };
    use std::{
        ffi::{CStr, CString, c_char},
        sync::{LazyLock, Mutex},
    };

    struct JniBridgeTarget {
        vm: JavaVM,
        bridge: GlobalRef,
    }

    static JNI_BRIDGE: LazyLock<Mutex<Option<JniBridgeTarget>>> =
        LazyLock::new(|| Mutex::new(None));

    extern "C" fn jni_launch_purchase(product_id: *const c_char) {
        if product_id.is_null() {
            return;
        }
        let sku = unsafe { CStr::from_ptr(product_id) }
            .to_string_lossy()
            .into_owned();
        let Ok(guard) = JNI_BRIDGE.lock() else {
            return;
        };
        let Some(target) = guard.as_ref() else {
            if let Ok(c_sku) = CString::new(sku) {
                mn_adv_android_on_iap_result(c_sku.as_ptr(), 2);
            }
            return;
        };
        let Ok(mut env) = target.vm.attach_current_thread() else {
            return;
        };
        let Ok(j_sku) = env.new_string(&sku) else {
            return;
        };
        let obj = target.bridge.as_obj();
        if let Err(err) = env.call_method(
            obj,
            "launchPurchase",
            "(Ljava/lang/String;)V",
            &[JValue::Object(&j_sku)],
        ) {
            bevy::log::error!("BillingBridge.launchPurchase JNI call failed: {err}");
            if let Ok(c_sku) = CString::new(sku) {
                mn_adv_android_on_iap_result(c_sku.as_ptr(), 3);
            }
        }
    }

    extern "C" fn jni_restore_purchases() {
        let Ok(guard) = JNI_BRIDGE.lock() else {
            return;
        };
        let Some(target) = guard.as_ref() else {
            if let Ok(empty) = CString::new("") {
                mn_adv_android_on_iap_restored(empty.as_ptr());
            }
            return;
        };
        let Ok(mut env) = target.vm.attach_current_thread() else {
            return;
        };
        let obj = target.bridge.as_obj();
        if let Err(err) = env.call_method(obj, "restorePurchases", "()V", &[]) {
            bevy::log::error!("BillingBridge.restorePurchases JNI call failed: {err}");
            if let Ok(empty) = CString::new("") {
                mn_adv_android_on_iap_restored(empty.as_ptr());
            }
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_wawe_mn_adv_MainActivity_nativeAttachBillingBridge<'local>(
        env: JNIEnv<'local>,
        _activity: JObject<'local>,
        bridge: JObject<'local>,
    ) {
        let Ok(vm) = env.get_java_vm() else {
            return;
        };
        let Ok(global) = env.new_global_ref(bridge) else {
            return;
        };
        if let Ok(mut guard) = JNI_BRIDGE.lock() {
            *guard = Some(JniBridgeTarget { vm, bridge: global });
        }
        mn_adv_android_register_billing_bridge(Some(jni_launch_purchase), Some(jni_restore_purchases));
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_wawe_mn_adv_MainActivity_nativeDetachBillingBridge<'local>(
        _env: JNIEnv<'local>,
        _activity: JObject<'local>,
    ) {
        mn_adv_android_register_billing_bridge(None, None);
        if let Ok(mut guard) = JNI_BRIDGE.lock() {
            *guard = None;
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_wawe_mn_adv_BillingBridge_nativeOnPurchaseResult<'local>(
        mut env: JNIEnv<'local>,
        _bridge: JObject<'local>,
        product_id: JString<'local>,
        status: jint,
    ) {
        let Ok(sku) = env.get_string(&product_id) else {
            return;
        };
        let sku: String = sku.into();
        if let Ok(c_sku) = CString::new(sku) {
            mn_adv_android_on_iap_result(c_sku.as_ptr(), status);
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_wawe_mn_adv_BillingBridge_nativeOnPurchasesRestored<'local>(
        mut env: JNIEnv<'local>,
        _bridge: JObject<'local>,
        products_csv: JString<'local>,
    ) {
        let Ok(csv) = env.get_string(&products_csv) else {
            return;
        };
        let csv: String = csv.into();
        if let Ok(c_csv) = CString::new(csv) {
            mn_adv_android_on_iap_restored(c_csv.as_ptr());
        }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_wawe_mn_adv_BillingBridge_nativeOnProductPrice<'local>(
        mut env: JNIEnv<'local>,
        _bridge: JObject<'local>,
        product_id: JString<'local>,
        formatted_price: JString<'local>,
    ) {
        let Ok(sku) = env.get_string(&product_id) else {
            return;
        };
        let Ok(price) = env.get_string(&formatted_price) else {
            return;
        };
        let sku: String = sku.into();
        let price: String = price.into();
        if let (Ok(c_sku), Ok(c_price)) = (CString::new(sku), CString::new(price)) {
            mn_adv_android_on_iap_price(c_sku.as_ptr(), c_price.as_ptr());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static TEST_LOCK: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));

    #[test]
    fn allowlist_matches_six_frozen_skus() {
        for sku in ["full_unlock", "dlc1", "dlc2", "dlc3", "dlc4", "season_pass"] {
            assert!(is_known_sku(sku));
        }
        assert!(!is_known_sku("unknown_sku"));
        assert!(!is_known_sku(""));
    }

    #[test]
    fn c_abi_callbacks_deliver_purchase_and_filtered_restore_outcomes() {
        let _guard = TEST_LOCK.lock().unwrap();
        let mut service = IapService::default();
        let _ = service.drain_outcomes();

        let sku = CString::new("full_unlock").unwrap();
        mn_adv_android_on_iap_result(sku.as_ptr(), 0);
        mn_adv_android_on_iap_result(sku.as_ptr(), 1);
        let csv = CString::new("full_unlock, invalid_sku, dlc1").unwrap();
        mn_adv_android_on_iap_restored(csv.as_ptr());

        assert_eq!(
            service.drain_outcomes(),
            vec![
                PurchaseOutcome::Purchased("full_unlock".into()),
                PurchaseOutcome::Cancelled("full_unlock".into()),
                PurchaseOutcome::Restored(vec!["full_unlock".into(), "dlc1".into()]),
            ]
        );
    }

    #[test]
    fn unbridged_purchase_reports_unavailable_unless_unknown() {
        let _guard = TEST_LOCK.lock().unwrap();
        mn_adv_android_register_billing_bridge(None, None);
        let mut service = IapService::default();
        let _ = service.drain_outcomes();

        if std::env::var_os("MN_ADV_ANDROID_IAP_SIMULATE").is_none() {
            service.request_purchase("full_unlock");
            assert_eq!(
                service.drain_outcomes(),
                vec![PurchaseOutcome::Unavailable("full_unlock".into())]
            );
        }

        service.request_purchase("bogus");
        assert!(matches!(
            service.drain_outcomes().as_slice(),
            [PurchaseOutcome::Error(_)]
        ));
    }

    #[test]
    fn c_abi_price_callback_stores_known_sku_formatted_prices() {
        let _guard = TEST_LOCK.lock().unwrap();
        let sku = CString::new("full_unlock").unwrap();
        let price = CString::new("¥480").unwrap();
        mn_adv_android_on_iap_price(sku.as_ptr(), price.as_ptr());

        let unknown = CString::new("bogus").unwrap();
        mn_adv_android_on_iap_price(unknown.as_ptr(), price.as_ptr());

        let empty = CString::new("   ").unwrap();
        let dlc = CString::new("dlc1").unwrap();
        mn_adv_android_on_iap_price(dlc.as_ptr(), empty.as_ptr());

        let service = IapService::default();
        assert_eq!(service.display_price("full_unlock").as_deref(), Some("¥480"));
        assert_eq!(service.display_price("bogus"), None);
        assert_eq!(service.display_price("dlc1"), None);
    }

    #[test]
    fn platform_neutral_iap_aliases_forward_prices_and_outcomes() {
        let _guard = TEST_LOCK.lock().unwrap();
        mn_adv_iap_register_bridge(None, None);
        let mut service = IapService::default();
        let _ = service.drain_outcomes();

        let sku = CString::new("dlc2").unwrap();
        let price = CString::new("$2.99").unwrap();
        mn_adv_iap_on_price(sku.as_ptr(), price.as_ptr());
        assert_eq!(service.display_price("dlc2").as_deref(), Some("$2.99"));

        mn_adv_iap_on_result(sku.as_ptr(), 0);
        let csv = CString::new("full_unlock, dlc2").unwrap();
        mn_adv_iap_on_restored(csv.as_ptr());
        assert_eq!(
            service.drain_outcomes(),
            vec![
                PurchaseOutcome::Purchased("dlc2".into()),
                PurchaseOutcome::Restored(vec!["full_unlock".into(), "dlc2".into()]),
            ]
        );
    }
}
