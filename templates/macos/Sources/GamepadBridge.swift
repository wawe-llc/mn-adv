import Foundation
import GameController

/// Bridges iOS / iPadOS GameController hardware (Backbone One, Xbox Bluetooth,
/// DualSense, Switch Pro / Joy-Con, MFi) into Rust Bevy `RawGamepadEvent` via
/// `crates/game/src/mobile_gamepad.rs`.
final class MN_ADVGamepadBridge {
    static let shared = MN_ADVGamepadBridge()

    private struct PadSnapshot {
        var buttons: [Float] = Array(repeating: 0, count: 16)
        var axes: [Float] = Array(repeating: 0, count: 4)
    }

    private let lock = NSLock()
    private var nextDeviceId: Int32 = 1
    private var deviceIds: [ObjectIdentifier: Int32] = [:]
    private var snapshots: [Int32: PadSnapshot] = [:]
    private var started = false
    private var observers: [NSObjectProtocol] = []

    func start() {
        lock.lock()
        if started {
            lock.unlock()
            return
        }
        started = true
        lock.unlock()

        let center = NotificationCenter.default
        observers.append(
            center.addObserver(
                forName: .GCControllerDidConnect,
                object: nil,
                queue: .main
            ) { [weak self] note in
                if let controller = note.object as? GCController {
                    self?.attach(controller)
                }
            }
        )
        observers.append(
            center.addObserver(
                forName: .GCControllerDidDisconnect,
                object: nil,
                queue: .main
            ) { [weak self] note in
                if let controller = note.object as? GCController {
                    self?.detach(controller)
                }
            }
        )

        for controller in GCController.controllers() {
            attach(controller)
        }
    }

    private func attach(_ controller: GCController) {
        let key = ObjectIdentifier(controller)
        lock.lock()
        if deviceIds[key] != nil {
            lock.unlock()
            return
        }
        let id = nextDeviceId
        nextDeviceId += 1
        deviceIds[key] = id
        snapshots[id] = PadSnapshot()
        lock.unlock()

        let label = controller.vendorName ?? controller.productCategory
        let (vid, pid) = inferVendorProduct(from: label)
        label.withCString { cName in
            mn_adv_mobile_gamepad_connection(id, true, cName, vid, pid)
        }

        if let extended = controller.extendedGamepad {
            extended.valueChangedHandler = { [weak self] pad, _ in
                self?.pushExtendedState(deviceId: id, pad: pad)
            }
            pushExtendedState(deviceId: id, pad: extended)
        } else if let micro = controller.microGamepad {
            micro.valueChangedHandler = { [weak self] pad, _ in
                self?.pushMicroState(deviceId: id, pad: pad)
            }
            pushMicroState(deviceId: id, pad: micro)
        }
    }

    private func detach(_ controller: GCController) {
        let key = ObjectIdentifier(controller)
        lock.lock()
        guard let id = deviceIds.removeValue(forKey: key) else {
            lock.unlock()
            return
        }
        snapshots.removeValue(forKey: id)
        lock.unlock()

        controller.extendedGamepad?.valueChangedHandler = nil
        controller.microGamepad?.valueChangedHandler = nil
        mn_adv_mobile_gamepad_connection(id, false, nil, -1, -1)
    }

    private func pushExtendedState(deviceId: Int32, pad: GCExtendedGamepad) {
        let buttons: [Float] = [
            pad.buttonA.isPressed ? 1.0 : 0.0,
            pad.buttonB.isPressed ? 1.0 : 0.0,
            pad.buttonX.isPressed ? 1.0 : 0.0,
            pad.buttonY.isPressed ? 1.0 : 0.0,
            pad.leftShoulder.isPressed ? 1.0 : 0.0,
            pad.rightShoulder.isPressed ? 1.0 : 0.0,
            pad.leftTrigger.value,
            pad.rightTrigger.value,
            (pad.buttonOptions?.isPressed ?? false) ? 1.0 : 0.0,
            pad.buttonMenu.isPressed ? 1.0 : 0.0,
            (pad.leftThumbstickButton?.isPressed ?? false) ? 1.0 : 0.0,
            (pad.rightThumbstickButton?.isPressed ?? false) ? 1.0 : 0.0,
            pad.dpad.up.isPressed ? 1.0 : 0.0,
            pad.dpad.down.isPressed ? 1.0 : 0.0,
            pad.dpad.left.isPressed ? 1.0 : 0.0,
            pad.dpad.right.isPressed ? 1.0 : 0.0,
        ]
        // iOS GCControllerDirectionPad already uses Y-up coordinates matching Bevy.
        let axes: [Float] = [
            deadzone(pad.leftThumbstick.xAxis.value),
            deadzone(pad.leftThumbstick.yAxis.value),
            deadzone(pad.rightThumbstick.xAxis.value),
            deadzone(pad.rightThumbstick.yAxis.value),
        ]
        commit(deviceId: deviceId, buttons: buttons, axes: axes)
    }

    private func pushMicroState(deviceId: Int32, pad: GCMicroGamepad) {
        var buttons = Array<Float>(repeating: 0.0, count: 16)
        buttons[0] = pad.buttonA.isPressed ? 1.0 : 0.0
        buttons[1] = pad.buttonX.isPressed ? 1.0 : 0.0
        buttons[12] = pad.dpad.up.isPressed ? 1.0 : 0.0
        buttons[13] = pad.dpad.down.isPressed ? 1.0 : 0.0
        buttons[14] = pad.dpad.left.isPressed ? 1.0 : 0.0
        buttons[15] = pad.dpad.right.isPressed ? 1.0 : 0.0
        commit(deviceId: deviceId, buttons: buttons, axes: [0, 0, 0, 0])
    }

    private func commit(deviceId: Int32, buttons: [Float], axes: [Float]) {
        lock.lock()
        var previous = snapshots[deviceId] ?? PadSnapshot()
        var buttonDiffs: [(Int32, Float)] = []
        for idx in 0..<16 {
            let next = buttons[idx].isFinite ? max(0.0, min(1.0, buttons[idx])) : 0.0
            if abs(next - previous.buttons[idx]) > 0.01 {
                previous.buttons[idx] = next
                buttonDiffs.append((Int32(idx), next))
            }
        }
        var axisDiffs: [(Int32, Float)] = []
        for idx in 0..<4 {
            let next = axes[idx]
            if abs(next - previous.axes[idx]) > 0.005 {
                previous.axes[idx] = next
                axisDiffs.append((Int32(idx), next))
            }
        }
        snapshots[deviceId] = previous
        lock.unlock()

        for (code, value) in buttonDiffs {
            mn_adv_mobile_gamepad_button(deviceId, code, value)
        }
        for (code, value) in axisDiffs {
            mn_adv_mobile_gamepad_axis(deviceId, code, value)
        }
    }

    private func deadzone(_ value: Float) -> Float {
        guard value.isFinite, abs(value) >= 0.05 else { return 0.0 }
        return max(-1.0, min(1.0, value))
    }

    private func inferVendorProduct(from label: String) -> (Int32, Int32) {
        let low = label.lowercased()
        if low.contains("dualsense") || low.contains("dualshock") || low.contains("playstation") {
            return (0x054C, -1)
        }
        if low.contains("nintendo") || low.contains("joy-con") || low.contains("pro controller") {
            return (0x057E, -1)
        }
        if low.contains("xbox") {
            return (0x045E, -1)
        }
        return (-1, -1)
    }
}
