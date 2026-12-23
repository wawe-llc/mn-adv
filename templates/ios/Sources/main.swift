import Foundation

// Register StoreKit 2 C-ABI callbacks and UIApplication lifecycle observers
// before handing control to winit's `UIApplicationMain` inside `mn_adv_ios_main()`.
MN_ADVStoreKitBridge.shared.registerCallbacksAndObservers()
MN_ADVGamepadBridge.shared.start()
mn_adv_ios_main()
