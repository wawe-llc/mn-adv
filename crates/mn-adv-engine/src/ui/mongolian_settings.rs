//! A three-page Mongolian settings desk sharing the save/glossary paper.
//! Keeps the existing controls and reviewed wording, with real sliders and
//! a persisted Live2D switch shared with the other locale layouts.
use super::mongolian_tips::{
    StyledButton, back, button, canvas_cursor, canvas_pointer, frame, plain, pointer_highlight,
    rect, vertical,
};
use super::*;

const PAPER: Color = Color::srgb_u8(241, 241, 243);
const INK: Color = Color::srgb_u8(38, 85, 155);
const FAINT: Color = Color::srgb(0.72, 0.77, 0.84);
const TOP: f32 = 197.;
const HEIGHT: f32 = 112.;
const ROW_X: f32 = 262.;
const ROW_W: f32 = 780.;

#[derive(Component)]
pub(super) struct NativeSlider {
    width: f32,
}
#[derive(Component)]
struct Fill {
    kind: SettingsSlider,
    travel: f32,
}
#[derive(Component)]
struct Knob {
    kind: SettingsSlider,
    travel: f32,
}
#[derive(Component)]
struct Value(SettingsSlider);
#[derive(Component)]
struct Stepper {
    kind: SettingsSlider,
    direction: i8,
}
#[derive(Component)]
struct Panel;
#[derive(Component)]
struct NavButton;
#[derive(Component)]
struct NavLabel(&'static str);
#[derive(Resource, Default)]
struct NavTextures(std::collections::HashMap<&'static str, (Handle<Image>, Vec2)>);
#[derive(Resource, Default)]
pub(super) struct SliderDrag {
    pointer: Option<GalleryPointer>,
    entity: Option<Entity>,
    dirty: bool,
}
impl SliderDrag {
    pub(super) fn is_active(&self) -> bool {
        self.pointer.is_some()
    }
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<SliderDrag>()
        .init_resource::<NavTextures>()
        .add_systems(Update, sync_nav_labels.after(handle_actions))
        .add_systems(Update, pointer.after(handle_actions))
        .add_systems(Update, sync.after(pointer).after(handle_actions));
}

fn value_label(kind: SettingsSlider, prefs: &Preferences) -> String {
    match kind {
        SettingsSlider::TextSpeed => format!("{:.0}", prefs.text_speed),
        SettingsSlider::AutoDelay => format!("{:.1}", prefs.auto_delay),
        SettingsSlider::MasterVolume => format!("{:.0}%", prefs.master_volume * 100.),
        SettingsSlider::BgmVolume => format!("{:.0}%", prefs.bgm_volume * 100.),
        SettingsSlider::SfxVolume => format!("{:.0}%", prefs.sfx_volume * 100.),
        SettingsSlider::VoiceVolume => format!("{:.0}%", prefs.voice_volume * 100.),
    }
}

fn progress(fraction: f32, width: f32) -> f32 {
    ((fraction * width - 12.) / (width - 24.).max(1.)).clamp(0., 1.)
}

fn heading(
    p: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    text: &str,
    width: f32,
    top: f32,
    height: f32,
    size: f32,
) {
    let cols = mongolian_columns_by_width_for_font(
        text,
        size,
        mongolian_column_usable_height(height),
        usize::MAX,
        MONGOLIAN_UI_FONT_BYTES(),
    );
    let ink_width = cols.len().max(1) as f32 * 34.;
    vertical(
        p,
        assets,
        text,
        rect((width - ink_width) * 0.5, top, ink_width, height),
        size,
        height,
        34.,
    );
}

// A compact form row, not a large decorative card: native label, current
// value, rail and +/- controls share the same visual line.
fn panel(
    p: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    y: f32,
    label: &str,
    body: impl FnOnce(&mut ChildSpawnerCommands),
) {
    p.spawn((
        Panel,
        rect(ROW_X, y, ROW_W, HEIGHT),
        BackgroundColor(PAPER),
        Pickable::IGNORE,
    ))
    .with_children(|p| {
        p.spawn((
            rect(0., HEIGHT - 1., ROW_W, 1.),
            BackgroundColor(FAINT),
            Pickable::IGNORE,
        ));
        p.spawn((
            rect(166., 16., 1., 80.),
            BackgroundColor(FAINT),
            Pickable::IGNORE,
        ));
        p.spawn((rect(12., 6., 144., 100.), Pickable::IGNORE))
            .with_children(|p| heading(p, assets, label, 144., 0., 100., 21.));
        body(p);
    });
}

fn step(
    p: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    x: f32,
    label: &str,
    action: UiAction,
    disabled: bool,
    kind: SettingsSlider,
    direction: i8,
) {
    let mut b = p.spawn((
        Button,
        action,
        StyledButton,
        Stepper { kind, direction },
        Node {
            border: UiRect::all(px(1.)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..rect(x, 34., 44., 44.)
        },
        BackgroundColor(PAPER),
        BorderColor::all(INK),
    ));
    if disabled {
        b.insert(DisabledButton);
    }
    b.with_children(|p| {
        plain(p, assets, label, Node::default(), 25., INK);
        pointer_highlight(p);
    });
}

fn slider_panel(
    p: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    prefs: &Preferences,
    y: f32,
    label: &str,
    kind: SettingsSlider,
    less: UiAction,
    more: UiAction,
) {
    panel(p, assets, y, label, |p| {
        p.spawn((
            Value(kind),
            Text::new(value_label(kind, prefs)),
            TextFont {
                font: assets.load(FONT),
                font_size: 24.,
                ..default()
            },
            TextColor(INK),
            TextLayout::new_with_justify(Justify::Center),
            rect(182., 36., 84., 36.),
            Pickable::IGNORE,
        ));
        let w = 342.;
        let travel = w - 24.;
        let at = settings_slider_value(kind, prefs);
        p.spawn((
            Button,
            InvisibleButton,
            kind,
            NativeSlider { width: w },
            rect(282., 34., w, 44.),
            BackgroundColor(Color::NONE),
        ))
        .with_children(|p| {
            p.spawn((
                rect(12., 20., travel, 3.),
                BackgroundColor(FAINT),
                Pickable::IGNORE,
            ));
            p.spawn((
                Fill { kind, travel },
                rect(12., 20., at * travel, 3.),
                BackgroundColor(INK),
                Pickable::IGNORE,
            ));
            p.spawn((
                Knob { kind, travel },
                Node {
                    border: UiRect::all(px(2.)),
                    border_radius: BorderRadius::all(px(8.)),
                    ..rect(5. + at * travel, 14., 14., 14.)
                },
                BackgroundColor(PAPER),
                BorderColor::all(INK),
                Pickable::IGNORE,
            ));
        });
        let (min, max) = match kind {
            SettingsSlider::TextSpeed => ("20", "120"),
            SettingsSlider::AutoDelay => ("0.5", "5.0"),
            _ => ("0%", "100%"),
        };
        plain(p, assets, min, rect(294., 82., 50., 14.), 11., INK);
        plain(p, assets, max, rect(576., 82., 50., 14.), 11., INK);
        step(p, assets, 648., "-", less, at <= 0., kind, -1);
        step(p, assets, 704., "+", more, at >= 1., kind, 1);
    });
}

pub(super) fn spawn(
    commands: &mut Commands,
    assets: &AssetServer,
    prefs: &Preferences,
    tab: SettingsTab,
) {
    spawn_with_display_options(
        commands,
        assets,
        prefs,
        tab,
        crate::build_mode::desktop_display_settings_enabled(),
    );
}

fn spawn_with_display_options(
    commands: &mut Commands,
    assets: &AssetServer,
    prefs: &Preferences,
    tab: SettingsTab,
    show_desktop_display: bool,
) {
    spawn_with_options(
        commands,
        assets,
        prefs,
        tab,
        show_desktop_display,
        crate::build_mode::live2d_settings_enabled(),
    );
}

fn spawn_with_options(
    commands: &mut Commands,
    assets: &AssetServer,
    prefs: &Preferences,
    tab: SettingsTab,
    show_desktop_display: bool,
    show_live2d: bool,
) {
    let (prev_tab, next_tab) = match tab {
        SettingsTab::Basic => (SettingsTab::Controller, SettingsTab::Text),
        SettingsTab::Text => (SettingsTab::Basic, SettingsTab::Sound),
        SettingsTab::Sound => (SettingsTab::Text, SettingsTab::Controller),
        SettingsTab::Controller => (SettingsTab::Sound, SettingsTab::Basic),
    };
    commands
        .spawn((
            ModalRoot,
            controller::ControllerPromptKind::Settings,
            controller::ControllerShoulderNav {
                prev: Some(UiAction::SettingsTab(prev_tab)),
                next: Some(UiAction::SettingsTab(next_tab)),
            },
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(PAPER),
            GlobalZIndex(50),
        ))
        .with_children(|root| {
            root.spawn((ReferenceStage, reference_stage_node()))
                .with_children(|p| {
                    p.spawn((
                        rect(24., 32., 1232., 656.),
                        BackgroundColor(PAPER),
                        Pickable::IGNORE,
                    ))
                    .with_children(|p| frame(p, assets, 1232., 656., 0.5));
                    p.spawn((
                        rect(176., 112., 1.5, 476.),
                        BackgroundColor(INK),
                        Pickable::IGNORE,
                    ));
                    p.spawn((
                        rect(181., 112., 0.75, 476.),
                        BackgroundColor(FAINT),
                        Pickable::IGNORE,
                    ));
                    vertical(
                        p,
                        assets,
                        MN_UI_SETTINGS,
                        rect(78., 116., 48., 178.),
                        32.,
                        178.,
                        38.,
                    );
                    // The same narrow ornament frame and ink-centered label as
                    // Back, independently applied to each unnumbered section.
                    for (i, (target, label)) in [
                        (SettingsTab::Basic, MN_UI_WINDOW),
                        (SettingsTab::Text, "ᠦᠰᠦᠭ"),
                        (SettingsTab::Sound, "ᠳᠠᠭᠤ"),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let y = 250. + i as f32 * 108.;
                        let mut item = p.spawn((
                            Button,
                            UiAction::SettingsTab(target),
                            StyledButton,
                            NavButton,
                            rect(79., y, 48., 100.),
                            BackgroundColor(PAPER),
                            BorderColor::all(INK),
                        ));
                        if target == tab {
                            item.insert(DisabledButton);
                        }
                        item.with_children(|p| {
                            frame(p, assets, 48., 100., 0.16);
                            p.spawn((
                                NavLabel(label),
                                ImageNode {
                                    image: Handle::default(),
                                    color: INK,
                                    ..default()
                                },
                                Node::default(),
                                Visibility::Hidden,
                                Pickable::IGNORE,
                            ));
                            if target == tab {
                                p.spawn((
                                    rect(-6., 20., 2., 60.),
                                    BackgroundColor(INK),
                                    Pickable::IGNORE,
                                ));
                            }
                        });
                    }
                    match tab {
                        SettingsTab::Basic => {
                            panel(p, assets, 253., MN_UI_SWITCH_LANGUAGE, |p| {
                                p.spawn((rect(180., 6., 436., 100.), Pickable::IGNORE))
                                    .with_children(|p| {
                                        heading(p, assets, "ᠮᠣᠩᠭᠣᠯ", 436., 0., 100., 23.)
                                    });
                                button(
                                    p,
                                    assets,
                                    UiAction::ChangeLocale,
                                    Node {
                                        border: UiRect::all(px(1.)),
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        ..rect(648., 34., 100., 44.)
                                    },
                                    "→",
                                    false,
                                );
                            });
                            if show_desktop_display {
                                panel(p, assets, 365., "ᠳᠡᠯᠭᠡᠴᠡ", |p| {
                                    p.spawn((rect(180., 6., 436., 100.), Pickable::IGNORE))
                                        .with_children(|p| {
                                            heading(
                                                p,
                                                assets,
                                                if prefs.fullscreen {
                                                    "ᠪᠦᠬᠦ ᠳᠡᠯᠭᠡᠴᠡ"
                                                } else {
                                                    MN_UI_WINDOW
                                                },
                                                436.,
                                                0.,
                                                100.,
                                                23.,
                                            )
                                        });
                                    for (fullscreen, x, label) in
                                        [(false, 648., "←"), (true, 704., "→")]
                                    {
                                        button(
                                            p,
                                            assets,
                                            UiAction::SetFullscreen(fullscreen),
                                            Node {
                                                border: UiRect::all(px(1.)),
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::Center,
                                                ..rect(x, 34., 44., 44.)
                                            },
                                            label,
                                            prefs.fullscreen == fullscreen,
                                        );
                                    }
                                });
                            }
                            if show_live2d {
                                p.spawn((Panel, rect(ROW_X, if show_desktop_display { 477. } else { 365. }, ROW_W, HEIGHT),
                                    BackgroundColor(PAPER), Pickable::IGNORE)).with_children(|p| {
                                    plain(p, assets, "Live2D", rect(28., 40., 140., 40.), 25., INK);
                                    for (enabled, x, label) in [(true, 300., "ON"), (false, 460., "OFF")] {
                                        button(p, assets, UiAction::SetLive2d(enabled), Node {
                                            border: UiRect::all(px(1.)), align_items: AlignItems::Center,
                                            justify_content: JustifyContent::Center, ..rect(x, 34., 120., 44.)
                                        }, label, prefs.live2d_enabled == enabled);
                                    }
                                });
                            }
                        }
                        SettingsTab::Text => {
                            slider_panel(
                                p,
                                assets,
                                prefs,
                                253.,
                                MN_UI_TEXT_SPEED,
                                SettingsSlider::TextSpeed,
                                UiAction::TextSpeed(-1),
                                UiAction::TextSpeed(1),
                            );
                            slider_panel(
                                p,
                                assets,
                                prefs,
                                365.,
                                MN_UI_AUTO_DELAY,
                                SettingsSlider::AutoDelay,
                                UiAction::AutoDelay(-1),
                                UiAction::AutoDelay(1),
                            );
                        }
                        SettingsTab::Sound => {
                            for (i, (label, kind, less, more)) in [
                                (
                                    MN_UI_MASTER_VOLUME,
                                    SettingsSlider::MasterVolume,
                                    UiAction::MasterVolume(-1),
                                    UiAction::MasterVolume(1),
                                ),
                                (
                                    MN_UI_BGM_VOLUME,
                                    SettingsSlider::BgmVolume,
                                    UiAction::BgmVolume(-1),
                                    UiAction::BgmVolume(1),
                                ),
                                (
                                    MN_UI_SFX_VOLUME,
                                    SettingsSlider::SfxVolume,
                                    UiAction::SfxVolume(-1),
                                    UiAction::SfxVolume(1),
                                ),
                            ]
                            .into_iter()
                            .enumerate()
                            {
                                slider_panel(
                                    p,
                                    assets,
                                    prefs,
                                    TOP + i as f32 * HEIGHT,
                                    label,
                                    kind,
                                    less,
                                    more,
                                );
                            }
                        }
                        SettingsTab::Controller => {
                            let glyphs = [
                                (crate::save::ControllerGlyphStyle::Auto, "Auto"),
                                (crate::save::ControllerGlyphStyle::Xbox, "Xbox"),
                                (crate::save::ControllerGlyphStyle::PlayStation, "PS"),
                                (crate::save::ControllerGlyphStyle::Nintendo, "Switch"),
                            ];
                            p.spawn((Panel, rect(ROW_X, TOP, ROW_W, HEIGHT), BackgroundColor(PAPER), Pickable::IGNORE))
                                .with_children(|p| {
                                    p.spawn((rect(0., HEIGHT - 1., ROW_W, 1.), BackgroundColor(FAINT), Pickable::IGNORE));
                                    plain(p, assets, "Icons", rect(28., 40., 140., 40.), 22., INK);
                                    for (i, (style, label)) in glyphs.into_iter().enumerate() {
                                        button(p, assets, UiAction::SetControllerGlyphs(style), Node {
                                            border: UiRect::all(px(1.)), align_items: AlignItems::Center,
                                            justify_content: JustifyContent::Center,
                                            ..rect(200. + i as f32 * 140., 34., 124., 44.)
                                        }, label, prefs.controller_glyphs == style);
                                    }
                                });
                            let confirms = [
                                (crate::save::ControllerConfirmMode::Auto, "Auto"),
                                (crate::save::ControllerConfirmMode::Standard, "South"),
                                (crate::save::ControllerConfirmMode::Swapped, "East"),
                            ];
                            p.spawn((Panel, rect(ROW_X, TOP + HEIGHT, ROW_W, HEIGHT), BackgroundColor(PAPER), Pickable::IGNORE))
                                .with_children(|p| {
                                    p.spawn((rect(0., HEIGHT - 1., ROW_W, 1.), BackgroundColor(FAINT), Pickable::IGNORE));
                                    plain(p, assets, "Confirm", rect(28., 40., 140., 40.), 22., INK);
                                    for (i, (mode, label)) in confirms.into_iter().enumerate() {
                                        button(p, assets, UiAction::SetControllerConfirm(mode), Node {
                                            border: UiRect::all(px(1.)), align_items: AlignItems::Center,
                                            justify_content: JustifyContent::Center,
                                            ..rect(200. + i as f32 * 185., 34., 165., 44.)
                                        }, label, prefs.controller_confirm == mode);
                                    }
                                });
                            p.spawn((Panel, rect(ROW_X, TOP + HEIGHT * 2., ROW_W, HEIGHT), BackgroundColor(PAPER), Pickable::IGNORE))
                                .with_children(|p| {
                                    p.spawn((rect(0., HEIGHT - 1., ROW_W, 1.), BackgroundColor(FAINT), Pickable::IGNORE));
                                    plain(p, assets, "Prompts", rect(28., 40., 140., 40.), 22., INK);
                                    for (enabled, x, label) in [(true, 200., "ON"), (false, 385., "OFF")] {
                                        button(p, assets, UiAction::SetControllerPrompts(enabled), Node {
                                            border: UiRect::all(px(1.)), align_items: AlignItems::Center,
                                            justify_content: JustifyContent::Center,
                                            ..rect(x, 34., 165., 44.)
                                        }, label, prefs.controller_prompts_enabled == enabled);
                                    }
                                });
                            let zones = [
                                (crate::save::TvSafeZone::Off, "Full"),
                                (crate::save::TvSafeZone::Compact95, "Compact"),
                                (crate::save::TvSafeZone::Console90, "Console"),
                            ];
                            p.spawn((Panel, rect(ROW_X, TOP + HEIGHT * 3., ROW_W, HEIGHT), BackgroundColor(PAPER), Pickable::IGNORE))
                                .with_children(|p| {
                                    plain(p, assets, "Safe Zone", rect(28., 40., 140., 40.), 22., INK);
                                    for (i, (zone, label)) in zones.into_iter().enumerate() {
                                        button(p, assets, UiAction::SetTvSafeZone(zone), Node {
                                            border: UiRect::all(px(1.)), align_items: AlignItems::Center,
                                            justify_content: JustifyContent::Center,
                                            ..rect(200. + i as f32 * 185., 34., 165., 44.)
                                        }, label, prefs.tv_safe_zone == zone);
                                    }
                                });
                        }
                    }
                    p.spawn((
                        rect(214., 608., 876., 1.),
                        BackgroundColor(FAINT),
                        Pickable::IGNORE,
                    ));
                    button(
                        p,
                        assets,
                        UiAction::SettingsTab(SettingsTab::Controller),
                        Node {
                            border: UiRect::all(px(1.)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..rect(920., 620., 150., 44.)
                        },
                        "Gamepad",
                        tab == SettingsTab::Controller,
                    );
                    back(p, assets, UiAction::CloseModal);
                });
        });
}

fn sync_nav_labels(
    mut images: ResMut<Assets<Image>>,
    mut cache: ResMut<NavTextures>,
    mut labels: Query<(&NavLabel, &mut ImageNode, &mut Node, &mut Visibility)>,
) {
    for (label, mut image, mut node, mut visible) in &mut labels {
        if image.image != Handle::<Image>::default() {
            continue;
        }
        if !cache.0.contains_key(label.0) {
            let Some((mut texture, mut size)) = rasterize_mongolian_column(label.0, 19.) else {
                continue;
            };
            if size.y > 64. {
                let Some(fitted) = rasterize_mongolian_column(label.0, 19. * 64. / size.y) else {
                    continue;
                };
                (texture, size) = fitted;
            }
            cache.0.insert(label.0, (images.add(texture), size));
        }
        let (handle, size) = cache.0.get(label.0).unwrap();
        image.image = handle.clone();
        *node = rect((48. - size.x) * 0.5, (100. - size.y) * 0.5, size.x, size.y);
        *visible = Visibility::Inherited;
    }
}

fn sync(
    prefs: Res<Preferences>,
    mut commands: Commands,
    steps: Query<(Entity, &Stepper, Option<&DisabledButton>)>,
    mut fills: Query<(&Fill, &mut Node), Without<Knob>>,
    mut knobs: Query<(&Knob, &mut Node), Without<Fill>>,
    mut values: Query<(&Value, &mut Text)>,
) {
    for (fill, mut node) in &mut fills {
        let width = px(settings_slider_value(fill.kind, &prefs) * fill.travel);
        if node.width != width {
            node.width = width;
        }
    }
    for (knob, mut node) in &mut knobs {
        let left = px(5. + settings_slider_value(knob.kind, &prefs) * knob.travel);
        if node.left != left {
            node.left = left;
        }
    }
    for (value, mut text) in &mut values {
        let label = value_label(value.0, &prefs);
        if text.0 != label {
            text.0 = label;
        }
    }
    for (entity, step, disabled) in &steps {
        let at = settings_slider_value(step.kind, &prefs);
        let blocked = if step.direction < 0 {
            at <= 0.0001
        } else {
            at >= 0.9999
        };
        if blocked && disabled.is_none() {
            commands.entity(entity).insert(DisabledButton);
        } else if !blocked && disabled.is_some() {
            commands.entity(entity).remove::<DisabledButton>();
        }
    }
}

fn finish(drag: &mut SliderDrag, store: &SaveStore, prefs: &Preferences) {
    if drag.dirty {
        store.save_preferences(prefs);
    }
    *drag = SliderDrag::default();
}

fn pointer(
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut drag: ResMut<SliderDrag>,
    mut prefs: ResMut<Preferences>,
    store: Res<SaveStore>,
    sliders: Query<(
        Entity,
        &SettingsSlider,
        &NativeSlider,
        &ComputedNode,
        &UiGlobalTransform,
    )>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let start = touches
        .iter_just_pressed()
        .next()
        .map(|t| {
            (
                GalleryPointer::Touch(t.id()),
                canvas_pointer(window, t.position() * window.scale_factor()),
            )
        })
        .or_else(|| {
            mouse
                .just_pressed(MouseButton::Left)
                .then(|| canvas_cursor(window))
                .flatten()
                .map(|p| (GalleryPointer::Mouse, p))
        });
    if drag.pointer.is_none() {
        if let Some((id, point)) = start {
            if let Some((entity, ..)) = sliders
                .iter()
                .find(|(_, _, _, n, t)| n.contains_point(**t, point))
            {
                drag.pointer = Some(id);
                drag.entity = Some(entity);
            }
        }
    }
    let Some(id) = drag.pointer else {
        return;
    };
    let Some(entity) = drag.entity else {
        finish(&mut drag, &store, &prefs);
        return;
    };
    let Ok((_, kind, spec, node, transform)) = sliders.get(entity) else {
        finish(&mut drag, &store, &prefs);
        return;
    };
    let (point, released) = match id {
        GalleryPointer::Mouse => (canvas_cursor(window), !mouse.pressed(MouseButton::Left)),
        GalleryPointer::Touch(id) => {
            let held = touches.get_pressed(id);
            let released = touches.iter_just_released().find(|t| t.id() == id);
            (
                held.or(released)
                    .map(|t| canvas_pointer(window, t.position() * window.scale_factor())),
                held.is_none(),
            )
        }
    };
    if let Some(point) = point {
        if let Some(inverse) = transform.try_inverse() {
            let fraction = inverse.transform_point2(point).x / node.size().x.max(1.) + 0.5;
            drag.dirty |=
                set_settings_slider_value(*kind, &mut prefs, progress(fraction, spec.width));
        }
    }
    if released || point.is_none() {
        finish(&mut drag, &store, &prefs);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_and_fullscreen_have_distinct_idempotent_buttons() {
        for fullscreen in [false, true] {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
                .init_asset::<Font>()
                .init_asset::<Image>();
            let assets = app.world().resource::<AssetServer>().clone();
            spawn(
                &mut app.world_mut().commands(),
                &assets,
                &Preferences {
                    fullscreen,
                    ..Preferences::default()
                },
                SettingsTab::Basic,
            );
            app.world_mut().flush();
            let world = app.world_mut();
            let mut seen = 0;
            for (action, node, disabled) in world
                .query::<(&UiAction, &Node, Option<&DisabledButton>)>()
                .iter(world)
            {
                if let UiAction::SetFullscreen(value) = action {
                    seen += 1;
                    assert_eq!(node.width, px(44.));
                    assert_eq!(node.height, px(44.));
                    assert_eq!(disabled.is_some(), *value == fullscreen);
                    assert_eq!(node.left, px(if *value { 704. } else { 648. }));
                }
                assert!(!matches!(action, UiAction::ToggleFullscreen));
            }
            assert_eq!(seen, 2);
        }
    }

    #[test]
    fn mobile_basic_settings_hides_window_mode_panel() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Font>()
            .init_asset::<Image>();
        let assets = app.world().resource::<AssetServer>().clone();
        spawn_with_display_options(
            &mut app.world_mut().commands(),
            &assets,
            &Preferences::default(),
            SettingsTab::Basic,
            false,
        );
        app.world_mut().flush();
        let world = app.world_mut();
        let actions = world.query::<&UiAction>().iter(world).cloned().collect::<Vec<_>>();
        assert!(actions.iter().any(|action| matches!(action, UiAction::ChangeLocale)));
        assert!(
            !actions.iter().any(|action| matches!(
                action,
                UiAction::SetFullscreen(_) | UiAction::ToggleFullscreen
            ))
        );
    }
    #[test]
    fn rails_reach_both_bounds_at_all_native_card_widths() {
        for width in [342.] {
            assert_eq!(progress(12. / width, width), 0.);
            assert_eq!(progress((width - 12.) / width, width), 1.);
            assert!((progress(0.5, width) - 0.5).abs() < 0.0001);
            assert_eq!(progress(-1., width), 0.);
            assert_eq!(progress(2., width), 1.);
        }
    }
    #[test]
    fn grouped_pages_keep_the_original_controls_on_screen() {
        for (tab, count) in [
            (SettingsTab::Basic, 0),
            (SettingsTab::Text, 2),
            (SettingsTab::Sound, 3),
        ] {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
                .init_asset::<Font>()
                .init_asset::<Image>();
            let assets = app.world().resource::<AssetServer>().clone();
            spawn(
                &mut app.world_mut().commands(),
                &assets,
                &Preferences::default(),
                tab,
            );
            app.world_mut().flush();
            let world = app.world_mut();
            assert_eq!(
                world
                    .query_filtered::<Entity, With<NativeSlider>>()
                    .iter(world)
                    .count(),
                count
            );
            for node in world.query_filtered::<&Node, With<Panel>>().iter(world) {
                let (Val::Px(x), Val::Px(w)) = (node.left, node.width) else {
                    panic!()
                };
                assert!(x == ROW_X && w == ROW_W && node.height == px(HEIGHT));
                let Val::Px(y) = node.top else { panic!() };
                assert!(y >= TOP && y + HEIGHT <= 608.);
            }
            assert!(TOP + 3. * HEIGHT + 6. < 608.);
        }
    }

    #[test]
    fn step_buttons_reenable_after_a_slider_leaves_its_bound() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Preferences {
                master_volume: 0.,
                ..Preferences::default()
            })
            .add_systems(Update, sync);
        let entity = app
            .world_mut()
            .spawn((
                Node::default(),
                Stepper {
                    kind: SettingsSlider::MasterVolume,
                    direction: -1,
                },
            ))
            .id();
        app.update();
        assert!(app.world().get::<DisabledButton>(entity).is_some());
        app.world_mut().resource_mut::<Preferences>().master_volume = 0.5;
        app.update();
        assert!(app.world().get::<DisabledButton>(entity).is_none());
        app.world_mut().resource_mut::<Preferences>().master_volume = 1.;
        app.world_mut()
            .get_mut::<Stepper>(entity)
            .unwrap()
            .direction = 1;
        app.update();
        assert!(app.world().get::<DisabledButton>(entity).is_some());
    }
    #[test]
    fn navigation_uses_three_independent_back_sized_frames_without_numbers() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Font>()
            .init_asset::<Image>();
        let assets = app.world().resource::<AssetServer>().clone();
        spawn(
            &mut app.world_mut().commands(),
            &assets,
            &Preferences::default(),
            SettingsTab::Basic,
        );
        app.world_mut().flush();
        let world = app.world_mut();
        let nodes: Vec<_> = world
            .query_filtered::<&Node, With<NavButton>>()
            .iter(world)
            .collect();
        assert_eq!(nodes.len(), 3);
        assert!(
            nodes
                .iter()
                .all(|n| n.width == px(48.) && n.height == px(100.))
        );
        assert_eq!(world.query::<&NavLabel>().iter(world).count(), 3);
        assert!(
            world
                .query::<&Text>()
                .iter(world)
                .all(|t| t.0 == "Live2D" || !t.0.chars().any(|c| c.is_ascii_digit()))
        );
        for label in [MN_UI_WINDOW, "ᠦᠰᠦᠭ", "ᠳᠠᠭᠤ"] {
            let (image, size) = rasterize_mongolian_column(label, 19.).unwrap();
            assert!(size.x < 26. && size.y <= 64. && image.data.is_some());
        }
    }

    #[test]
    fn live2d_switch_has_distinct_actions_and_reflects_saved_state_on_mobile_and_desktop() {
        for desktop in [false, true] {
            for enabled in [false, true] {
                let mut app = App::new();
                app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
                    .init_asset::<Font>().init_asset::<Image>();
                let assets = app.world().resource::<AssetServer>().clone();
                let prefs = Preferences { live2d_enabled: enabled, ..default() };
                spawn_with_display_options(&mut app.world_mut().commands(), &assets, &prefs,
                    SettingsTab::Basic, desktop);
                app.world_mut().flush();
                let world = app.world_mut();
                let mut states = Vec::new();
                for (action, disabled) in world.query::<(&UiAction, Option<&DisabledButton>)>().iter(world) {
                    if let UiAction::SetLive2d(value) = action {
                        assert_eq!(disabled.is_some(), *value == enabled);
                        states.push(*value);
                    }
                }
                states.sort();
                assert_eq!(states, vec![false, true]);
            }
        }
    }

    #[test]
    fn android_mongolian_settings_hides_live2d_switch() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Font>()
            .init_asset::<Image>();
        let assets = app.world().resource::<AssetServer>().clone();
        let prefs = Preferences::default();
        spawn_with_options(
            &mut app.world_mut().commands(),
            &assets,
            &prefs,
            SettingsTab::Basic,
            false,
            false,
        );
        app.world_mut().flush();
        let world = app.world_mut();
        assert!(
            !world
                .query::<&UiAction>()
                .iter(world)
                .any(|action| matches!(action, UiAction::SetLive2d(_)))
        );
        assert!(
            !world
                .query::<&Text>()
                .iter(world)
                .any(|text| text.0 == "Live2D")
        );
    }
}
