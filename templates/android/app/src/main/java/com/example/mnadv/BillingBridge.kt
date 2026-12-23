package com.example.mnadv

import android.app.Activity
import android.util.Log
import com.android.billingclient.api.AcknowledgePurchaseParams
import com.android.billingclient.api.BillingClient
import com.android.billingclient.api.BillingClientStateListener
import com.android.billingclient.api.BillingFlowParams
import com.android.billingclient.api.BillingResult
import com.android.billingclient.api.PendingPurchasesParams
import com.android.billingclient.api.ProductDetails
import com.android.billingclient.api.Purchase
import com.android.billingclient.api.PurchasesUpdatedListener
import com.android.billingclient.api.QueryProductDetailsParams
import com.android.billingclient.api.QueryPurchasesParams

/**
 * Google Play Billing Library 8.3.0 bridge for the Rust (`mn-adv-engine`) Android runtime.
 *
 * Expects JNI glue in the native Android wrapper to forward:
 * - `nativeOnPurchaseResult(productId, status)` -> `mn_adv_android_on_iap_result`
 *   (0 = Purchased, 1 = Cancelled, 2 = StoreUnavailable, 3 = Error)
 * - `nativeOnPurchasesRestored(csv)` -> `mn_adv_android_on_iap_restored`
 */
class BillingBridge(private val activity: Activity) : PurchasesUpdatedListener {
    companion object {
        private const val TAG = "MN_ADVBilling"
        private const val STATUS_PURCHASED = 0
        private const val STATUS_CANCELLED = 1
        private const val STATUS_UNAVAILABLE = 2
        private const val STATUS_ERROR = 3

        val ALL_SKUS = listOf(
            "full_unlock",
            "dlc1",
            "dlc2",
            "dlc3",
            "dlc4",
            "season_pass"
        )
    }

    private external fun nativeOnPurchaseResult(productId: String, status: Int)
    private external fun nativeOnPurchasesRestored(productsCsv: String)
    private external fun nativeOnProductPrice(productId: String, formattedPrice: String)

    private val productDetailsMap = mutableMapOf<String, ProductDetails>()
    private var pendingPurchaseSku: String? = null
    @Volatile
    private var connected = false

    private val billingClient: BillingClient = BillingClient.newBuilder(activity)
        .setListener(this)
        .enablePendingPurchases(
            PendingPurchasesParams.newBuilder()
                .enableOneTimeProducts()
                .build()
        )
        .build()

    fun startConnection() {
        if (billingClient.isReady) {
            connected = true
            queryProducts()
            restorePurchases()
            return
        }
        try {
            billingClient.startConnection(object : BillingClientStateListener {
                override fun onBillingSetupFinished(result: BillingResult) {
                    if (result.responseCode == BillingClient.BillingResponseCode.OK) {
                        connected = true
                        queryProducts()
                        restorePurchases()
                    } else {
                        connected = false
                        Log.w(TAG, "Billing setup failed: ${result.responseCode} ${result.debugMessage}")
                    }
                }

                override fun onBillingServiceDisconnected() {
                    connected = false
                    Log.w(TAG, "Billing service disconnected")
                }
            })
        } catch (t: Throwable) {
            connected = false
            Log.e(TAG, "Billing startConnection failed", t)
        }
    }

    fun endConnection() {
        connected = false
        billingClient.endConnection()
    }

    fun onResume() {
        if (!connected || !billingClient.isReady) {
            startConnection()
            return
        }
        restorePurchases()
        val hasEp1 = synchronized(productDetailsMap) { productDetailsMap.containsKey("full_unlock") }
        if (!hasEp1) {
            queryProducts()
        }
    }

    private fun selectOneTimeOffer(details: ProductDetails): ProductDetails.OneTimePurchaseOfferDetails? {
        return details.oneTimePurchaseOfferDetailsList?.firstOrNull()
            ?: details.oneTimePurchaseOfferDetails
    }

    private fun queryProducts() {
        val productList = ALL_SKUS.map { sku ->
            QueryProductDetailsParams.Product.newBuilder()
                .setProductId(sku)
                .setProductType(BillingClient.ProductType.INAPP)
                .build()
        }
        val params = QueryProductDetailsParams.newBuilder()
            .setProductList(productList)
            .build()
        billingClient.queryProductDetailsAsync(params) { result, queryProductDetailsResult ->
            if (result.responseCode == BillingClient.BillingResponseCode.OK) {
                val unfetched = queryProductDetailsResult.unfetchedProductList
                if (!unfetched.isNullOrEmpty()) {
                    for (item in unfetched) {
                        Log.w(TAG, "Unfetched product ${item.productId}: statusCode=${item.statusCode}")
                    }
                }
                val detailsList = queryProductDetailsResult.productDetailsList
                synchronized(productDetailsMap) {
                    for (details in detailsList) {
                        productDetailsMap[details.productId] = details
                        val offer = selectOneTimeOffer(details)
                        val price = offer?.formattedPrice
                        val hasOfferToken = !offer?.offerToken.isNullOrEmpty()
                        Log.i(
                            TAG,
                            "Fetched product ${details.productId}: price=$price, hasOfferToken=$hasOfferToken, purchaseOptionId=${offer?.purchaseOptionId}"
                        )
                        if (price != null) {
                            nativeOnProductPrice(details.productId, price)
                        }
                    }
                }
            } else {
                Log.w(TAG, "queryProductDetailsAsync failed: ${result.debugMessage}")
            }
        }
    }

    fun launchPurchase(productId: String) {
        if (!connected || !billingClient.isReady) {
            nativeOnPurchaseResult(productId, STATUS_UNAVAILABLE)
            startConnection()
            return
        }
        val details = synchronized(productDetailsMap) { productDetailsMap[productId] }
        if (details == null) {
            queryProducts()
            nativeOnPurchaseResult(productId, STATUS_UNAVAILABLE)
            return
        }
        pendingPurchaseSku = productId
        val offerToken = selectOneTimeOffer(details)?.offerToken
        val productDetailsParams = BillingFlowParams.ProductDetailsParams.newBuilder()
            .setProductDetails(details)
            .apply {
                if (!offerToken.isNullOrEmpty()) {
                    setOfferToken(offerToken)
                }
            }
            .build()
        val flowParams = BillingFlowParams.newBuilder()
            .setProductDetailsParamsList(listOf(productDetailsParams))
            .build()
        activity.runOnUiThread {
            val result = billingClient.launchBillingFlow(activity, flowParams)
            if (result.responseCode != BillingClient.BillingResponseCode.OK) {
                Log.w(TAG, "launchBillingFlow failed for $productId: ${result.responseCode} ${result.debugMessage}")
                pendingPurchaseSku = null
                val status = if (result.responseCode == BillingClient.BillingResponseCode.USER_CANCELED) {
                    STATUS_CANCELLED
                } else {
                    STATUS_ERROR
                }
                nativeOnPurchaseResult(productId, status)
            }
        }
    }

    fun restorePurchases() {
        if (!connected || !billingClient.isReady) {
            nativeOnPurchasesRestored("")
            return
        }
        val params = QueryPurchasesParams.newBuilder()
            .setProductType(BillingClient.ProductType.INAPP)
            .build()
        billingClient.queryPurchasesAsync(params) { result, purchases ->
            if (result.responseCode != BillingClient.BillingResponseCode.OK) {
                nativeOnPurchasesRestored("")
                return@queryPurchasesAsync
            }
            val owned = mutableListOf<String>()
            for (purchase in purchases) {
                if (purchase.purchaseState == Purchase.PurchaseState.PURCHASED) {
                    acknowledgeIfNeeded(purchase)
                    owned.addAll(purchase.products)
                }
            }
            val restoredCsv = owned.distinct().joinToString(",")
            Log.i(TAG, "restorePurchases: owned=[$restoredCsv]")
            nativeOnPurchasesRestored(restoredCsv)
        }
    }

    override fun onPurchasesUpdated(result: BillingResult, purchases: MutableList<Purchase>?) {
        val fallbackSku = pendingPurchaseSku ?: "full_unlock"
        pendingPurchaseSku = null
        when (result.responseCode) {
            BillingClient.BillingResponseCode.OK -> {
                if (purchases.isNullOrEmpty()) {
                    nativeOnPurchaseResult(fallbackSku, STATUS_ERROR)
                    return
                }
                for (purchase in purchases) {
                    if (purchase.purchaseState == Purchase.PurchaseState.PURCHASED) {
                        acknowledgeIfNeeded(purchase)
                        for (sku in purchase.products) {
                            nativeOnPurchaseResult(sku, STATUS_PURCHASED)
                        }
                    }
                }
            }
            BillingClient.BillingResponseCode.USER_CANCELED -> {
                nativeOnPurchaseResult(fallbackSku, STATUS_CANCELLED)
            }
            BillingClient.BillingResponseCode.ITEM_ALREADY_OWNED -> {
                restorePurchases()
                nativeOnPurchaseResult(fallbackSku, STATUS_PURCHASED)
            }
            BillingClient.BillingResponseCode.SERVICE_UNAVAILABLE,
            BillingClient.BillingResponseCode.BILLING_UNAVAILABLE -> {
                nativeOnPurchaseResult(fallbackSku, STATUS_UNAVAILABLE)
            }
            else -> {
                Log.e(TAG, "onPurchasesUpdated error ${result.responseCode}: ${result.debugMessage}")
                nativeOnPurchaseResult(fallbackSku, STATUS_ERROR)
            }
        }
    }

    private fun acknowledgeIfNeeded(purchase: Purchase) {
        if (purchase.isAcknowledged) return
        val params = AcknowledgePurchaseParams.newBuilder()
            .setPurchaseToken(purchase.purchaseToken)
            .build()
        billingClient.acknowledgePurchase(params) { ackResult ->
            if (ackResult.responseCode != BillingClient.BillingResponseCode.OK) {
                Log.w(TAG, "acknowledgePurchase failed: ${ackResult.debugMessage}")
            }
        }
    }
}
