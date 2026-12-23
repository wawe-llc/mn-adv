//! Build-mode switches for the mn-adv engine.

#[derive(bevy::prelude::Resource)]
pub struct SteamStatus {
    pub initialized: bool,
    pub read_only: bool,
}

pub const fn is_demo() -> bool {
    cfg!(feature = "demo") || crate::model::project_demo_mode()
}

pub const fn test_menu_enabled() -> bool {
    cfg!(feature = "test-menu") && !cfg!(feature = "demo")
}

pub const fn apple_store_iap_enabled() -> bool {
    cfg!(any(target_os = "ios", feature = "mac-app-store"))
}

pub const fn live2d_settings_enabled() -> bool {
    !cfg!(any(target_os = "android", target_os = "ios", feature = "mac-app-store"))
}

pub const fn iap_paywall_enabled() -> bool {
    cfg!(feature = "iap-paywall")
        || cfg!(any(target_os = "android", target_os = "ios", feature = "mac-app-store"))
}

pub const fn character_mouth_animation_enabled() -> bool {
    false
}

pub fn is_steam_deck() -> bool {
    std::env::var("SteamDeck").is_ok_and(|v| v == "1")
        || std::env::var("STEAM_DECK").is_ok_and(|v| v == "1")
}

pub fn desktop_display_settings_enabled() -> bool {
    !cfg!(any(target_os = "android", target_os = "ios"))
}

pub const fn save_directory() -> &'static str {
    if cfg!(feature = "steam-demo") {
        "mn-adv-steam-demo"
    } else if cfg!(feature = "demo") {
        "mn-adv-demo"
    } else {
        crate::model::project_save_dir()
    }
}

pub const fn window_title() -> &'static str {
    crate::model::project_title()
}

pub const fn project_iap_product_id() -> &'static str {
    crate::model::project_iap_product_id()
}
