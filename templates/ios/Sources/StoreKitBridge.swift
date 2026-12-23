import AVFoundation
import Foundation
import StoreKit
import UIKit

private let statusPurchased: Int32 = 0
private let statusCancelled: Int32 = 1
private let statusUnavailable: Int32 = 2
private let statusError: Int32 = 3

private let allSkus: [String] = [
    "full_unlock",
    "dlc1",
    "dlc2",
    "dlc3",
    "dlc4",
    "season_pass",
]

private let cPurchaseCallback: MN_ADVPurchaseBridgeFn = { rawProductId in
    let productId = String(cString: rawProductId)
    Task { @MainActor in
        await MN_ADVStoreKitBridge.shared.launchPurchase(productId: productId)
    }
}

private let cRestoreCallback: MN_ADVRestoreBridgeFn = {
    Task { @MainActor in
        await MN_ADVStoreKitBridge.shared.restorePurchases()
    }
}

/// StoreKit 2 + AVAudioSession bridge for the Rust (`mn-adv-engine`) iOS runtime.
final class MN_ADVStoreKitBridge: @unchecked Sendable {
    static let shared = MN_ADVStoreKitBridge()

    private let lock = NSLock()
    private var productsById: [String: Product] = [:]
    private var started = false
    private var updatesTask: Task<Void, Never>?
    private var observers: [NSObjectProtocol] = []

    private init() {}

    func registerCallbacksAndObservers() {
        mn_adv_iap_register_bridge(cPurchaseCallback, cRestoreCallback)

        let center = NotificationCenter.default
        observers.append(
            center.addObserver(
                forName: UIApplication.didFinishLaunchingNotification,
                object: nil,
                queue: .main
            ) { [weak self] _ in
                self?.startIfNeeded()
            }
        )
        observers.append(
            center.addObserver(
                forName: UIApplication.didBecomeActiveNotification,
                object: nil,
                queue: .main
            ) { [weak self] _ in
                self?.configureAudioSession()
                Task {
                    if self?.cachedProduct("full_unlock") == nil {
                        await self?.loadProducts()
                    }
                    await self?.syncCurrentEntitlements(pushToRust: true)
                }
            }
        )
        observers.append(
            center.addObserver(
                forName: AVAudioSession.interruptionNotification,
                object: nil,
                queue: .main
            ) { [weak self] notification in
                guard
                    let userInfo = notification.userInfo,
                    let rawType = userInfo[AVAudioSessionInterruptionTypeKey] as? UInt,
                    let type = AVAudioSession.InterruptionType(rawValue: rawType),
                    type == .ended
                else { return }
                self?.configureAudioSession()
            }
        )
    }

    private func configureAudioSession() {
        let session = AVAudioSession.sharedInstance()
        do {
            try session.setCategory(.soloAmbient, mode: .default)
            try session.setActive(true)
        } catch {
            NSLog("MN_ADV audio session setup failed: %@", String(describing: error))
        }
    }

    private func startIfNeeded() {
        lock.lock()
        let alreadyStarted = started
        started = true
        lock.unlock()
        if alreadyStarted { return }

        configureAudioSession()

        updatesTask = Task.detached(priority: .background) { [weak self] in
            for await result in Transaction.updates {
                await self?.handleTransactionUpdate(result)
            }
        }

        Task {
            await loadProducts()
            await syncCurrentEntitlements(pushToRust: true)
        }
    }

    private func loadProducts() async {
        do {
            let loaded = try await Product.products(for: allSkus)
            lock.lock()
            for product in loaded {
                productsById[product.id] = product
            }
            lock.unlock()
            for product in loaded {
                pushPrice(product.id, product.displayPrice)
            }
        } catch {
            NSLog("MN_ADV StoreKit Product.products failed: %@", String(describing: error))
        }
    }

    private func cachedProduct(_ productId: String) -> Product? {
        lock.lock()
        defer { lock.unlock() }
        return productsById[productId]
    }

    private func handleTransactionUpdate(_ result: VerificationResult<Transaction>) async {
        switch result {
        case .verified(let transaction):
            if allSkus.contains(transaction.productID) {
                pushResult(transaction.productID, statusPurchased)
            }
            await transaction.finish()
        case .unverified(let transaction, let error):
            NSLog("MN_ADV unverified transaction %@: %@", transaction.productID, String(describing: error))
        }
    }

    private func syncCurrentEntitlements(pushToRust: Bool) async {
        var owned: [String] = []
        for await result in Transaction.currentEntitlements {
            if case .verified(let transaction) = result,
               transaction.revocationDate == nil,
               allSkus.contains(transaction.productID)
            {
                owned.append(transaction.productID)
            }
        }
        if pushToRust {
            let uniqueCsv = Array(Set(owned)).sorted().joined(separator: ",")
            pushRestored(uniqueCsv)
        }
    }

    @MainActor
    func launchPurchase(productId: String) async {
        var product = cachedProduct(productId)
        if product == nil {
            await loadProducts()
            product = cachedProduct(productId)
        }
        guard let product else {
            pushResult(productId, statusUnavailable)
            return
        }

        do {
            let result = try await product.purchase()
            switch result {
            case .success(let verification):
                switch verification {
                case .verified(let transaction):
                    await transaction.finish()
                    pushResult(productId, statusPurchased)
                case .unverified(_, let error):
                    NSLog("MN_ADV unverified purchase %@: %@", productId, String(describing: error))
                    pushResult(productId, statusError)
                }
            case .userCancelled:
                pushResult(productId, statusCancelled)
            case .pending:
                pushResult(productId, statusCancelled)
            @unknown default:
                pushResult(productId, statusError)
            }
        } catch {
            NSLog("MN_ADV StoreKit purchase error %@: %@", productId, String(describing: error))
            pushResult(productId, statusError)
        }
    }

    @MainActor
    func restorePurchases() async {
        do {
            try await AppStore.sync()
        } catch {
            NSLog("MN_ADV AppStore.sync failed: %@", String(describing: error))
        }
        await syncCurrentEntitlements(pushToRust: true)
    }

    private func pushResult(_ productId: String, _ status: Int32) {
        productId.withCString { cSku in
            mn_adv_iap_on_result(cSku, status)
        }
    }

    private func pushRestored(_ csv: String) {
        csv.withCString { cCsv in
            mn_adv_iap_on_restored(cCsv)
        }
    }

    private func pushPrice(_ productId: String, _ formattedPrice: String) {
        productId.withCString { cSku in
            formattedPrice.withCString { cPrice in
                mn_adv_iap_on_price(cSku, cPrice)
            }
        }
    }
}
