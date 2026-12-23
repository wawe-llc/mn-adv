//! Wine/Proton compatibility, without changing native Windows input/rendering.
//! Wine's WGI implementation cannot supply the IDs required by gilrs. Poll its
//! XInput implementation instead, feeding Bevy's normal gamepad processing.
use std::ffi::c_void;
use bevy::{app::PluginGroupBuilder, input::{InputSystems, gamepad::{
    GamepadConnection, GamepadConnectionEvent, RawGamepadEvent,
    RawGamepadButtonChangedEvent, RawGamepadAxisChangedEvent,
}}, prelude::*, render::{RenderPlugin, settings::{Backends, RenderCreation, WgpuSettings}}};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn LoadLibraryExW(name: *const u16, file: *mut c_void, flags: u32) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }

pub fn is_wine() -> bool {
    // ntdll is already loaded. Do not infer Wine from Steam environment variables
    // (which are also present on real Windows), or load an arbitrary local DLL.
    unsafe {
        let module = GetModuleHandleW(wide("ntdll.dll").as_ptr());
        !module.is_null() && !GetProcAddress(module, c"wine_get_version".as_ptr().cast()).is_null()
    }
}

fn prefer_vulkan(wine: bool, explicit_backend: bool) -> bool { wine && !explicit_backend }

pub fn configure_plugins(mut plugins: PluginGroupBuilder, wine: bool) -> PluginGroupBuilder {
    if wine {
        plugins = plugins.disable::<bevy::gilrs::GilrsPlugin>();
        if prefer_vulkan(wine, std::env::var_os("WGPU_BACKEND").is_some()) {
            plugins = plugins.set(RenderPlugin {
                render_creation: RenderCreation::Automatic(WgpuSettings {
                    backends: Some(Backends::VULKAN), ..default()
                }), ..default()
            });
            // Logging is not installed until DefaultPlugins finish building.
            eprintln!("Proton compatibility: default renderer Vulkan; explicit WGPU_BACKEND is respected");
        }
    }
    plugins
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
struct PadState {
    buttons: u16, left_trigger: u8, right_trigger: u8,
    left_x: i16, left_y: i16, right_x: i16, right_y: i16,
}
#[repr(C)]
#[derive(Default)]
struct XState { packet: u32, pad: PadState }
type GetState = unsafe extern "system" fn(u32, *mut XState) -> u32;

#[derive(Resource)]
struct XInputApi { module: usize, get_state: GetState }
impl XInputApi {
    fn load() -> Option<Self> {
        for name in ["xinput1_4.dll", "xinput1_3.dll", "xinput9_1_0.dll"] {
            // Restrict loading to system32; never search the game/current directory.
            let module = unsafe { LoadLibraryExW(wide(name).as_ptr(), std::ptr::null_mut(), 0x800) };
            if module.is_null() { continue; }
            let ptr = unsafe { GetProcAddress(module, c"XInputGetState".as_ptr().cast()) };
            if !ptr.is_null() {
                info!("Proton compatibility: XInput backend {name}");
                return Some(Self { module: module as usize,
                    // XInputGetState's ABI matches the repr(C) structures above.
                    get_state: unsafe { std::mem::transmute::<*mut c_void, GetState>(ptr) } });
            }
            unsafe { FreeLibrary(module); }
        }
        None
    }
    fn read(&self, port: u32) -> Option<PadState> {
        let mut state = XState::default();
        (unsafe { (self.get_state)(port, &mut state) } == 0).then_some(state.pad)
    }
}
impl Drop for XInputApi {
    fn drop(&mut self) { unsafe { FreeLibrary(self.module as *mut c_void); } }
}

#[derive(Default)]
struct Slot { entity: Option<Entity>, previous: Option<PadState> }
#[derive(Resource, Default)]
struct Slots([Slot; 4]);

pub struct ProtonInputPlugin;
impl Plugin for ProtonInputPlugin {
    fn build(&self, app: &mut App) {
        if let Some(api) = XInputApi::load() {
            app.insert_resource(api).init_resource::<Slots>()
                .add_systems(PreUpdate, poll_xinput.before(InputSystems));
        } else { error!("Proton compatibility: XInput unavailable; controller input disabled"); }
    }
}

const BUTTONS: [(u16, GamepadButton); 14] = [
    (0x0001, GamepadButton::DPadUp), (0x0002, GamepadButton::DPadDown),
    (0x0004, GamepadButton::DPadLeft), (0x0008, GamepadButton::DPadRight),
    (0x0010, GamepadButton::Start), (0x0020, GamepadButton::Select),
    (0x0040, GamepadButton::LeftThumb), (0x0080, GamepadButton::RightThumb),
    (0x0100, GamepadButton::LeftTrigger), (0x0200, GamepadButton::RightTrigger),
    (0x1000, GamepadButton::South), (0x2000, GamepadButton::East),
    (0x4000, GamepadButton::West), (0x8000, GamepadButton::North),
];
fn axis(v: i16) -> f32 { if v < 0 { v as f32 / 32768.0 } else { v as f32 / 32767.0 } }
fn changes(entity: Entity, old: PadState, new: PadState) -> Vec<RawGamepadEvent> {
    let mut events = Vec::new();
    for (mask, button) in BUTTONS {
        if (old.buttons ^ new.buttons) & mask != 0 {
            events.push(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(
                entity, button, if new.buttons & mask != 0 { 1.0 } else { 0.0 })));
        }
    }
    for (button, before, after) in [
        (GamepadButton::LeftTrigger2, old.left_trigger, new.left_trigger),
        (GamepadButton::RightTrigger2, old.right_trigger, new.right_trigger),
    ] {
        if before != after { events.push(RawGamepadEvent::Button(
            RawGamepadButtonChangedEvent::new(entity, button, after as f32 / 255.0))); }
    }
    for (kind, before, after) in [
        (GamepadAxis::LeftStickX, old.left_x, new.left_x),
        (GamepadAxis::LeftStickY, old.left_y, new.left_y),
        (GamepadAxis::RightStickX, old.right_x, new.right_x),
        (GamepadAxis::RightStickY, old.right_y, new.right_y),
    ] {
        if before != after { events.push(RawGamepadEvent::Axis(
            RawGamepadAxisChangedEvent::new(entity, kind, axis(after)))); }
    }
    events
}

fn poll_xinput(mut commands: Commands, api: Res<XInputApi>, mut slots: ResMut<Slots>,
    mut connections: MessageWriter<GamepadConnectionEvent>, mut raw: MessageWriter<RawGamepadEvent>) {
    for (port, slot) in slots.0.iter_mut().enumerate() {
        sample_slot(port, slot, api.read(port as u32), &mut commands, &mut connections, &mut raw);
    }
}

fn sample_slot(port: usize, slot: &mut Slot, current: Option<PadState>, commands: &mut Commands,
    connections: &mut MessageWriter<GamepadConnectionEvent>, raw: &mut MessageWriter<RawGamepadEvent>) {
        if current.is_some() != slot.previous.is_some() {
            let entity = *slot.entity.get_or_insert_with(|| commands.spawn_empty().id());
            let connection = GamepadConnectionEvent::new(entity, if current.is_some() {
                info!("Proton XInput controller {port} connected");
                let steam_deck = crate::build_mode::is_steam_deck();
                GamepadConnection::Connected {
                    name: if steam_deck {
                        format!("Steam Deck XInput {port}")
                    } else {
                        format!("Proton XInput {port}")
                    },
                    vendor_id: steam_deck.then_some(0x28DE),
                    product_id: None,
                }
            } else {
                info!("Proton XInput controller {port} disconnected");
                GamepadConnection::Disconnected
            });
            connections.write(connection.clone());
            raw.write(RawGamepadEvent::Connection(connection));
        }
        if let Some(pad) = current {
            for event in changes(slot.entity.unwrap(), slot.previous.unwrap_or_default(), pad) {
                raw.write(event);
            }
        }
        slot.previous = current;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn backend_override_and_native_behavior() {
        assert!(prefer_vulkan(true, false));
        assert!(!prefer_vulkan(true, true));
        assert!(!prefer_vulkan(false, false));
        assert!(!prefer_vulkan(false, true));
        assert!(!is_wine(), "this Windows unit suite must run on native Windows");
    }
    #[test]
    fn xinput_abi_and_axis_endpoints() {
        assert_eq!(std::mem::size_of::<PadState>(), 12);
        assert_eq!(std::mem::size_of::<XState>(), 16);
        assert_eq!([axis(i16::MIN), axis(0), axis(i16::MAX)], [-1.0, 0.0, 1.0]);
    }
    #[test]
    fn every_button_press_hold_release() {
        let entity = Entity::from_bits(1);
        for (mask, button) in BUTTONS {
            let pressed = PadState { buttons: mask, ..default() };
            let press = changes(entity, PadState::default(), pressed);
            assert_eq!(press.len(), 1);
            match press[0] { RawGamepadEvent::Button(ref e) => {
                assert_eq!(e.button, button); assert_eq!(e.value, 1.0);
            }, _ => panic!("expected button") }
            assert!(changes(entity, pressed, pressed).is_empty());
            let release = changes(entity, pressed, PadState::default());
            match release[0] { RawGamepadEvent::Button(ref e) => assert_eq!(e.value, 0.0),
                _ => panic!("expected release") }
        }
    }
    #[test]
    fn analog_triggers_and_four_axes() {
        let changed = changes(Entity::from_bits(1), PadState::default(), PadState {
            left_trigger: 255, right_trigger: 128, left_x: i16::MIN,
            left_y: i16::MAX, right_x: i16::MAX, right_y: i16::MIN, ..default()
        });
        assert_eq!(changed.len(), 6);
        match changed[0] { RawGamepadEvent::Button(ref e) => assert_eq!(e.value, 1.0), _ => panic!() }
        match changed[2] { RawGamepadEvent::Axis(ref e) => assert_eq!(e.value, -1.0), _ => panic!() }
        match changed[3] { RawGamepadEvent::Axis(ref e) => assert_eq!(e.value, 1.0), _ => panic!() }
    }
    #[derive(Resource, Default)]
    struct FakeSample(Option<PadState>);
    fn fake_poll(mut commands: Commands, sample: Res<FakeSample>, mut slots: ResMut<Slots>,
        mut connections: MessageWriter<GamepadConnectionEvent>, mut raw: MessageWriter<RawGamepadEvent>) {
        sample_slot(0, &mut slots.0[0], sample.0, &mut commands, &mut connections, &mut raw);
    }
    #[test]
    fn bevy_connection_edges_disconnect_and_reconnect() {
        let mut app = App::new();
        app.add_plugins(bevy::input::InputPlugin).init_resource::<Slots>()
            .init_resource::<FakeSample>().add_systems(PreUpdate, fake_poll.before(InputSystems));
        app.update();
        assert!(app.world().resource::<Slots>().0[0].entity.is_none());
        app.world_mut().resource_mut::<FakeSample>().0 = Some(PadState::default());
        app.update();
        let entity = app.world().resource::<Slots>().0[0].entity.unwrap();
        assert!(app.world().get::<Gamepad>(entity).is_some());
        app.world_mut().resource_mut::<FakeSample>().0 = Some(PadState { buttons: 0x1000, ..default() });
        app.update();
        assert!(app.world().get::<Gamepad>(entity).unwrap().just_pressed(GamepadButton::South));
        app.update();
        let pad = app.world().get::<Gamepad>(entity).unwrap();
        assert!(pad.pressed(GamepadButton::South));
        assert!(!pad.just_pressed(GamepadButton::South));
        app.world_mut().resource_mut::<FakeSample>().0 = Some(PadState::default());
        app.update();
        assert!(app.world().get::<Gamepad>(entity).unwrap().just_released(GamepadButton::South));
        app.world_mut().resource_mut::<FakeSample>().0 = None;
        app.update();
        assert!(app.world().get::<Gamepad>(entity).is_none());
        assert!(app.world().get_entity(entity).is_ok());
        app.world_mut().resource_mut::<FakeSample>().0 = Some(PadState { buttons: 0x2000, ..default() });
        app.update();
        assert_eq!(app.world().resource::<Slots>().0[0].entity, Some(entity));
        assert!(app.world().get::<Gamepad>(entity).unwrap().just_pressed(GamepadButton::East));
    }
}
