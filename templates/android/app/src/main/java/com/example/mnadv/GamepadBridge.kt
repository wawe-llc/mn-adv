package com.example.mnadv

import android.content.Context
import android.hardware.input.InputManager
import android.view.InputDevice
import android.view.KeyEvent
import android.view.MotionEvent
import kotlin.math.abs
import kotlin.math.max

/**
 * Bridges Android handheld / Bluetooth / USB gamepads into Rust Bevy RawGamepadEvent
 * via `crates/game/src/mobile_gamepad.rs`.
 *
 * Button codes match `button_from_code` in `mobile_gamepad.rs`:
 *   0=South, 1=East, 2=West, 3=North, 4=LB, 5=RB, 6=LT, 7=RT,
 *   8=Select, 9=Start, 10=LeftThumb, 11=RightThumb,
 *   12=DPadUp, 13=DPadDown, 14=DPadLeft, 15=DPadRight.
 *
 * Axis codes match `axis_from_code` in `mobile_gamepad.rs`:
 *   0=LeftStickX, 1=LeftStickY (up+), 2=RightStickX, 3=RightStickY (up+).
 */
class GamepadBridge(context: Context) : InputManager.InputDeviceListener {
    private val inputManager = context.getSystemService(Context.INPUT_SERVICE) as InputManager
    private val attachedDevices = mutableSetOf<Int>()
    private val lastAxes = mutableMapOf<Int, FloatArray>()
    private val lastTriggers = mutableMapOf<Int, FloatArray>()
    private val lastHatDpad = mutableMapOf<Int, BooleanArray>()

    private external fun nativeOnConnection(
        deviceId: Int,
        connected: Boolean,
        name: String,
        vendorId: Int,
        productId: Int,
    )

    private external fun nativeOnButton(deviceId: Int, buttonCode: Int, value: Float)
    private external fun nativeOnAxis(deviceId: Int, axisCode: Int, value: Float)

    fun start() {
        inputManager.registerInputDeviceListener(this, null)
        for (id in inputManager.inputDeviceIds) {
            val device = inputManager.getInputDevice(id) ?: continue
            if (isGamepadDevice(device)) {
                attachDevice(device)
            }
        }
    }

    fun stop() {
        inputManager.unregisterInputDeviceListener(this)
        for (id in attachedDevices.toList()) {
            nativeOnConnection(id, false, "", -1, -1)
        }
        attachedDevices.clear()
        lastAxes.clear()
        lastTriggers.clear()
        lastHatDpad.clear()
    }

    override fun onInputDeviceAdded(deviceId: Int) {
        val device = inputManager.getInputDevice(deviceId) ?: return
        if (isGamepadDevice(device)) {
            attachDevice(device)
        }
    }

    override fun onInputDeviceRemoved(deviceId: Int) {
        if (attachedDevices.remove(deviceId)) {
            lastAxes.remove(deviceId)
            lastTriggers.remove(deviceId)
            lastHatDpad.remove(deviceId)
            nativeOnConnection(deviceId, false, "", -1, -1)
        }
    }

    override fun onInputDeviceChanged(deviceId: Int) {
        val device = inputManager.getInputDevice(deviceId)
        if (device != null && isGamepadDevice(device)) {
            if (!attachedDevices.contains(deviceId)) {
                attachDevice(device)
            }
        } else {
            onInputDeviceRemoved(deviceId)
        }
    }

    private fun attachDevice(device: InputDevice) {
        if (attachedDevices.add(device.id)) {
            nativeOnConnection(
                device.id,
                true,
                device.name ?: "Android Gamepad",
                device.vendorId,
                device.productId,
            )
        }
    }

    fun handleKeyEvent(event: KeyEvent): Boolean {
        val source = event.source
        val fromGamepad = (source and InputDevice.SOURCE_GAMEPAD) == InputDevice.SOURCE_GAMEPAD ||
            (source and InputDevice.SOURCE_JOYSTICK) == InputDevice.SOURCE_JOYSTICK ||
            (source and InputDevice.SOURCE_DPAD) == InputDevice.SOURCE_DPAD
        if (!fromGamepad) {
            return false
        }
        val buttonCode = mapKeyCode(event.keyCode, event.source) ?: return false
        event.device?.let { if (isGamepadDevice(it)) attachDevice(it) }
        // Ignore OS key repeats; Rust `Repeat` handles smooth directional repeat timing.
        if (event.repeatCount > 0) {
            return true
        }
        val value = when (event.action) {
            KeyEvent.ACTION_DOWN -> 1.0f
            KeyEvent.ACTION_UP -> 0.0f
            else -> return false
        }
        nativeOnButton(event.deviceId, buttonCode, value)
        return true
    }

    fun handleMotionEvent(event: MotionEvent): Boolean {
        if (event.action != MotionEvent.ACTION_MOVE) {
            return false
        }
        val source = event.source
        if ((source and InputDevice.SOURCE_JOYSTICK) != InputDevice.SOURCE_JOYSTICK &&
            (source and InputDevice.SOURCE_GAMEPAD) != InputDevice.SOURCE_GAMEPAD
        ) {
            return false
        }
        val device = event.device ?: return false
        if (!isGamepadDevice(device)) {
            return false
        }
        attachDevice(device)
        val deviceId = device.id

        val lx = deadzone(event.getAxisValue(MotionEvent.AXIS_X))
        // Android joystick Y is down-positive; Bevy expects up-positive.
        val ly = deadzone(-event.getAxisValue(MotionEvent.AXIS_Y))
        val hasZ = device.getMotionRange(MotionEvent.AXIS_Z, source) != null
        val hasRz = device.getMotionRange(MotionEvent.AXIS_RZ, source) != null
        val rxRaw = if (hasZ) event.getAxisValue(MotionEvent.AXIS_Z) else event.getAxisValue(MotionEvent.AXIS_RX)
        val ryRaw = if (hasRz) event.getAxisValue(MotionEvent.AXIS_RZ) else event.getAxisValue(MotionEvent.AXIS_RY)
        val rx = deadzone(rxRaw)
        val ry = deadzone(-ryRaw)

        val axes = lastAxes.getOrPut(deviceId) { FloatArray(4) }
        val nextAxes = floatArrayOf(lx, ly, rx, ry)
        for (i in 0..3) {
            if (abs(nextAxes[i] - axes[i]) > 0.005f) {
                axes[i] = nextAxes[i]
                nativeOnAxis(deviceId, i, nextAxes[i])
            }
        }

        val lt = clampTrigger(
            max(
                event.getAxisValue(MotionEvent.AXIS_LTRIGGER),
                event.getAxisValue(MotionEvent.AXIS_BRAKE),
            ),
        )
        val rt = clampTrigger(
            max(
                event.getAxisValue(MotionEvent.AXIS_RTRIGGER),
                event.getAxisValue(MotionEvent.AXIS_GAS),
            ),
        )
        val triggers = lastTriggers.getOrPut(deviceId) { FloatArray(2) }
        if (abs(lt - triggers[0]) > 0.01f) {
            triggers[0] = lt
            nativeOnButton(deviceId, 6, lt)
        }
        if (abs(rt - triggers[1]) > 0.01f) {
            triggers[1] = rt
            nativeOnButton(deviceId, 7, rt)
        }

        val hatX = event.getAxisValue(MotionEvent.AXIS_HAT_X)
        val hatY = event.getAxisValue(MotionEvent.AXIS_HAT_Y)
        val hatNext = booleanArrayOf(hatY < -0.5f, hatY > 0.5f, hatX < -0.5f, hatX > 0.5f)
        val hatPrev = lastHatDpad.getOrPut(deviceId) { BooleanArray(4) }
        for (i in 0..3) {
            if (hatNext[i] != hatPrev[i]) {
                hatPrev[i] = hatNext[i]
                nativeOnButton(deviceId, 12 + i, if (hatNext[i]) 1.0f else 0.0f)
            }
        }
        return true
    }

    private fun isGamepadDevice(device: InputDevice): Boolean {
        if (device.isVirtual) return false
        val sources = device.sources
        return (sources and InputDevice.SOURCE_GAMEPAD) == InputDevice.SOURCE_GAMEPAD ||
            (sources and InputDevice.SOURCE_JOYSTICK) == InputDevice.SOURCE_JOYSTICK
    }

    private fun mapKeyCode(keyCode: Int, source: Int): Int? = when (keyCode) {
        KeyEvent.KEYCODE_BUTTON_A -> 0
        KeyEvent.KEYCODE_BUTTON_B -> 1
        // Many Android controllers emit KEYCODE_BACK instead of or alongside BUTTON_B.
        // Only swallow it when originating from a gamepad/joystick so touch back still works.
        KeyEvent.KEYCODE_BACK ->
            if ((source and InputDevice.SOURCE_GAMEPAD) == InputDevice.SOURCE_GAMEPAD ||
                (source and InputDevice.SOURCE_JOYSTICK) == InputDevice.SOURCE_JOYSTICK
            ) {
                1
            } else {
                null
            }
        KeyEvent.KEYCODE_BUTTON_X -> 2
        KeyEvent.KEYCODE_BUTTON_Y -> 3
        KeyEvent.KEYCODE_BUTTON_L1 -> 4
        KeyEvent.KEYCODE_BUTTON_R1 -> 5
        KeyEvent.KEYCODE_BUTTON_L2 -> 6
        KeyEvent.KEYCODE_BUTTON_R2 -> 7
        KeyEvent.KEYCODE_BUTTON_SELECT -> 8
        KeyEvent.KEYCODE_BUTTON_START -> 9
        KeyEvent.KEYCODE_BUTTON_THUMBL -> 10
        KeyEvent.KEYCODE_BUTTON_THUMBR -> 11
        KeyEvent.KEYCODE_DPAD_UP -> 12
        KeyEvent.KEYCODE_DPAD_DOWN -> 13
        KeyEvent.KEYCODE_DPAD_LEFT -> 14
        KeyEvent.KEYCODE_DPAD_RIGHT -> 15
        else -> null
    }

    private fun deadzone(value: Float): Float {
        if (!value.isFinite() || abs(value) < 0.05f) return 0.0f
        return value.coerceIn(-1.0f, 1.0f)
    }

    private fun clampTrigger(value: Float): Float {
        if (!value.isFinite() || value < 0.02f) return 0.0f
        return value.coerceIn(0.0f, 1.0f)
    }
}
