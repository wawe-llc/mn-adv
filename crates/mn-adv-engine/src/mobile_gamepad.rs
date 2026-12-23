//! Shared mobile gamepad event bridge (Android JNI & iOS GameController C-ABI).
//!
//! Bevy's `bevy_gilrs` does not support Android or iOS. Native host layers
//! (`GamepadBridge.kt` on Android, `GamepadBridge.swift` on iOS) push hardware
//! connection, button, and axis events into the thread-safe queue below, and
//! `MobileGamepadPlugin` drains them into standard Bevy `GamepadConnectionEvent`
//! and `RawGamepadEvent` messages before `InputSystems`.
use bevy::{
    input::{
        InputSystems,
        gamepad::{
            GamepadAxis, GamepadButton, GamepadConnection, GamepadConnectionEvent,
            RawGamepadAxisChangedEvent, RawGamepadButtonChangedEvent, RawGamepadEvent,
        },
    },
    prelude::*,
};
use std::{
    collections::HashMap,
    ffi::{CStr, c_char},
    sync::{LazyLock, Mutex},
};

#[derive(Debug, Clone, PartialEq)]
enum MobilePadEvent {
    Connection {
        device_id: i32,
        connected: bool,
        name: String,
        vendor_id: Option<u16>,
        product_id: Option<u16>,
    },
    Button {
        device_id: i32,
        button: GamepadButton,
        value: f32,
    },
    Axis {
        device_id: i32,
        axis: GamepadAxis,
        value: f32,
    },
}

static PENDING_EVENTS: LazyLock<Mutex<Vec<MobilePadEvent>>> =
    LazyLock::new(|| Mutex::new(Vec::new()));

pub(crate) fn button_from_code(code: i32) -> Option<GamepadButton> {
    Some(match code {
        0 => GamepadButton::South,
        1 => GamepadButton::East,
        2 => GamepadButton::West,
        3 => GamepadButton::North,
        4 => GamepadButton::LeftTrigger,
        5 => GamepadButton::RightTrigger,
        6 => GamepadButton::LeftTrigger2,
        7 => GamepadButton::RightTrigger2,
        8 => GamepadButton::Select,
        9 => GamepadButton::Start,
        10 => GamepadButton::LeftThumb,
        11 => GamepadButton::RightThumb,
        12 => GamepadButton::DPadUp,
        13 => GamepadButton::DPadDown,
        14 => GamepadButton::DPadLeft,
        15 => GamepadButton::DPadRight,
        _ => return None,
    })
}

pub(crate) fn axis_from_code(code: i32) -> Option<GamepadAxis> {
    Some(match code {
        0 => GamepadAxis::LeftStickX,
        1 => GamepadAxis::LeftStickY,
        2 => GamepadAxis::RightStickX,
        3 => GamepadAxis::RightStickY,
        _ => return None,
    })
}

fn opt_u16(raw: i32) -> Option<u16> {
    (raw > 0 && raw <= u16::MAX as i32).then_some(raw as u16)
}

fn push_event(event: MobilePadEvent) {
    if let Ok(mut queue) = PENDING_EVENTS.lock() {
        queue.push(event);
    }
}

fn drain_events() -> Vec<MobilePadEvent> {
    PENDING_EVENTS
        .lock()
        .map(|mut queue| std::mem::take(&mut *queue))
        .unwrap_or_default()
}

#[unsafe(no_mangle)]
pub extern "C" fn mn_adv_mobile_gamepad_connection(
    device_id: i32,
    connected: bool,
    name: *const c_char,
    vendor_id: i32,
    product_id: i32,
) {
    let label = if name.is_null() {
        "Mobile Gamepad".to_string()
    } else {
        let s = unsafe { CStr::from_ptr(name) }.to_string_lossy();
        let trimmed = s.trim();
        if trimmed.is_empty() {
            "Mobile Gamepad".to_string()
        } else {
            trimmed.to_owned()
        }
    };
    push_event(MobilePadEvent::Connection {
        device_id,
        connected,
        name: label,
        vendor_id: opt_u16(vendor_id),
        product_id: opt_u16(product_id),
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn mn_adv_mobile_gamepad_button(device_id: i32, button_code: i32, value: f32) {
    let Some(button) = button_from_code(button_code) else {
        return;
    };
    if !value.is_finite() {
        return;
    }
    push_event(MobilePadEvent::Button {
        device_id,
        button,
        value: value.clamp(0.0, 1.0),
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn mn_adv_mobile_gamepad_axis(device_id: i32, axis_code: i32, value: f32) {
    let Some(axis) = axis_from_code(axis_code) else {
        return;
    };
    if !value.is_finite() {
        return;
    }
    push_event(MobilePadEvent::Axis {
        device_id,
        axis,
        value: value.clamp(-1.0, 1.0),
    });
}

#[derive(Resource, Default)]
struct MobileGamepadSlots {
    entities: HashMap<i32, Entity>,
    connected: HashMap<i32, bool>,
}

pub struct MobileGamepadPlugin;

impl Plugin for MobileGamepadPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MobileGamepadSlots>()
            .add_systems(PreUpdate, drain_mobile_gamepad_events.before(InputSystems));
    }
}

fn ensure_connected(
    device_id: i32,
    name: String,
    vendor_id: Option<u16>,
    product_id: Option<u16>,
    slots: &mut MobileGamepadSlots,
    commands: &mut Commands,
    connections: &mut MessageWriter<GamepadConnectionEvent>,
    raw: &mut MessageWriter<RawGamepadEvent>,
) -> Entity {
    let entity = *slots
        .entities
        .entry(device_id)
        .or_insert_with(|| commands.spawn_empty().id());
    if !slots.connected.get(&device_id).copied().unwrap_or(false) {
        slots.connected.insert(device_id, true);
        let event = GamepadConnectionEvent::new(
            entity,
            GamepadConnection::Connected {
                name,
                vendor_id,
                product_id,
            },
        );
        connections.write(event.clone());
        raw.write(RawGamepadEvent::Connection(event));
    }
    entity
}

fn drain_mobile_gamepad_events(
    mut commands: Commands,
    mut slots: ResMut<MobileGamepadSlots>,
    mut connections: MessageWriter<GamepadConnectionEvent>,
    mut raw: MessageWriter<RawGamepadEvent>,
) {
    for event in drain_events() {
        match event {
            MobilePadEvent::Connection {
                device_id,
                connected: true,
                name,
                vendor_id,
                product_id,
            } => {
                ensure_connected(
                    device_id,
                    name,
                    vendor_id,
                    product_id,
                    &mut slots,
                    &mut commands,
                    &mut connections,
                    &mut raw,
                );
            }
            MobilePadEvent::Connection {
                device_id,
                connected: false,
                ..
            } => {
                if let Some(&entity) = slots.entities.get(&device_id)
                    && slots.connected.insert(device_id, false).unwrap_or(false)
                {
                    let ev = GamepadConnectionEvent::new(entity, GamepadConnection::Disconnected);
                    connections.write(ev.clone());
                    raw.write(RawGamepadEvent::Connection(ev));
                }
            }
            MobilePadEvent::Button {
                device_id,
                button,
                value,
            } => {
                let entity = ensure_connected(
                    device_id,
                    "Mobile Gamepad".into(),
                    None,
                    None,
                    &mut slots,
                    &mut commands,
                    &mut connections,
                    &mut raw,
                );
                raw.write(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(
                    entity, button, value,
                )));
            }
            MobilePadEvent::Axis {
                device_id,
                axis,
                value,
            } => {
                let entity = ensure_connected(
                    device_id,
                    "Mobile Gamepad".into(),
                    None,
                    None,
                    &mut slots,
                    &mut commands,
                    &mut connections,
                    &mut raw,
                );
                raw.write(RawGamepadEvent::Axis(RawGamepadAxisChangedEvent::new(
                    entity, axis, value,
                )));
            }
        }
    }
}

#[cfg(target_os = "android")]
mod jni_bridge {
    use super::*;
    use jni::{
        JNIEnv,
        objects::{JObject, JString},
        sys::{jboolean, jfloat, jint},
    };
    use std::ffi::CString;

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_wawe_mn_adv_GamepadBridge_nativeOnConnection<'local>(
        mut env: JNIEnv<'local>,
        _bridge: JObject<'local>,
        device_id: jint,
        connected: jboolean,
        name: JString<'local>,
        vendor_id: jint,
        product_id: jint,
    ) {
        let label = env
            .get_string(&name)
            .map(String::from)
            .unwrap_or_else(|_| "Android Gamepad".into());
        let c_name = CString::new(label).ok();
        let ptr = c_name.as_ref().map_or(std::ptr::null(), |c| c.as_ptr());
        mn_adv_mobile_gamepad_connection(device_id, connected != 0, ptr, vendor_id, product_id);
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_wawe_mn_adv_GamepadBridge_nativeOnButton<'local>(
        _env: JNIEnv<'local>,
        _bridge: JObject<'local>,
        device_id: jint,
        button_code: jint,
        value: jfloat,
    ) {
        mn_adv_mobile_gamepad_button(device_id, button_code, value);
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_wawe_mn_adv_GamepadBridge_nativeOnAxis<'local>(
        _env: JNIEnv<'local>,
        _bridge: JObject<'local>,
        device_id: jint,
        axis_code: jint,
        value: jfloat,
    ) {
        mn_adv_mobile_gamepad_axis(device_id, axis_code, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    static TEST_LOCK: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));

    fn test_app() -> App {
        let mut app = App::new();
        app.add_plugins((bevy::input::InputPlugin, MobileGamepadPlugin));
        app
    }

    #[test]
    fn code_tables_cover_all_buttons_and_axes() {
        for code in 0..=15 {
            assert!(button_from_code(code).is_some(), "missing button {code}");
        }
        assert!(button_from_code(-1).is_none());
        assert!(button_from_code(16).is_none());
        for code in 0..=3 {
            assert!(axis_from_code(code).is_some(), "missing axis {code}");
        }
        assert!(axis_from_code(4).is_none());
    }

    #[test]
    fn connect_button_axis_disconnect_and_reconnect_roundtrip() {
        let _guard = TEST_LOCK.lock().unwrap();
        let _ = drain_events();
        let mut app = test_app();

        let name = CString::new("DualSense Wireless Controller").unwrap();
        mn_adv_mobile_gamepad_connection(7, true, name.as_ptr(), 0x054C, 0x0CE6);
        app.update();
        let entity = *app.world().resource::<MobileGamepadSlots>().entities.get(&7).unwrap();
        let pad = app.world().get::<Gamepad>(entity).unwrap();
        assert_eq!(pad.vendor_id(), Some(0x054C));
        assert_eq!(pad.product_id(), Some(0x0CE6));
        assert_eq!(
            app.world().get::<Name>(entity).map(Name::as_str),
            Some("DualSense Wireless Controller")
        );

        mn_adv_mobile_gamepad_button(7, 0, 1.0); // South
        mn_adv_mobile_gamepad_axis(7, 1, 0.9); // LeftStickY up
        app.update();
        let pad = app.world().get::<Gamepad>(entity).unwrap();
        assert!(pad.just_pressed(GamepadButton::South));
        assert!((pad.get(GamepadAxis::LeftStickY).unwrap() - 0.9).abs() < 1e-4);

        mn_adv_mobile_gamepad_button(7, 0, 0.0);
        mn_adv_mobile_gamepad_axis(7, 1, 0.0);
        app.update();
        assert!(app.world().get::<Gamepad>(entity).unwrap().just_released(GamepadButton::South));

        mn_adv_mobile_gamepad_connection(7, false, std::ptr::null(), -1, -1);
        app.update();
        assert!(app.world().get::<Gamepad>(entity).is_none());

        // Reconnecting reuses the same entity.
        mn_adv_mobile_gamepad_connection(7, true, name.as_ptr(), 0x054C, 0x0CE6);
        mn_adv_mobile_gamepad_button(7, 1, 1.0); // East
        app.update();
        assert_eq!(app.world().resource::<MobileGamepadSlots>().entities.get(&7), Some(&entity));
        assert!(app.world().get::<Gamepad>(entity).unwrap().just_pressed(GamepadButton::East));
    }

    #[test]
    fn raw_button_auto_connects_unknown_device_and_clamps_values() {
        let _guard = TEST_LOCK.lock().unwrap();
        let _ = drain_events();
        let mut app = test_app();

        mn_adv_mobile_gamepad_button(42, 7, 2.5); // RT clamped to 1.0
        mn_adv_mobile_gamepad_axis(42, 0, -3.0); // LeftStickX clamped to -1.0
        mn_adv_mobile_gamepad_axis(42, 2, f32::NAN); // ignored
        app.update();

        let entity = *app.world().resource::<MobileGamepadSlots>().entities.get(&42).unwrap();
        let pad = app.world().get::<Gamepad>(entity).unwrap();
        assert!(pad.pressed(GamepadButton::RightTrigger2));
        assert_eq!(pad.get(GamepadAxis::LeftStickX), Some(-1.0));
        assert_eq!(pad.get(GamepadAxis::RightStickX).unwrap_or(0.0), 0.0);
    }
}
