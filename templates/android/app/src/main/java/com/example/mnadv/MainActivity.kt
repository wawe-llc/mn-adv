package com.example.mnadv

import android.content.pm.ApplicationInfo
import android.os.Bundle
import android.system.Os
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.View
import android.view.WindowInsets
import android.view.WindowInsetsController
import com.google.androidgamesdk.GameActivity

class MainActivity : GameActivity() {
    companion object {
        init {
            System.loadLibrary("mn_adv_engine")
        }

        private val QA_ENV_KEYS = listOf(
            "MN_ADV_START_GAME",
            "MN_ADV_START_SCRIPT",
            "MN_ADV_SMOKE_ADVANCES",
            "MN_ADV_SMOKE_LOCALE",
            "MN_ADV_SKIP_LOADING",
            "MN_ADV_SKIP_SCENE_TRANSITION",
            "MN_ADV_TRACE_STATE",
            "MN_ADV_SKIP_INTRO",
            "MN_ADV_FORCE_INTRO",
            "MN_ADV_INTRO_SEEK_SECS",
        )
    }

    private external fun nativeAttachBillingBridge(bridge: BillingBridge)
    private external fun nativeDetachBillingBridge()

    private lateinit var billingBridge: BillingBridge
    private lateinit var gamepadBridge: GamepadBridge

    override fun onCreate(savedInstanceState: Bundle?) {
        val isDebuggable = (applicationInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE) != 0
        if (isDebuggable) {
            for (key in QA_ENV_KEYS) {
                val value = intent?.getStringExtra(key)
                if (value != null) {
                    Os.setenv(key, value, true)
                } else {
                    Os.unsetenv(key)
                }
            }
        }

        super.onCreate(savedInstanceState)
        hideSystemBars()

        billingBridge = BillingBridge(this)
        nativeAttachBillingBridge(billingBridge)
        billingBridge.startConnection()

        gamepadBridge = GamepadBridge(this)
        gamepadBridge.start()
    }

    override fun dispatchKeyEvent(event: KeyEvent): Boolean {
        if (::gamepadBridge.isInitialized && gamepadBridge.handleKeyEvent(event)) {
            return true
        }
        return super.dispatchKeyEvent(event)
    }

    override fun onGenericMotionEvent(event: MotionEvent): Boolean {
        if (::gamepadBridge.isInitialized && gamepadBridge.handleMotionEvent(event)) {
            return true
        }
        return super.onGenericMotionEvent(event)
    }

    override fun onResume() {
        super.onResume()
        hideSystemBars()
        if (::billingBridge.isInitialized) {
            billingBridge.onResume()
        }
    }

    override fun onDestroy() {
        if (::gamepadBridge.isInitialized) {
            gamepadBridge.stop()
        }
        nativeDetachBillingBridge()
        billingBridge.endConnection()
        super.onDestroy()
    }

    private fun hideSystemBars() {
        if (android.os.Build.VERSION.SDK_INT >= android.os.Build.VERSION_CODES.R) {
            window.insetsController?.let { controller ->
                controller.hide(WindowInsets.Type.statusBars() or WindowInsets.Type.navigationBars())
                controller.systemBarsBehavior =
                    WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
            }
        } else {
            @Suppress("DEPRECATION")
            window.decorView.systemUiVisibility = (
                View.SYSTEM_UI_FLAG_FULLSCREEN
                    or View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                    or View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                )
        }
    }
}
