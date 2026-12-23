//! Opt-in rendered smoke driver. Injects raw Bevy gamepad events, not UI actions.
//! Both MN_ADV_CONTROLLER_QA and an isolated MN_ADV_SAVE_ROOT must be specified.
use super::*;
use bevy::input::gamepad::{
    GamepadConnection, GamepadConnectionEvent, RawGamepadAxisChangedEvent,
    RawGamepadButtonChangedEvent, RawGamepadEvent,
};
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use serde::Deserialize;
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

#[derive(Resource)]
struct Driver {
    root: PathBuf,
    pad: Entity,
    seq: u64,
    last: Instant,
}

#[derive(Deserialize)]
struct Request {
    seq: u64,
    button: Option<String>,
    axis: Option<String>,
    #[serde(default)]
    value: f32,
    screenshot: Option<String>,
    connected: Option<bool>,
    #[serde(default)]
    quit: bool,
}

pub(super) fn install(app: &mut App) {
    let Some(root) = std::env::var_os("MN_ADV_CONTROLLER_QA") else {
        return;
    };
    assert!(
        std::env::var_os("MN_ADV_SAVE_ROOT").is_some(),
        "Controller QA requires isolated saves"
    );
    let root = PathBuf::from(root);
    std::fs::create_dir_all(&root).expect("QA directory");
    let pad = app.world_mut().spawn_empty().id();
    app.insert_resource(Driver {
        root,
        pad,
        seq: 0,
        last: Instant::now(),
    })
    .add_systems(Startup, connect)
    .add_systems(First, inject)
    .add_systems(Last, status);
}

fn connection(pad: Entity, connected: bool) -> GamepadConnectionEvent {
    GamepadConnectionEvent::new(
        pad,
        if connected {
            let steam_deck = crate::build_mode::is_steam_deck();
            GamepadConnection::Connected {
                name: if steam_deck {
                    "Steam Deck QA Gamepad".into()
                } else {
                    "mn-adv software QA gamepad".into()
                },
                vendor_id: steam_deck.then_some(0x28DE),
                product_id: None,
            }
        } else {
            GamepadConnection::Disconnected
        },
    )
}

fn connect(mut events: MessageWriter<GamepadConnectionEvent>, driver: Res<Driver>) {
    events.write(connection(driver.pad, true));
}

fn inject(
    mut commands: Commands,
    mut driver: ResMut<Driver>,
    mut raw: MessageWriter<RawGamepadEvent>,
    mut connections: MessageWriter<GamepadConnectionEvent>,
) {
    let Ok(data) = std::fs::read(driver.root.join("command.json")) else {
        return;
    };
    let Ok(request) = serde_json::from_slice::<Request>(&data) else {
        return;
    };
    if request.seq <= driver.seq {
        return;
    }
    driver.seq = request.seq;
    if let Some(connected) = request.connected {
        connections.write(connection(driver.pad, connected));
    }
    if let Some(button) = request.button {
        let button = match button.as_str() {
            "A" => GamepadButton::South,
            "B" => GamepadButton::East,
            "X" => GamepadButton::West,
            "Y" => GamepadButton::North,
            "Up" => GamepadButton::DPadUp,
            "Down" => GamepadButton::DPadDown,
            "Left" => GamepadButton::DPadLeft,
            "Right" => GamepadButton::DPadRight,
            "Start" => GamepadButton::Start,
            "View" => GamepadButton::Select,
            "LB" => GamepadButton::LeftTrigger,
            "RB" => GamepadButton::RightTrigger,
            "LT" => GamepadButton::LeftTrigger2,
            "RT" => GamepadButton::RightTrigger2,
            _ => panic!("Unknown QA button"),
        };
        raw.write(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(
            driver.pad,
            button,
            request.value,
        )));
    }
    if let Some(axis) = request.axis {
        let axis = match axis.as_str() {
            "LX" => GamepadAxis::LeftStickX,
            "LY" => GamepadAxis::LeftStickY,
            "RX" => GamepadAxis::RightStickX,
            "RY" => GamepadAxis::RightStickY,
            _ => panic!("Unknown QA axis"),
        };
        raw.write(RawGamepadEvent::Axis(RawGamepadAxisChangedEvent::new(
            driver.pad,
            axis,
            request.value,
        )));
    }
    if let Some(name) = request.screenshot {
        // Only filenames under the QA directory are allowed.
        assert!(std::path::Path::new(&name).components().count() == 1 && name.ends_with(".png"));
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(driver.root.join(name)));
    }
    if request.quit {
        commands.write_message(AppExit::Success);
    }
}

fn status(
    mut driver: ResMut<Driver>,
    nav: Res<ControllerState>,
    session: Res<Session>,
    state: Res<State<AppState>>,
    prefs: Res<Preferences>,
    windows: Query<&Window, With<PrimaryWindow>>,
    nodes: Query<
        (
            Entity,
            &ComputedNode,
            &UiGlobalTransform,
            Option<&UiAction>,
            Option<&SettingsSlider>,
            Option<&InheritedVisibility>,
            Option<&DisabledButton>,
        ),
        With<Button>,
    >,
    modals: Query<Entity, With<ModalRoot>>,
    blockers: Query<Entity, Or<(With<LoadingRoot>, With<SceneTransitionRoot>)>>,
    scrolls: Query<(Entity, &ScrollPosition)>,
    parents: Query<&ChildOf>,
    pads: Query<&Gamepad>,
    prompt_bars: Query<(), With<ControllerPromptBar>>,
) {
    if driver.last.elapsed() < Duration::from_millis(200) {
        return;
    }
    driver.last = Instant::now();
    let controls: Vec<_> = nodes.iter().filter(|(_, n, _, _, _, v, d)| d.is_none() && n.size().min_element() > 0. && v.is_none_or(|v| v.get()))
        .filter(|(e, _, _, _, _, _, _)| nav.scope.is_none_or(|root| descendant(*e, root, &parents)))
        .map(|(e, n, t, a, s, _, _)| serde_json::json!({
            "id": e.to_bits(), "action": a.map(|a| format!("{a:?}")), "slider": s.map(|s| format!("{s:?}")),
            "xy": [t.translation.x, t.translation.y], "size": [n.size().x, n.size().y], "focus": nav.focus == Some(e),
        })).collect();
    let value = serde_json::json!({
        "seq": driver.seq, "state": format!("{:?}", state.get()), "focused_window": windows.single().ok().map(|w| w.focused),
        "window_size": windows.single().ok().map(|w| [w.width(), w.height()]),
        "active": nav.active, "pad_connected": pads.get(driver.pad).is_ok(), "focus": nav.focus.map(Entity::to_bits),
        "prompt_bar_visible": !prompt_bars.is_empty(),
        "controller_glyphs": format!("{:?}", prefs.controller_glyphs),
        "controller_confirm": format!("{:?}", prefs.controller_confirm),
        "tv_safe_zone": format!("{:?}", prefs.tv_safe_zone),
        "modal_count": modals.iter().count(), "blockers": blockers.iter().count(), "held_skip": nav.held_skip,
        "locale": format!("{:?}", session.locale), "script": session.script_name, "ip": session.ip,
        "text": session.text, "choices": session.choices.len(), "paused": session.paused,
        "auto": session.auto, "skip": session.skip, "printer_visible": session.printer_visible,
        "master_volume": prefs.master_volume, "controls": controls,
        "scrolls": scrolls.iter().map(|(e,s)| serde_json::json!({"id":e.to_bits(),"x":s.x,"y":s.y})).collect::<Vec<_>>(),
    });
    let _ = std::fs::write(
        driver.root.join("status.json"),
        serde_json::to_vec_pretty(&value).unwrap(),
    );
}
