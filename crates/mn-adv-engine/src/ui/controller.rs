//! Native gamepad navigation. Shares UiAction with pointer input; never injects
//! mouse/keyboard events and never mutates Interaction to simulate a click.
use super::*;
use crate::save::{ControllerConfirmMode, ControllerGlyphStyle};

#[cfg(all(feature = "controller-qa", not(target_arch = "wasm32")))]
mod qa;

#[derive(Message)]
pub(super) struct ControllerAction(pub UiAction);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ControllerFamily {
    Xbox,
    PlayStation,
    Nintendo,
}

pub(crate) fn detect_family(vendor_id: Option<u16>, name: Option<&str>) -> ControllerFamily {
    if vendor_id == Some(0x054C) {
        return ControllerFamily::PlayStation;
    }
    if vendor_id == Some(0x057E) {
        return ControllerFamily::Nintendo;
    }
    if let Some(raw) = name {
        let low = raw.to_ascii_lowercase();
        if low.contains("dualsense")
            || low.contains("dualshock")
            || low.contains("playstation")
            || low.contains("ps4")
            || low.contains("ps5")
        {
            return ControllerFamily::PlayStation;
        }
        if low.contains("nintendo")
            || low.contains("switch")
            || low.contains("joy-con")
            || low.contains("pro controller")
        {
            return ControllerFamily::Nintendo;
        }
    }
    ControllerFamily::Xbox
}

pub(crate) fn effective_glyph_family(
    pref: ControllerGlyphStyle,
    detected: ControllerFamily,
) -> ControllerFamily {
    match pref {
        ControllerGlyphStyle::Auto => detected,
        ControllerGlyphStyle::Xbox => ControllerFamily::Xbox,
        ControllerGlyphStyle::PlayStation => ControllerFamily::PlayStation,
        ControllerGlyphStyle::Nintendo => ControllerFamily::Nintendo,
    }
}

pub(crate) fn east_is_confirm(mode: ControllerConfirmMode, detected: ControllerFamily) -> bool {
    match mode {
        ControllerConfirmMode::Auto => detected == ControllerFamily::Nintendo,
        ControllerConfirmMode::Standard => false,
        ControllerConfirmMode::Swapped => true,
    }
}

#[derive(Component, Clone, Copy, Debug)]
pub(super) struct ControllerShoulderNav {
    pub prev: Option<UiAction>,
    pub next: Option<UiAction>,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ControllerPromptKind {
    Settings,
    SaveLoad,
    Tips,
    Backlog,
    Gallery,
    CgViewer,
    Pause,
    Confirmation,
    Paywall,
}

#[derive(Component)]
struct ControllerPromptBar;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}
impl Direction {
    fn vector(self) -> Vec2 {
        match self {
            Self::Up => Vec2::NEG_Y,
            Self::Down => Vec2::Y,
            Self::Left => Vec2::NEG_X,
            Self::Right => Vec2::X,
        }
    }
}

#[derive(Default)]
struct Repeat {
    direction: Option<Direction>,
    remaining: f32,
}
impl Repeat {
    fn tick(&mut self, direction: Option<Direction>, dt: f32) -> Option<Direction> {
        if direction != self.direction {
            self.direction = direction;
            self.remaining = 0.35;
            return direction;
        }
        direction?;
        self.remaining -= dt.min(0.1);
        if self.remaining <= 0.0 {
            self.remaining = 0.12;
            direction
        } else {
            None
        }
    }
}

fn direction(v: Vec2) -> Option<Direction> {
    if !v.is_finite() || v.abs().max_element() < 0.5 {
        return None;
    }
    Some(if v.x.abs() > v.y.abs() {
        if v.x > 0.0 {
            Direction::Right
        } else {
            Direction::Left
        }
    } else if v.y > 0.0 {
        Direction::Up
    } else {
        Direction::Down
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PromptSignature {
    state: AppState,
    modal_kind: Option<ControllerPromptKind>,
    family: ControllerFamily,
    east_confirm: bool,
    locale: Locale,
    choices_open: bool,
    printer_visible: bool,
    has_shoulder_nav: bool,
}

#[derive(Resource, Default)]
pub(super) struct ControllerState {
    pub(super) held_skip: bool,
    pad: Option<Entity>,
    active: bool,
    focus: Option<Entity>,
    scope: Option<Entity>,
    repeat: Repeat,
    cursor: Option<Vec2>,
    require_neutral: bool,
    lt_pressed: bool,
    detected_family: Option<ControllerFamily>,
    modal_kind: Option<ControllerPromptKind>,
    has_shoulder_nav: bool,
    prompt_signature: Option<PromptSignature>,
}

#[derive(Component)]
struct ControllerOutline;

#[derive(Clone, Copy)]
enum Target {
    Action(UiAction),
    Slider(SettingsSlider),
}
#[derive(Clone, Copy)]
struct Candidate {
    entity: Entity,
    center: Vec2,
    half_size: Vec2,
    target: Target,
    order: u32,
    on_screen: bool,
}

fn choose_neighbor(candidates: &[Candidate], current: Entity, dir: Direction) -> Option<Entity> {
    let from = candidates.iter().find(|c| c.entity == current)?;
    let axis = dir.vector();
    candidates
        .iter()
        .filter_map(|c| {
            if c.entity == current {
                return None;
            }
            let delta = c.center - from.center;
            let forward = delta.dot(axis);
            if forward <= 1.0 {
                return None;
            }
            let cross = delta.perp_dot(axis).abs();
            // Prefer the same row/column, including differently sized cards.
            let extent = if matches!(dir, Direction::Left | Direction::Right) {
                c.half_size.y + from.half_size.y
            } else {
                c.half_size.x + from.half_size.x
            };
            // A bounded lane preference: a distant footer must not beat the
            // nearby settings field just because the field is slightly offset.
            let gap = (cross - extent - 4.0).max(0.0);
            let lane_penalty = if gap == 0.0 { 0.0 } else { 200.0 + gap * 4.0 };
            Some((c, lane_penalty + forward + cross * 0.25))
        })
        .min_by(|(a, x), (b, y)| x.total_cmp(y).then(a.order.cmp(&b.order)))
        .map(|(c, _)| c.entity)
}

fn descendant(mut entity: Entity, root: Entity, parents: &Query<&ChildOf>) -> bool {
    for _ in 0..128 {
        if entity == root {
            return true;
        }
        let Ok(parent) = parents.get(entity) else {
            return false;
        };
        entity = parent.0;
    }
    false
}

#[derive(SystemParam)]
struct NavEnv<'w, 's> {
    windows: Query<
        'w,
        's,
        (&'static Window, Option<&'static mut bevy::window::CursorOptions>),
        With<PrimaryWindow>,
    >,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    touches: Option<Res<'w, Touches>>,
}

#[derive(SystemParam)]
struct Controls<'w, 's> {
    nodes: Query<
        'w,
        's,
        (
            Entity,
            &'static ComputedNode,
            &'static UiGlobalTransform,
            Option<&'static InheritedVisibility>,
            Option<&'static DisabledButton>,
            Option<&'static UiAction>,
            Option<&'static GalleryItemAction>,
            Option<&'static TipsItemAction>,
            Option<&'static SettingsSlider>,
            Option<&'static CalculatedClip>,
        ),
        With<Button>,
    >,
    roots: Query<
        'w,
        's,
        (
            Entity,
            &'static ComputedNode,
            Option<&'static ControllerPromptKind>,
            Option<&'static ControllerShoulderNav>,
        ),
        With<ModalRoot>,
    >,
    shoulder_nodes: Query<'w, 's, (Entity, &'static ControllerShoulderNav)>,
    dropdowns: Query<'w, 's, (Entity, &'static ComputedNode), With<SettingsDropdownRoot>>,
    parents: Query<'w, 's, &'static ChildOf>,
    blockers: Query<'w, 's, Entity, Or<(With<LoadingRoot>, With<SceneTransitionRoot>)>>,
    outlines: Query<'w, 's, Entity, With<ControllerOutline>>,
    scrolls: Query<
        'w,
        's,
        (
            Entity,
            &'static mut ScrollPosition,
            &'static ComputedNode,
            &'static UiGlobalTransform,
            &'static Node,
        ),
        (Without<SettingsSliderFill>, Without<SettingsSliderThumb>),
    >,
    fills: Query<
        'w,
        's,
        (&'static SettingsSliderFill, &'static mut Node),
        Without<SettingsSliderThumb>,
    >,
    thumbs: Query<
        'w,
        's,
        (&'static SettingsSliderThumb, &'static mut Node),
        Without<SettingsSliderFill>,
    >,
}

pub(super) fn install(app: &mut App) {
    #[cfg(all(feature = "controller-qa", not(target_arch = "wasm32")))]
    qa::install(app);
    app.init_resource::<ControllerState>()
        .add_message::<ControllerAction>()
        .add_systems(
            Update,
            (
                navigate
                    .before(button_visuals)
                    .before(handle_actions)
                    .before(keyboard_input),
                sync_prompt_bar.after(navigate),
            ),
        );
}

fn focus_outline_color(elapsed_secs: f32) -> Color {
    let pulse = 0.5 + 0.5 * (elapsed_secs * 5.0).sin();
    Color::srgb(1.0, 0.78 + pulse * 0.16, 0.25 + pulse * 0.30)
}

fn trigger_pressed(pad: &Gamepad, button: GamepadButton) -> bool {
    pad.pressed(button) || pad.get(button).unwrap_or(0.0) > 0.5
}

fn navigate(
    mut commands: Commands,
    pads: Query<(Entity, &Gamepad, Option<&Name>)>,
    mut env: NavEnv,
    time: Res<Time>,
    state: Res<State<AppState>>,
    session: Res<Session>,
    mut nav: ResMut<ControllerState>,
    mut ui: Controls,
    mut actions: MessageWriter<ControllerAction>,
    mut prefs: ResMut<Preferences>,
    store: Res<SaveStore>,
) {
    nav.held_skip = false;
    // Remove only decorations owned by this module, never pointer styling.
    for entity in &ui.outlines {
        commands
            .entity(entity)
            .remove::<(Outline, ControllerOutline)>();
    }
    let Ok((window, mut cursor_options)) = env.windows.single_mut() else {
        return;
    };
    if !window.focused {
        nav.require_neutral = true;
        nav.active = false;
        nav.lt_pressed = false;
        nav.repeat = Repeat::default();
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        if let Some(cursor) = cursor_options.as_deref_mut()
            && !cursor.visible
        {
            cursor.visible = true;
        }
        return;
    }
    let cursor_pos = window.cursor_position();
    let pointer_moved = nav
        .cursor
        .zip(cursor_pos)
        .is_some_and(|(a, b)| a.distance_squared(b) > 4.0);
    nav.cursor = cursor_pos;
    let touched = env
        .touches
        .as_ref()
        .is_some_and(|t| t.any_just_pressed() || t.iter().next().is_some());
    if pointer_moved
        || touched
        || env.mouse.get_just_pressed().next().is_some()
        || env.keys.get_just_pressed().next().is_some()
    {
        nav.active = false;
        nav.focus = None;
    }
    // Only a real button edge takes ownership away from another pad. Stick
    // drift on a spare controller cannot steal an active navigation session.
    let selected = pads
        .iter()
        .filter(|(_, p, _)| p.get_just_pressed().next().is_some())
        .min_by_key(|(e, _, _)| e.to_bits())
        .map(|(e, _, _)| e)
        .or(nav.pad.filter(|id| pads.get(*id).is_ok()))
        .or_else(|| pads.iter().min_by_key(|(e, _, _)| e.to_bits()).map(|(e, _, _)| e));
    let had_active_pad = nav.pad.is_some();
    if selected != nav.pad {
        nav.pad = selected;
        nav.repeat = Repeat::default();
        nav.focus = None;
        nav.lt_pressed = false;
    }
    let Some((_, pad, pad_name)) = nav.pad.and_then(|e| pads.get(e).ok()) else {
        // Xbox XR-045 / XR-066: pause active gameplay when an actively used controller disconnects.
        if had_active_pad
            && nav.active
            && *state.get() == AppState::Playing
            && !session.paused
            && ui.roots.is_empty()
        {
            actions.write(ControllerAction(UiAction::Pause));
        }
        nav.active = false;
        nav.lt_pressed = false;
        nav.detected_family = None;
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        if let Some(cursor) = cursor_options.as_deref_mut()
            && !cursor.visible
        {
            cursor.visible = true;
        }
        return;
    };
    let detected = detect_family(pad.vendor_id(), pad_name.map(Name::as_str));
    nav.detected_family = Some(detected);
    let swapped = east_is_confirm(prefs.controller_confirm, detected);
    let (confirm_btn, cancel_btn) = if swapped {
        (GamepadButton::East, GamepadButton::South)
    } else {
        (GamepadButton::South, GamepadButton::East)
    };
    let lt_now = trigger_pressed(pad, GamepadButton::LeftTrigger2);
    let lt_edge = lt_now && !nav.lt_pressed;
    nav.lt_pressed = lt_now;

    let dpad = Vec2::new(
        i32::from(pad.pressed(GamepadButton::DPadRight)) as f32
            - i32::from(pad.pressed(GamepadButton::DPadLeft)) as f32,
        i32::from(pad.pressed(GamepadButton::DPadUp)) as f32
            - i32::from(pad.pressed(GamepadButton::DPadDown)) as f32,
    );
    let axis = if dpad.length_squared() > 0.1 {
        dpad
    } else {
        pad.left_stick()
    };
    let raw_direction = direction(axis);
    if nav.require_neutral {
        if pad.get_pressed().next().is_none()
            && !lt_now
            && !trigger_pressed(pad, GamepadButton::RightTrigger2)
            && raw_direction.is_none()
            && pad.right_stick().length() < 0.4
        {
            nav.require_neutral = false;
        }
        return;
    }
    let any_edge = pad.get_just_pressed().next().is_some() || lt_edge;
    // Reading must not require an unrelated A/D-pad press to enter controller
    // mode. Only the already selected pad's deliberate right-stick movement
    // over an overflowing viewport activates scrolling (spare pads cannot steal).
    let reading_motion = pad.right_stick().abs().max_element() > 0.3
        && ui.scrolls.iter().any(|(_, _, node, _, style)| {
            (style.overflow.x == OverflowAxis::Scroll && node.content_size().x > node.size().x)
                || (style.overflow.y == OverflowAxis::Scroll && node.content_size().y > node.size().y)
        });
    if any_edge
        || (raw_direction.is_some() && raw_direction != nav.repeat.direction)
        || reading_motion
    {
        nav.active = true;
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    if let Some(cursor) = cursor_options.as_deref_mut() {
        let want_visible = !nav.active;
        if cursor.visible != want_visible {
            cursor.visible = want_visible;
        }
    }
    let step = nav.repeat.tick(raw_direction, time.delta_secs());
    if !nav.active {
        return;
    }
    if !ui.blockers.is_empty() {
        return;
    }
    // Intro & Credits handle their own skip/exit/fast-forward directly in their plugins.
    if matches!(*state.get(), AppState::Intro | AppState::Credits) {
        nav.modal_kind = None;
        nav.has_shoulder_nav = false;
        return;
    }
    let top_modal = ui
        .roots
        .iter()
        .max_by_key(|(_, n, _, _)| n.stack_index());
    let modal = top_modal.map(|(e, _, _, _)| e);
    let modal_kind = top_modal.and_then(|(_, _, k, _)| k.copied());
    let shoulder_nav = top_modal.and_then(|(root, _, _, direct)| {
        direct.copied().or_else(|| {
            ui.shoulder_nodes
                .iter()
                .find_map(|(e, nav)| descendant(e, root, &ui.parents).then_some(*nav))
        })
    });
    nav.modal_kind = modal_kind;
    nav.has_shoulder_nav =
        shoulder_nav.is_some_and(|s| s.prev.is_some() || s.next.is_some());

    let dropdown = ui
        .dropdowns
        .iter()
        .filter(|(e, _)| modal.is_none_or(|m| descendant(*e, m, &ui.parents)))
        .max_by_key(|(_, n)| n.stack_index())
        .map(|(e, _)| e);
    let scope = dropdown.or(modal);
    if scope != nav.scope {
        nav.scope = scope;
        nav.focus = None;
    }
    let playing = *state.get() == AppState::Playing;
    let choices = playing && modal.is_none() && !session.choices.is_empty();
    let mut candidates: Vec<Candidate> = ui
        .nodes
        .iter()
        .filter_map(
            |(entity, node, transform, visible, disabled, action, gallery, tip, slider, clip)| {
                if disabled.is_some()
                    || visible.is_some_and(|v| !v.get())
                    || node.size().min_element() <= 0.0
                {
                    return None;
                }
                if scope.is_some_and(|root| !descendant(entity, root, &ui.parents)) {
                    return None;
                }
                let target = if let Some(slider) = slider {
                    Target::Slider(*slider)
                } else {
                    Target::Action(
                        action
                            .copied()
                            .or(gallery.map(|a| a.0))
                            .or(tip.map(|a| a.0))?,
                    )
                };
                if matches!(target, Target::Action(UiAction::Advance)) {
                    return None;
                }
                if choices && !matches!(target, Target::Action(UiAction::Choice(_))) {
                    return None;
                }
                Some(Candidate {
                    entity,
                    center: transform.translation,
                    half_size: node.size() * 0.5,
                    target,
                    order: node.stack_index(),
                    on_screen: clip.is_none_or(|clip| clip.clip.contains(transform.translation)),
                })
            },
        )
        .collect();
    candidates.sort_by(|a, b| {
        a.center
            .y
            .total_cmp(&b.center.y)
            .then(a.center.x.total_cmp(&b.center.x))
            .then(a.order.cmp(&b.order))
    });
    if nav.focus.is_some_and(|f| {
        !candidates
            .iter()
            .any(|c| c.entity == f && (c.on_screen || step.is_some()))
    }) {
        nav.focus = None;
    }
    let had_focus = nav.focus.is_some();
    if nav.focus.is_none() && (scope.is_some() || !playing || choices || step.is_some()) {
        // A confirmation opens on Cancel, not the destructive action.
        nav.focus = candidates
            .iter()
            .filter(|c| c.on_screen)
            .find(|c| matches!(c.target, Target::Action(UiAction::CancelConfirmation(_))))
            .or_else(|| {
                candidates
                    .iter()
                    .filter(|c| c.on_screen)
                    .find(|c| !matches!(c.target, Target::Action(UiAction::CloseModal)))
            })
            .or_else(|| candidates.iter().find(|c| c.on_screen))
            .map(|c| c.entity);
    }
    let back = pad.just_pressed(cancel_btn) || pad.just_pressed(GamepadButton::Start);
    if back {
        if let Some(root) = dropdown {
            commands.entity(root).despawn();
            nav.focus = None;
            return;
        }
        let cancel = candidates.iter().find_map(|c| match c.target {
            Target::Action(a @ UiAction::CancelConfirmation(_)) => Some(a),
            _ => None,
        });
        if let Some(action) = cancel {
            actions.write(ControllerAction(action));
        } else if modal_kind == Some(ControllerPromptKind::CgViewer) {
            actions.write(ControllerAction(UiAction::GalleryTab(GalleryMode::Cg)));
        } else if modal.is_some() {
            actions.write(ControllerAction(UiAction::CloseModal));
        } else if playing && pad.just_pressed(GamepadButton::Start) {
            actions.write(ControllerAction(UiAction::Pause));
        } else if playing && !choices {
            if !session.printer_visible {
                actions.write(ControllerAction(UiAction::ToggleDialogue));
            } else if nav.focus.take().is_none() {
                actions.write(ControllerAction(UiAction::ToggleDialogue));
            }
        }
        return;
    }
    if modal.is_some()
        && dropdown.is_none()
        && let Some(sn) = shoulder_nav
    {
        if pad.just_pressed(GamepadButton::LeftTrigger)
            && let Some(prev) = sn.prev
        {
            actions.write(ControllerAction(prev));
            return;
        }
        if pad.just_pressed(GamepadButton::RightTrigger)
            && let Some(next) = sn.next
        {
            actions.write(ControllerAction(next));
            return;
        }
    }
    if let Some(dir) = step.filter(|_| had_focus) {
        let slider = candidates
            .iter()
            .find(|c| Some(c.entity) == nav.focus)
            .and_then(|c| match c.target {
                Target::Slider(s) => Some(s),
                _ => None,
            });
        if let Some(slider) = slider.filter(|_| matches!(dir, Direction::Left | Direction::Right)) {
            let amount = if dir == Direction::Right { 0.05 } else { -0.05 };
            let value = (settings_slider_value(slider, &prefs) + amount).clamp(0.0, 1.0);
            if set_settings_slider_value(slider, &mut prefs, value) {
                store.save_preferences(&prefs);
                let value = settings_slider_value(slider, &prefs);
                for (binding, mut node) in &mut ui.fills {
                    if binding.0 == slider {
                        node.width = px(settings_slider_fill_width(value) * UNITY_UI_SCALE);
                    }
                }
                for (binding, mut node) in &mut ui.thumbs {
                    if binding.0 == slider {
                        node.left = px((-8.0 + value * 336.31) * UNITY_UI_SCALE);
                    }
                }
            }
        } else if let Some(next) = nav.focus.and_then(|f| choose_neighbor(&candidates, f, dir)) {
            nav.focus = Some(next);
        }
    }
    let focused = candidates.iter().find(|c| Some(c.entity) == nav.focus);
    // Reveal offscreen list items on navigation. Right stick scrolls the
    // topmost reading viewport (the detail pane in the two-column tips UI),
    // so reading long text does not require moving focus off the tips list.
    let scroll_axis = pad.right_stick();
    let scroll_target = ui
        .scrolls
        .iter()
        .filter(|(e, _, node, _, style)| {
            scope.is_none_or(|root| descendant(*e, root, &ui.parents))
                && ((style.overflow.x == OverflowAxis::Scroll
                    && node.content_size().x > node.size().x)
                    || (style.overflow.y == OverflowAxis::Scroll
                        && node.content_size().y > node.size().y))
        })
        .max_by_key(|(_, _, node, _, _)| node.stack_index())
        .map(|(e, _, _, _, _)| e);
    for (entity, mut scroll, node, transform, style) in &mut ui.scrolls {
        if scope.is_some_and(|root| !descendant(entity, root, &ui.parents)) {
            continue;
        }
        let scale = node.inverse_scale_factor();
        let mut max = (node.content_size() - node.size()).max(Vec2::ZERO) * scale;
        if style.overflow.x != OverflowAxis::Scroll {
            max.x = 0.0;
        }
        if style.overflow.y != OverflowAxis::Scroll {
            max.y = 0.0;
        }
        if let Some(focused) =
            focused.filter(|f| step.is_some() && descendant(f.entity, entity, &ui.parents))
        {
            let min = transform.translation - node.size() * 0.5;
            let edge = focused.center + focused.half_size;
            let start = focused.center - focused.half_size;
            if start.y < min.y {
                scroll.y += (start.y - min.y) * scale;
            } else if edge.y > min.y + node.size().y {
                scroll.y += (edge.y - min.y - node.size().y) * scale;
            }
            if start.x < min.x {
                scroll.x += (start.x - min.x) * scale;
            } else if edge.x > min.x + node.size().x {
                scroll.x += (edge.x - min.x - node.size().x) * scale;
            }
        }
        if Some(entity) == scroll_target {
            let dt = time.delta_secs().min(0.1);
            if scroll_axis.y.abs() > 0.3 {
                scroll.y -= scroll_axis.y * 650.0 * dt;
            }
            if scroll_axis.x.abs() > 0.3 {
                scroll.x += scroll_axis.x * 650.0 * dt;
            }
        }
        scroll.x = scroll.x.clamp(0.0, max.x);
        scroll.y = scroll.y.clamp(0.0, max.y);
    }
    if let Some(focused) = focused {
        commands.entity(focused.entity).insert((
            ControllerOutline,
            Outline {
                width: px(3.5),
                offset: px(2.5),
                color: focus_outline_color(time.elapsed_secs()),
            },
        ));
    }
    if pad.just_pressed(confirm_btn) {
        if playing && modal.is_none() && !choices && !session.printer_visible {
            actions.write(ControllerAction(UiAction::ToggleDialogue));
            return;
        }
        if let Some(focused) = focused {
            if let Target::Action(action) = focused.target {
                actions.write(ControllerAction(action));
            }
        } else if playing && modal.is_none() && !choices {
            actions.write(ControllerAction(UiAction::Advance));
        }
        return;
    }
    if playing && modal.is_none() && !session.paused && !choices {
        if !session.printer_visible {
            if pad.just_pressed(GamepadButton::West) {
                actions.write(ControllerAction(UiAction::ToggleDialogue));
            }
            return;
        }
        nav.held_skip = trigger_pressed(pad, GamepadButton::RightTrigger2);
        let shortcut = if pad.just_pressed(GamepadButton::West) {
            Some(UiAction::ToggleDialogue)
        } else if pad.just_pressed(GamepadButton::North) {
            Some(UiAction::Auto)
        } else if pad.just_pressed(GamepadButton::LeftTrigger) {
            Some(UiAction::Backlog)
        } else if pad.just_pressed(GamepadButton::RightTrigger) {
            Some(UiAction::QuickSave)
        } else if lt_edge {
            Some(UiAction::QuickLoadMenu)
        } else if pad.just_pressed(GamepadButton::Select) {
            Some(UiAction::OpenTips)
        } else {
            None
        };
        if let Some(action) = shortcut {
            actions.write(ControllerAction(action));
        }
    }
}

#[derive(Clone, Copy)]
struct PromptGlyphs {
    confirm: &'static str,
    cancel: &'static str,
    west: &'static str,
    north: &'static str,
    lb: &'static str,
    rb: &'static str,
    lt: &'static str,
    rt: &'static str,
    view: &'static str,
    start: &'static str,
    lb_rb: &'static str,
    accent: Color,
}

fn prompt_glyphs(family: ControllerFamily, east_confirm: bool) -> PromptGlyphs {
    match family {
        ControllerFamily::PlayStation => PromptGlyphs {
            confirm: if east_confirm { "O" } else { "X" },
            cancel: if east_confirm { "X" } else { "O" },
            west: "SQ",
            north: "TR",
            lb: "L1",
            rb: "R1",
            lt: "L2",
            rt: "R2",
            view: "PAD",
            start: "OPT",
            lb_rb: "L1/R1",
            accent: Color::srgb(0.45, 0.72, 1.0),
        },
        ControllerFamily::Nintendo => PromptGlyphs {
            confirm: if east_confirm { "A" } else { "B" },
            cancel: if east_confirm { "B" } else { "A" },
            west: "Y",
            north: "X",
            lb: "L",
            rb: "R",
            lt: "ZL",
            rt: "ZR",
            view: "-",
            start: "+",
            lb_rb: "L/R",
            accent: Color::srgb(0.95, 0.44, 0.40),
        },
        ControllerFamily::Xbox => PromptGlyphs {
            confirm: if east_confirm { "B" } else { "A" },
            cancel: if east_confirm { "A" } else { "B" },
            west: "X",
            north: "Y",
            lb: "LB",
            rb: "RB",
            lt: "LT",
            rt: "RT",
            view: "VIEW",
            start: "MENU",
            lb_rb: "LB/RB",
            accent: Color::srgb(0.48, 0.85, 0.48),
        },
    }
}

fn prompt_label(locale: Locale, key: &'static str) -> &'static str {
    match (locale, key) {
        (Locale::Chinese, "select") => "选择",
        (Locale::Chinese, "confirm") => "确认",
        (Locale::Chinese, "back") => "返回",
        (Locale::Chinese, "skip") => "跳过",
        (Locale::Chinese, "ff") => "加速",
        (Locale::Chinese, "next") => "继续",
        (Locale::Chinese, "hide") => "隐藏",
        (Locale::Chinese, "show") => "显示",
        (Locale::Chinese, "auto") => "自动",
        (Locale::Chinese, "log") => "履历",
        (Locale::Chinese, "qsave") => "快存",
        (Locale::Chinese, "qload") => "快读",
        (Locale::Chinese, "hold_skip") => "快进",
        (Locale::Chinese, "tips") => "词条",
        (Locale::Chinese, "menu") => "菜单",
        (Locale::Chinese, "page") => "翻页",
        (Locale::Chinese, "scroll") => "滚动",
        (Locale::TraditionalChinese, "select") => "選擇",
        (Locale::TraditionalChinese, "confirm") => "確認",
        (Locale::TraditionalChinese, "back") => "返回",
        (Locale::TraditionalChinese, "skip") => "略過",
        (Locale::TraditionalChinese, "ff") => "加速",
        (Locale::TraditionalChinese, "next") => "繼續",
        (Locale::TraditionalChinese, "hide") => "隱藏",
        (Locale::TraditionalChinese, "show") => "顯示",
        (Locale::TraditionalChinese, "auto") => "自動",
        (Locale::TraditionalChinese, "log") => "履歷",
        (Locale::TraditionalChinese, "qsave") => "快存",
        (Locale::TraditionalChinese, "qload") => "快讀",
        (Locale::TraditionalChinese, "hold_skip") => "快進",
        (Locale::TraditionalChinese, "tips") => "詞條",
        (Locale::TraditionalChinese, "menu") => "選單",
        (Locale::TraditionalChinese, "page") => "翻頁",
        (Locale::TraditionalChinese, "scroll") => "捲動",
        (Locale::Japanese, "select") => "選択",
        (Locale::Japanese, "confirm") => "決定",
        (Locale::Japanese, "back") => "戻る",
        (Locale::Japanese, "skip") => "スキップ",
        (Locale::Japanese, "ff") => "早送り",
        (Locale::Japanese, "next") => "次へ",
        (Locale::Japanese, "hide") => "非表示",
        (Locale::Japanese, "show") => "表示",
        (Locale::Japanese, "auto") => "オート",
        (Locale::Japanese, "log") => "履歴",
        (Locale::Japanese, "qsave") => "Qセーブ",
        (Locale::Japanese, "qload") => "Qロード",
        (Locale::Japanese, "hold_skip") => "スキップ",
        (Locale::Japanese, "tips") => "用語",
        (Locale::Japanese, "menu") => "メニュー",
        (Locale::Japanese, "page") => "切替",
        (Locale::Japanese, "scroll") => "スクロール",
        (Locale::Russian, "select") => "Выбор",
        (Locale::Russian, "confirm") => "ОК",
        (Locale::Russian, "back") => "Назад",
        (Locale::Russian, "skip") => "Пропуск",
        (Locale::Russian, "ff") => "Быстрее",
        (Locale::Russian, "next") => "Далее",
        (Locale::Russian, "hide") => "Скрыть",
        (Locale::Russian, "show") => "Показать",
        (Locale::Russian, "auto") => "Авто",
        (Locale::Russian, "log") => "Журнал",
        (Locale::Russian, "qsave") => "Б.сохр",
        (Locale::Russian, "qload") => "Б.загр",
        (Locale::Russian, "hold_skip") => "Пропуск",
        (Locale::Russian, "tips") => "Глосс.",
        (Locale::Russian, "menu") => "Меню",
        (Locale::Russian, "page") => "Стр.",
        (Locale::Russian, "scroll") => "Прокр.",
        (Locale::MongolianCyrillic, "select") => "Сонгох",
        (Locale::MongolianCyrillic, "confirm") => "Тийм",
        (Locale::MongolianCyrillic, "back") => "Буцах",
        (Locale::MongolianCyrillic, "skip") => "Алгасах",
        (Locale::MongolianCyrillic, "ff") => "Хурдан",
        (Locale::MongolianCyrillic, "next") => "Дараах",
        (Locale::MongolianCyrillic, "hide") => "Нуух",
        (Locale::MongolianCyrillic, "show") => "Харуулах",
        (Locale::MongolianCyrillic, "auto") => "Авто",
        (Locale::MongolianCyrillic, "log") => "Түүх",
        (Locale::MongolianCyrillic, "qsave") => "Х.хадг",
        (Locale::MongolianCyrillic, "qload") => "Х.ачаал",
        (Locale::MongolianCyrillic, "hold_skip") => "Алгасах",
        (Locale::MongolianCyrillic, "tips") => "Тайлбар",
        (Locale::MongolianCyrillic, "menu") => "Цэс",
        (Locale::MongolianCyrillic, "page") => "Хуудас",
        (Locale::MongolianCyrillic, "scroll") => "Гүйлгэх",
        // English and traditional Mongolian (horizontal compact badge strip without missing glyphs).
        (_, "select") => "Select",
        (_, "confirm") => "OK",
        (_, "back") => "Back",
        (_, "skip") => "Skip",
        (_, "ff") => "3x",
        (_, "next") => "Next",
        (_, "hide") => "Hide",
        (_, "show") => "Show",
        (_, "auto") => "Auto",
        (_, "log") => "Log",
        (_, "qsave") => "QSave",
        (_, "qload") => "QLoad",
        (_, "hold_skip") => "Skip",
        (_, "tips") => "Tips",
        (_, "menu") => "Menu",
        (_, "page") => "Page",
        (_, "scroll") => "Scroll",
        _ => key,
    }
}

fn prompt_items(sig: PromptSignature) -> Vec<(&'static str, &'static str)> {
    let g = prompt_glyphs(sig.family, sig.east_confirm);
    let mut items = Vec::new();
    match sig.state {
        AppState::Intro => {
            items.push((g.confirm, "skip"));
            items.push((g.start, "skip"));
        }
        AppState::Credits => {
            items.push((g.cancel, "back"));
            items.push((g.rt, "ff"));
        }
        AppState::Title if sig.modal_kind.is_none() => {
            items.push(("D-Pad", "select"));
            items.push((g.confirm, "confirm"));
        }
        AppState::Playing if sig.modal_kind.is_none() && sig.choices_open => {
            items.push(("D-Pad", "select"));
            items.push((g.confirm, "confirm"));
            items.push((g.start, "menu"));
        }
        AppState::Playing if sig.modal_kind.is_none() && !sig.printer_visible => {
            items.push((g.confirm, "show"));
            items.push((g.cancel, "show"));
        }
        AppState::Playing if sig.modal_kind.is_none() => {
            items.push((g.confirm, "next"));
            items.push((g.west, "hide"));
            items.push((g.north, "auto"));
            items.push((g.lb, "log"));
            items.push((g.rb, "qsave"));
            items.push((g.lt, "qload"));
            items.push((g.rt, "hold_skip"));
            items.push((g.view, "tips"));
            items.push((g.start, "menu"));
        }
        _ => {
            items.push((g.confirm, "confirm"));
            items.push((g.cancel, "back"));
            if sig.has_shoulder_nav {
                items.push((g.lb_rb, "page"));
            }
            if matches!(
                sig.modal_kind,
                Some(
                    ControllerPromptKind::Tips
                        | ControllerPromptKind::Backlog
                        | ControllerPromptKind::Gallery
                )
            ) {
                items.push(("RS", "scroll"));
            }
        }
    }
    items
}

fn prompt_font_path(locale: Locale) -> &'static str {
    if locale == Locale::Mongolian {
        ui_font(Locale::English)
    } else {
        ui_font(locale)
    }
}

fn sync_prompt_bar(
    mut commands: Commands,
    assets: Option<Res<AssetServer>>,
    state: Res<State<AppState>>,
    session: Res<Session>,
    prefs: Res<Preferences>,
    mut nav: ResMut<ControllerState>,
    blockers: Query<Entity, Or<(With<LoadingRoot>, With<SceneTransitionRoot>)>>,
    existing: Query<Entity, With<ControllerPromptBar>>,
) {
    let visible = nav.active
        && prefs.controller_prompts_enabled
        && blockers.is_empty()
        && nav.detected_family.is_some();
    if !visible {
        if nav.prompt_signature.take().is_some() {
            for entity in &existing {
                commands.entity(entity).despawn();
            }
        }
        return;
    }
    let Some(assets) = assets else {
        return;
    };
    let detected = nav.detected_family.unwrap_or(ControllerFamily::Xbox);
    let sig = PromptSignature {
        state: *state.get(),
        modal_kind: nav.modal_kind,
        family: effective_glyph_family(prefs.controller_glyphs, detected),
        east_confirm: east_is_confirm(prefs.controller_confirm, detected),
        locale: session.locale,
        choices_open: !session.choices.is_empty(),
        printer_visible: session.printer_visible,
        has_shoulder_nav: nav.has_shoulder_nav,
    };
    if nav.prompt_signature == Some(sig) && !existing.is_empty() {
        return;
    }
    nav.prompt_signature = Some(sig);
    for entity in &existing {
        commands.entity(entity).despawn();
    }
    let glyphs = prompt_glyphs(sig.family, sig.east_confirm);
    let badge_font = assets.load(ui_font(Locale::English));
    let label_font = assets.load(prompt_font_path(sig.locale));
    let items = prompt_items(sig);

    commands
        .spawn((
            ControllerPromptBar,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                bottom: px(8),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            GlobalZIndex(200),
            Pickable::IGNORE,
        ))
        .with_children(|wrap| {
            wrap.spawn((
                Node {
                    padding: UiRect::axes(px(14), px(5)),
                    column_gap: px(12),
                    row_gap: px(4),
                    flex_wrap: FlexWrap::Wrap,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(12)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.07, 0.08, 0.11, 0.84)),
                BorderColor::all(Color::srgba(1.0, 0.86, 0.52, 0.45)),
                Pickable::IGNORE,
            ))
            .with_children(|bar| {
                for (cap, label_key) in items {
                    bar.spawn((
                        Node {
                            column_gap: px(5),
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|entry| {
                        entry
                            .spawn((
                                Node {
                                    padding: UiRect::axes(px(6), px(1)),
                                    border: UiRect::all(px(1)),
                                    border_radius: BorderRadius::all(px(5)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.16, 0.18, 0.24, 0.96)),
                                BorderColor::all(glyphs.accent),
                                Pickable::IGNORE,
                            ))
                            .with_child((
                                Text::new(cap),
                                TextFont {
                                    font: badge_font.clone(),
                                    font_size: 12.0,
                                    ..default()
                                },
                                TextColor(Color::srgb(0.98, 0.96, 0.90)),
                                Pickable::IGNORE,
                            ));
                        entry.spawn((
                            Text::new(prompt_label(sig.locale, label_key)),
                            TextFont {
                                font: label_font.clone(),
                                font_size: 13.0,
                                ..default()
                            },
                            TextColor(Color::srgb(0.92, 0.90, 0.85)),
                            Pickable::IGNORE,
                        ));
                    });
                }
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    fn world(playing: bool) -> (World, Entity) {
        let mut w = World::new();
        w.init_resource::<ControllerState>();
        w.init_resource::<Messages<ControllerAction>>();
        w.init_resource::<ButtonInput<MouseButton>>();
        w.init_resource::<ButtonInput<KeyCode>>();
        w.insert_resource(Time::<()>::default());
        w.insert_resource(State::new(if playing {
            AppState::Playing
        } else {
            AppState::Title
        }));
        w.init_resource::<Session>();
        w.insert_resource(Preferences {
            sound_default_version: crate::save::CURRENT_SOUND_DEFAULT_VERSION,
            locale_default_version: CURRENT_LOCALE_DEFAULT_VERSION,
            ..default()
        });
        // Navigation tests must never touch the player's preferences/saves.
        let root = std::env::temp_dir().join(format!(
            "mn_adv-controller-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        w.insert_resource(SaveStore { root: Some(root) });
        w.spawn((
            Window {
                focused: true,
                ..default()
            },
            PrimaryWindow,
        ));
        let pad = w.spawn(Gamepad::default()).id();
        (w, pad)
    }
    fn button(w: &mut World, action: UiAction, x: f32, y: f32, order: u32) -> Entity {
        w.spawn((
            Button,
            action,
            ComputedNode {
                size: Vec2::new(80., 40.),
                stack_index: order,
                ..default()
            },
            UiGlobalTransform::from_xy(x, y),
            InheritedVisibility::VISIBLE,
        ))
        .id()
    }
    fn press(w: &mut World, pad: Entity, key: GamepadButton) -> Vec<UiAction> {
        {
            let mut p = w.get_mut::<Gamepad>(pad).unwrap();
            p.digital_mut().reset_all();
            p.digital_mut().press(key);
        }
        w.run_system_once(navigate).unwrap();
        w.resource_mut::<Messages<ControllerAction>>()
            .drain()
            .map(|m| m.0)
            .collect()
    }
    fn modal(w: &mut World, order: u32) -> Entity {
        w.spawn((
            ModalRoot,
            ComputedNode {
                stack_index: order,
                size: Vec2::splat(500.),
                ..default()
            },
        ))
        .id()
    }
    #[test]
    fn ecs_confirm_is_single_action_and_skips_disabled_and_hidden() {
        let (mut w, pad) = world(false);
        let disabled = button(&mut w, UiAction::Continue, 0., 0., 1);
        w.entity_mut(disabled).insert(DisabledButton);
        let hidden = button(&mut w, UiAction::Exit, 0., 20., 2);
        w.entity_mut(hidden).insert(InheritedVisibility::HIDDEN);
        let selected = button(&mut w, UiAction::NewGame, 0., 80., 3);
        let actions = press(&mut w, pad, GamepadButton::South);
        assert!(matches!(actions.as_slice(), [UiAction::NewGame]));
        assert_eq!(w.resource::<ControllerState>().focus, Some(selected));
        w.get_mut::<Gamepad>(pad).unwrap().digital_mut().clear();
        w.run_system_once(navigate).unwrap();
        assert_eq!(w.resource::<Messages<ControllerAction>>().len(), 0);
    }
    #[test]
    fn ecs_top_modal_owns_input_and_confirmation_defaults_to_cancel() {
        let (mut w, pad) = world(false);
        button(&mut w, UiAction::NewGame, 0., 0., 1);
        let behind = modal(&mut w, 10);
        let b = button(&mut w, UiAction::Load(1), 0., 1., 11);
        w.entity_mut(b).insert(ChildOf(behind));
        let top = modal(&mut w, 30);
        let yes = button(
            &mut w,
            UiAction::Confirm(ConfirmationAction::ToTitle),
            0.,
            10.,
            31,
        );
        let no = button(
            &mut w,
            UiAction::CancelConfirmation(ConfirmationReturn::Gameplay),
            100.,
            10.,
            32,
        );
        w.entity_mut(yes).insert(ChildOf(top));
        w.entity_mut(no).insert(ChildOf(top));
        assert!(matches!(
            press(&mut w, pad, GamepadButton::South).as_slice(),
            [UiAction::CancelConfirmation(_)]
        ));
        assert_eq!(w.resource::<ControllerState>().focus, Some(no));
        assert!(matches!(
            press(&mut w, pad, GamepadButton::East).as_slice(),
            [UiAction::CancelConfirmation(_)]
        ));
    }
    #[test]
    fn ecs_choices_never_activate_toolbar_or_advance() {
        let (mut w, pad) = world(true);
        w.resource_mut::<Session>()
            .choices
            .push(crate::model::ChoiceState {
                text: "choice".into(),
                target: "label".into(),
                source_line: None,
            });
        button(&mut w, UiAction::Advance, 0., 0., 1);
        button(&mut w, UiAction::QuickSave, 0., 10., 2);
        button(&mut w, UiAction::Choice(0), 100., 30., 3);
        assert!(matches!(
            press(&mut w, pad, GamepadButton::South).as_slice(),
            [UiAction::Choice(0)]
        ));
        assert!(press(&mut w, pad, GamepadButton::East).is_empty());
    }
    #[test]
    fn ecs_disconnect_clears_held_skip_and_focus_decoration() {
        let (mut w, pad) = world(true);
        press(&mut w, pad, GamepadButton::RightTrigger2);
        assert!(w.resource::<ControllerState>().held_skip);
        w.despawn(pad);
        w.run_system_once(navigate).unwrap();
        assert!(!w.resource::<ControllerState>().held_skip);
        assert!(!w.resource::<ControllerState>().active);
    }
    #[test]
    fn ecs_disconnect_during_gameplay_requests_pause() {
        let (mut w, pad) = world(true);
        press(&mut w, pad, GamepadButton::South);
        assert!(w.resource::<ControllerState>().active);
        w.despawn(pad);
        w.run_system_once(navigate).unwrap();
        let emitted: Vec<_> = w
            .resource_mut::<Messages<ControllerAction>>()
            .drain()
            .map(|m| m.0)
            .collect();
        assert!(matches!(emitted.as_slice(), [UiAction::Pause]));

        let (mut title_w, title_pad) = world(false);
        press(&mut title_w, title_pad, GamepadButton::South);
        title_w.despawn(title_pad);
        title_w.run_system_once(navigate).unwrap();
        assert!(title_w.resource_mut::<Messages<ControllerAction>>().drain().next().is_none());
    }
    #[test]
    fn ecs_background_window_requires_neutral_before_reactivation() {
        let (mut w, pad) = world(true);
        let win = w
            .query_filtered::<Entity, With<PrimaryWindow>>()
            .single(&w)
            .unwrap();
        w.get_mut::<Window>(win).unwrap().focused = false;
        assert!(press(&mut w, pad, GamepadButton::South).is_empty());
        w.get_mut::<Window>(win).unwrap().focused = true;
        assert!(press(&mut w, pad, GamepadButton::South).is_empty());
        w.get_mut::<Gamepad>(pad).unwrap().digital_mut().reset_all();
        w.run_system_once(navigate).unwrap();
        assert!(matches!(
            press(&mut w, pad, GamepadButton::South).as_slice(),
            [UiAction::Advance]
        ));
    }
    #[test]
    fn ecs_dropdown_back_keeps_settings_modal() {
        let (mut w, pad) = world(false);
        let root = modal(&mut w, 20);
        let dropdown = w
            .spawn((
                SettingsDropdownRoot(SettingsDropdown::Locale),
                ChildOf(root),
                ComputedNode {
                    stack_index: 21,
                    ..default()
                },
            ))
            .id();
        assert!(press(&mut w, pad, GamepadButton::East).is_empty());
        assert!(w.get_entity(root).is_ok());
        assert!(w.get_entity(dropdown).is_err());
    }
    #[test]
    fn ecs_slider_adjustment_updates_fill_and_is_persisted_in_isolated_store() {
        let (mut w, pad) = world(false);
        let root = modal(&mut w, 20);
        let slider = w
            .spawn((
                Button,
                SettingsSlider::MasterVolume,
                ChildOf(root),
                ComputedNode {
                    size: Vec2::new(200., 30.),
                    stack_index: 21,
                    ..default()
                },
                UiGlobalTransform::default(),
                InheritedVisibility::VISIBLE,
            ))
            .id();
        press(&mut w, pad, GamepadButton::South);
        assert_eq!(w.resource::<ControllerState>().focus, Some(slider));
        w.resource_mut::<Preferences>().master_volume = 0.5;
        press(&mut w, pad, GamepadButton::DPadRight);
        assert!((w.resource::<Preferences>().master_volume - 0.55).abs() < 0.001);
        assert!((w.resource::<SaveStore>().load_preferences().master_volume - 0.55).abs() < 0.001);
    }
    #[test]
    fn ecs_navigation_scrolls_offscreen_item_into_view() {
        let (mut w, pad) = world(false);
        let root = modal(&mut w, 20);
        let viewport = w
            .spawn((
                ChildOf(root),
                ScrollPosition::default(),
                Node {
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                ComputedNode {
                    size: Vec2::new(200., 100.),
                    content_size: Vec2::new(200., 500.),
                    inverse_scale_factor: 1.,
                    stack_index: 21,
                    ..default()
                },
                UiGlobalTransform::from_xy(100., 50.),
            ))
            .id();
        let a = button(&mut w, UiAction::ViewCg(0), 100., 30., 22);
        w.entity_mut(a).insert(ChildOf(viewport));
        let b = button(&mut w, UiAction::ViewCg(1), 100., 200., 23);
        w.entity_mut(b).insert(ChildOf(viewport));
        press(&mut w, pad, GamepadButton::South);
        press(&mut w, pad, GamepadButton::DPadDown);
        assert_eq!(w.resource::<ControllerState>().focus, Some(b));
        assert_eq!(w.get::<ScrollPosition>(viewport).unwrap().y, 120.);
    }
    #[test]
    fn deadzone_and_dominant_axis() {
        assert_eq!(direction(Vec2::new(0.1, -0.3)), None);
        assert_eq!(direction(Vec2::new(0.8, 0.6)), Some(Direction::Right));
        assert_eq!(direction(Vec2::new(0.2, 0.8)), Some(Direction::Up));
        assert_eq!(direction(Vec2::new(f32::NAN, 1.0)), None);
    }
    #[test]
    fn repeat_waits_and_changes_direction_immediately() {
        let mut r = Repeat::default();
        assert_eq!(r.tick(Some(Direction::Down), 0.01), Some(Direction::Down));
        for _ in 0..3 {
            assert_eq!(r.tick(Some(Direction::Down), 0.1), None);
        }
        assert_eq!(r.tick(Some(Direction::Down), 0.1), Some(Direction::Down));
        assert_eq!(r.tick(Some(Direction::Up), 0.01), Some(Direction::Up));
        assert_eq!(r.tick(None, 0.1), None);
        assert_eq!(r.tick(Some(Direction::Up), 0.01), Some(Direction::Up));
    }
    fn target(id: u32, x: f32, y: f32) -> Candidate {
        Candidate {
            entity: Entity::from_bits(id as u64),
            center: Vec2::new(x, y),
            half_size: Vec2::splat(10.0),
            target: Target::Action(UiAction::NewGame),
            order: id,
            on_screen: true,
        }
    }
    #[test]
    fn spatial_navigation_stays_in_grid_lane() {
        let items = [
            target(1, 0., 0.),
            target(2, 200., 0.),
            target(3, 0., 100.),
            target(4, 200., 100.),
            target(5, 30., 40.),
        ];
        assert_eq!(
            choose_neighbor(&items, items[0].entity, Direction::Right),
            Some(items[1].entity)
        );
        assert_eq!(
            choose_neighbor(&items, items[0].entity, Direction::Down),
            Some(items[2].entity)
        );
        assert_eq!(
            choose_neighbor(&items, items[0].entity, Direction::Up),
            None
        );
    }
    #[test]
    fn vertical_mongolian_cards_navigate_left_to_right() {
        let items = [target(1, 0., 0.), target(2, 120., 0.), target(3, 240., 0.)];
        assert_eq!(
            choose_neighbor(&items, items[1].entity, Direction::Left),
            Some(items[0].entity)
        );
        assert_eq!(
            choose_neighbor(&items, items[1].entity, Direction::Right),
            Some(items[2].entity)
        );
    }

    #[test]
    fn settings_tab_down_reaches_offset_field_before_footer() {
        let mut tab = target(1, 678.5, 248.);
        tab.half_size = Vec2::new(139.5, 48.);
        let mut field = target(2, 1094., 374.);
        field.half_size = Vec2::new(252., 38.);
        let mut close = target(3, 960.5, 824.);
        close.half_size = Vec2::new(139.5, 48.);
        assert_eq!(
            choose_neighbor(&[tab, field, close], tab.entity, Direction::Down),
            Some(field.entity)
        );
    }

    #[test]
    fn ecs_modal_never_confirms_a_clipped_offscreen_history_entry() {
        let (mut w, pad) = world(false);
        let root = modal(&mut w, 20);
        let history = button(&mut w, UiAction::RollbackToHistory(1), 100., -300., 21);
        w.entity_mut(history).insert((
            ChildOf(root),
            CalculatedClip {
                clip: Rect::new(0., 0., 200., 400.),
            },
        ));
        let close = button(&mut w, UiAction::CloseModal, 100., 350., 22);
        w.entity_mut(close).insert(ChildOf(root));
        assert!(matches!(
            press(&mut w, pad, GamepadButton::South).as_slice(),
            [UiAction::CloseModal]
        ));
    }

    #[test]
    fn ecs_right_stick_scrolls_viewport_not_topmost_leaf() {
        let (mut w, pad) = world(false);
        let root = modal(&mut w, 20);
        let viewport = w
            .spawn((
                ChildOf(root),
                Node {
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                ComputedNode {
                    size: Vec2::new(200., 100.),
                    content_size: Vec2::new(200., 500.),
                    inverse_scale_factor: 1.,
                    stack_index: 21,
                    ..default()
                },
                UiGlobalTransform::default(),
            ))
            .id();
        let leaf = button(&mut w, UiAction::ViewTip(0, 0), 100., 30., 22);
        w.entity_mut(leaf).insert(ChildOf(viewport));
        w.get_mut::<Gamepad>(pad)
            .unwrap()
            .analog_mut()
            .set(GamepadAxis::RightStickY, -1.);
        w.resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(16));
        w.run_system_once(navigate).unwrap();
        assert!(w.get::<ScrollPosition>(viewport).unwrap().y > 0.);
        assert_eq!(w.get::<ScrollPosition>(leaf).unwrap().y, 0.);
    }
    #[test]
    fn ecs_right_stick_drift_does_not_activate_reading() {
        let (mut w, pad) = world(false);
        let root = modal(&mut w, 20);
        let viewport = w
            .spawn((
                ChildOf(root),
                Node {
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                ComputedNode {
                    size: Vec2::new(200., 100.),
                    content_size: Vec2::new(200., 500.),
                    inverse_scale_factor: 1.,
                    stack_index: 21,
                    ..default()
                },
                UiGlobalTransform::default(),
            ))
            .id();
        w.get_mut::<Gamepad>(pad)
            .unwrap()
            .analog_mut()
            .set(GamepadAxis::RightStickY, -0.2);
        w.resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(16));
        w.run_system_once(navigate).unwrap();
        assert!(!w.resource::<ControllerState>().active);
        assert_eq!(w.get::<ScrollPosition>(viewport).unwrap().y, 0.);
    }

    #[test]
    fn family_detection_and_confirm_swap_rules() {
        assert_eq!(
            detect_family(Some(0x054C), None),
            ControllerFamily::PlayStation
        );
        assert_eq!(
            detect_family(None, Some("DualSense Wireless Controller")),
            ControllerFamily::PlayStation
        );
        assert_eq!(detect_family(Some(0x057E), None), ControllerFamily::Nintendo);
        assert_eq!(
            detect_family(None, Some("Pro Controller")),
            ControllerFamily::Nintendo
        );
        assert_eq!(
            detect_family(Some(0x28DE), Some("Steam Deck XInput 0")),
            ControllerFamily::Xbox
        );
        assert!(east_is_confirm(
            ControllerConfirmMode::Auto,
            ControllerFamily::Nintendo
        ));
        assert!(!east_is_confirm(
            ControllerConfirmMode::Auto,
            ControllerFamily::Xbox
        ));
        assert!(east_is_confirm(
            ControllerConfirmMode::Swapped,
            ControllerFamily::Xbox
        ));
        assert!(!east_is_confirm(
            ControllerConfirmMode::Standard,
            ControllerFamily::Nintendo
        ));
    }

    #[test]
    fn ecs_switch_auto_swap_and_gameplay_lt_select_shortcuts() {
        let (mut w, pad) = world(true);
        w.entity_mut(pad).insert(Name::new("Switch Pro Controller"));
        // East confirms/advances on Nintendo auto layout.
        assert!(matches!(
            press(&mut w, pad, GamepadButton::East).as_slice(),
            [UiAction::Advance]
        ));
        // South cancels/hides dialogue on Nintendo auto layout.
        assert!(matches!(
            press(&mut w, pad, GamepadButton::South).as_slice(),
            [UiAction::ToggleDialogue]
        ));
        // LT opens QuickLoadMenu, Select opens Tips.
        assert!(matches!(
            press(&mut w, pad, GamepadButton::LeftTrigger2).as_slice(),
            [UiAction::QuickLoadMenu]
        ));
        assert!(matches!(
            press(&mut w, pad, GamepadButton::Select).as_slice(),
            [UiAction::OpenTips]
        ));
        // Analog LT crossing 0.5 also triggers QuickLoadMenu once.
        {
            let mut p = w.get_mut::<Gamepad>(pad).unwrap();
            p.digital_mut().reset_all();
            p.analog_mut().set(GamepadButton::LeftTrigger2, 0.0);
        }
        w.run_system_once(navigate).unwrap();
        w.get_mut::<Gamepad>(pad)
            .unwrap()
            .analog_mut()
            .set(GamepadButton::LeftTrigger2, 0.8);
        w.run_system_once(navigate).unwrap();
        let emitted: Vec<_> = w
            .resource_mut::<Messages<ControllerAction>>()
            .drain()
            .map(|m| m.0)
            .collect();
        assert!(matches!(emitted.as_slice(), [UiAction::QuickLoadMenu]));
    }

    #[test]
    fn ecs_shoulder_nav_cg_viewer_back_hidden_ui_and_touch_reset() {
        let (mut w, pad) = world(false);
        let root = modal(&mut w, 20);
        w.entity_mut(root).insert((
            ControllerPromptKind::SaveLoad,
            ControllerShoulderNav {
                prev: Some(UiAction::SaveLoadPage(SaveLoadMode::Load, 0)),
                next: Some(UiAction::SaveLoadPage(SaveLoadMode::Load, 2)),
            },
        ));
        assert!(matches!(
            press(&mut w, pad, GamepadButton::RightTrigger).as_slice(),
            [UiAction::SaveLoadPage(SaveLoadMode::Load, 2)]
        ));
        assert!(matches!(
            press(&mut w, pad, GamepadButton::LeftTrigger).as_slice(),
            [UiAction::SaveLoadPage(SaveLoadMode::Load, 0)]
        ));

        // CgViewer cancel returns to CG gallery, not closing modal directly.
        w.entity_mut(root).insert(ControllerPromptKind::CgViewer);
        assert!(matches!(
            press(&mut w, pad, GamepadButton::East).as_slice(),
            [UiAction::GalleryTab(GalleryMode::Cg)]
        ));

        // Touch clears controller mode.
        w.insert_resource(Touches::default());
        w.init_resource::<Messages<bevy::input::touch::TouchInput>>();
        let win = w
            .query_filtered::<Entity, With<PrimaryWindow>>()
            .single(&w)
            .unwrap();
        w.resource_mut::<Messages<bevy::input::touch::TouchInput>>().write(
            bevy::input::touch::TouchInput {
                phase: bevy::input::touch::TouchPhase::Started,
                position: Vec2::new(100., 100.),
                window: win,
                force: None,
                id: 1,
            },
        );
        w.run_system_once(bevy::input::touch::touch_screen_input_system)
            .unwrap();
        assert!(w.resource::<ControllerState>().active);
        w.get_mut::<Gamepad>(pad).unwrap().digital_mut().clear();
        w.run_system_once(navigate).unwrap();
        assert!(
            !w.resource::<ControllerState>().active,
            "touch must deactivate controller mode"
        );
        w.resource_mut::<Touches>().reset_all();
        // Verify hidden dialogue restores on confirm/cancel/west in Playing.
        w.despawn(root);
        w.insert_resource(State::new(AppState::Playing));
        w.resource_mut::<Session>().printer_visible = false;
        assert!(matches!(
            press(&mut w, pad, GamepadButton::South).as_slice(),
            [UiAction::ToggleDialogue]
        ));
        assert!(matches!(
            press(&mut w, pad, GamepadButton::West).as_slice(),
            [UiAction::ToggleDialogue]
        ));
    }

    #[test]
    fn prompt_items_match_context_and_family_glyphs() {
        let sig = PromptSignature {
            state: AppState::Playing,
            modal_kind: None,
            family: ControllerFamily::PlayStation,
            east_confirm: false,
            locale: Locale::Japanese,
            choices_open: false,
            printer_visible: true,
            has_shoulder_nav: false,
        };
        let items = prompt_items(sig);
        assert!(items.iter().any(|(cap, k)| *cap == "X" && *k == "next"));
        assert!(items.iter().any(|(cap, k)| *cap == "L1" && *k == "log"));
        assert!(items.iter().any(|(cap, k)| *cap == "L2" && *k == "qload"));
        assert!(items.iter().any(|(cap, k)| *cap == "PAD" && *k == "tips"));
        for locale in [
            Locale::Chinese,
            Locale::TraditionalChinese,
            Locale::Japanese,
            Locale::English,
            Locale::Russian,
            Locale::MongolianCyrillic,
            Locale::Mongolian,
        ] {
            for (_, key) in &items {
                assert!(!prompt_label(locale, key).is_empty());
            }
        }
    }
}
