import Foundation

// Register StoreKit 2 C-ABI callbacks and NSApplication lifecycle observers
// before handing control to winit's NSApplication run loop inside `mn_adv_macos_main()`.
MN_ADVStoreKitBridge.shared.registerCallbacksAndObservers()
MN_ADVGamepadBridge.shared.start()
mn_adv_macos_main()
