plugins {
    id("com.android.asset-pack")
}

assetPack {
    packName.set("asset_pack_runtime")
    dynamicDelivery {
        deliveryType.set("install-time")
    }
}
