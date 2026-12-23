#ifndef MN_ADV_MACOS_BRIDGE_H
#define MN_ADV_MACOS_BRIDGE_H

#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef void (*MN_ADVPurchaseBridgeFn)(const char * _Nonnull product_id);
typedef void (*MN_ADVRestoreBridgeFn)(void);

void mn_adv_macos_main(void);

void mn_adv_iap_register_bridge(
    MN_ADVPurchaseBridgeFn _Nullable purchase_fn,
    MN_ADVRestoreBridgeFn _Nullable restore_fn
);

/// Status codes: 0 = Purchased, 1 = Cancelled, 2 = Unavailable, other = Error.
void mn_adv_iap_on_result(const char * _Nonnull product_id, int32_t status);
void mn_adv_iap_on_restored(const char * _Nonnull products_csv);
void mn_adv_iap_on_price(
    const char * _Nonnull product_id,
    const char * _Nonnull formatted_price
);

void mn_adv_mobile_gamepad_connection(
    int32_t device_id,
    bool connected,
    const char * _Nullable name,
    int32_t vendor_id,
    int32_t product_id
);
void mn_adv_mobile_gamepad_button(int32_t device_id, int32_t button_code, float value);
void mn_adv_mobile_gamepad_axis(int32_t device_id, int32_t axis_code, float value);

#ifdef __cplusplus
}
#endif

#endif /* MN_ADV_MACOS_BRIDGE_H */
