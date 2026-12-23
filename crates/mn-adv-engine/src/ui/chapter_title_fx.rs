//! Unified ink-bloom & vertical brush-stroke motion for Ep1 Chapter Title CGs.
use super::*;

#[derive(Resource, Default)]
pub(super) struct ChapterTitleFxClock {
    pub(super) age: f32,
    pub(super) reduced: bool,
}

pub(super) fn reset(clock: &mut ChapterTitleFxClock) {
    clock.age = 0.0;
    clock.reduced = reduced_motion();
}

pub(super) fn reduced_motion() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.document_element())
            .and_then(|e| e.get_attribute("data-reduced-motion"))
            .as_deref()
            == Some("true")
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

#[derive(Component)]
pub(super) struct ChapterTitleInkCloud {
    pub(super) center_x: f32,
    pub(super) center_y: f32,
    pub(super) base_width: f32,
    pub(super) base_height: f32,
}

#[derive(Component)]
pub(super) struct ChapterTitleBrushReveal {
    pub(super) base_top: f32,
    pub(super) base_color: Color,
    pub(super) source_alpha: Vec<u8>,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) last_frame: i32,
    pub(super) finished: bool,
}

#[derive(Component)]
pub(super) struct ChapterTitleSideReveal {
    pub(super) base_left: f32,
    pub(super) base_top: f32,
    pub(super) shift_x: f32,
    pub(super) shift_y: f32,
    pub(super) delay: f32,
    pub(super) duration: f32,
    pub(super) base_color: Color,
}

#[derive(Component)]
pub(super) struct ChapterTitleDividerReveal {
    pub(super) full_width: f32,
    pub(super) delay: f32,
    pub(super) duration: f32,
    pub(super) base_color: Color,
}

#[derive(Component)]
pub(super) struct ChapterTitleMote {
    pub(super) index: usize,
    pub(super) diameter: f32,
    pub(super) opacity: f32,
}

pub(super) const CHAPTER_TITLE_MOTE_COUNT: usize = 18;

fn smoothstep(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    v * v * (3.0 - 2.0 * v)
}

fn ease_out_cubic(v: f32) -> f32 {
    let inv = 1.0 - v.clamp(0.0, 1.0);
    1.0 - inv * inv * inv
}

/// Returns `(scale, alpha)` for the wet sumi ink-wash cloud bloom & gentle breathing.
pub(super) fn ink_bloom_state(age: f32, reduced: bool) -> (f32, f32) {
    if reduced {
        return (1.0, 1.0);
    }
    let bloom = ease_out_cubic((age / 1.75).clamp(0.0, 1.0));
    let breath_mix = smoothstep((age - 1.75) / 1.0);
    let breath = (age * std::f32::consts::TAU / 9.0).sin() * 0.007 * breath_mix;
    let scale = 0.85 + 0.15 * bloom + breath;
    let alpha = smoothstep(age / 1.45);
    (scale, alpha)
}

/// Top-to-bottom feathered brush-stroke opacity along normalized vertical coordinate `y_norm` (`0..=1`).
pub(super) fn brush_reveal_alpha(age: f32, y_norm: f32, reduced: bool) -> f32 {
    if reduced || age >= 2.55 {
        return 1.0;
    }
    if age <= 0.55 {
        return 0.0;
    }
    let progress = ease_out_cubic((age - 0.55) / 1.90);
    let front = progress * 1.18 - 0.09;
    smoothstep((front - y_norm) / 0.18)
}

/// Subtle upward brush settle (`-7 px -> 0 px`) while strokes descend.
pub(super) fn brush_settle_offset_y(age: f32, reduced: bool) -> f32 {
    if reduced {
        return 0.0;
    }
    let progress = ease_out_cubic(((age - 0.55) / 1.90).clamp(0.0, 1.0));
    -7.0 * (1.0 - progress)
}

/// Returns `(position_ease, alpha)` for staggered left-side title/divider entrances.
pub(super) fn left_element_state(age: f32, delay: f32, duration: f32, reduced: bool) -> (f32, f32) {
    if reduced {
        return (1.0, 1.0);
    }
    let u = ((age - delay) / duration.max(0.01)).clamp(0.0, 1.0);
    (ease_out_cubic(u), smoothstep(u))
}

/// Ambient floating sumi ink speck position `(x, y)` and alpha on the 1280x720 stage.
pub(super) fn mote_state(index: usize, age: f32, reduced: bool) -> (f32, f32, f32) {
    if reduced {
        return (0.0, 0.0, 0.0);
    }
    let period = 11.5 + (index % 6) as f32 * 1.2;
    let phase = (age / period + index as f32 * 0.173).fract();
    let base_x = 455.0 + ((index * 97 + 31) % 420) as f32;
    let sway = ((phase + index as f32 * 0.11) * std::f32::consts::TAU).sin() * 9.0;
    let x = base_x + sway;
    let y = 475.0 - phase * 440.0;
    let peak = 0.10 + (index % 5) as f32 * 0.035;
    let envelope = smoothstep(phase / 0.18) * smoothstep((1.0 - phase) / 0.22);
    let intro = smoothstep((age - 0.45) / 1.40);
    (x, y, peak * envelope * intro)
}

pub(super) fn spawn_motes(stage: &mut ChildSpawnerCommands) {
    for index in 0..CHAPTER_TITLE_MOTE_COUNT {
        let size = 1.6 + (index % 4) as f32 * 0.55;
        for (diameter, opacity) in [(size * 2.4, 0.28), (size, 1.0)] {
            stage.spawn((
                ChapterTitleMote {
                    index,
                    diameter,
                    opacity,
                },
                BackgroundColor(Color::NONE),
                Node {
                    position_type: PositionType::Absolute,
                    width: px(diameter),
                    height: px(diameter),
                    border_radius: BorderRadius::all(percent(50)),
                    ..default()
                },
                Pickable::IGNORE,
            ));
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn animate_chapter_title(
    time: Res<Time>,
    rendered: Res<Rendered>,
    mut clock: ResMut<ChapterTitleFxClock>,
    mut images: ResMut<Assets<Image>>,
    mut ink_clouds: Query<
        (&ChapterTitleInkCloud, &mut Node, &mut ImageNode),
        (
            Without<ChapterTitleBrushReveal>,
            Without<ChapterTitleSideReveal>,
            Without<ChapterTitleDividerReveal>,
            Without<ChapterTitleMote>,
            Without<GameBackground>,
            Without<PreviousBackground>,
            Without<ActorImage>,
        ),
    >,
    mut brushes: Query<
        (&mut ChapterTitleBrushReveal, &mut Node, &mut ImageNode),
        (
            Without<ChapterTitleInkCloud>,
            Without<ChapterTitleSideReveal>,
            Without<ChapterTitleDividerReveal>,
            Without<ChapterTitleMote>,
            Without<GameBackground>,
            Without<PreviousBackground>,
            Without<ActorImage>,
        ),
    >,
    mut sides: Query<
        (&ChapterTitleSideReveal, &mut Node, &mut TextColor),
        (
            Without<ChapterTitleInkCloud>,
            Without<ChapterTitleBrushReveal>,
            Without<ChapterTitleDividerReveal>,
            Without<ChapterTitleMote>,
        ),
    >,
    mut dividers: Query<
        (&ChapterTitleDividerReveal, &mut Node, &mut BackgroundColor),
        (
            Without<ChapterTitleInkCloud>,
            Without<ChapterTitleBrushReveal>,
            Without<ChapterTitleSideReveal>,
            Without<ChapterTitleMote>,
            Without<ChapterTitleOverlay>,
        ),
    >,
    mut motes: Query<
        (&ChapterTitleMote, &mut Node, &mut BackgroundColor),
        (
            Without<ChapterTitleInkCloud>,
            Without<ChapterTitleBrushReveal>,
            Without<ChapterTitleSideReveal>,
            Without<ChapterTitleDividerReveal>,
            Without<ChapterTitleOverlay>,
        ),
    >,
) {
    let active = crate::model::chapter_title_index(rendered.background.as_deref()).is_some();
    let master_alpha = if active {
        rendered.background_fade.clamp(0.0, 1.0)
    } else if rendered.chapter_title_leaving && rendered.background_fade < 1.0 {
        1.0
    } else {
        return;
    };

    clock.reduced = reduced_motion();
    if active && !clock.reduced {
        clock.age += time.delta_secs().min(0.05);
    }

    let (bloom_scale, bloom_alpha) = ink_bloom_state(clock.age, clock.reduced);
    for (cloud, mut node, mut img) in &mut ink_clouds {
        let w = cloud.base_width * bloom_scale;
        let h = cloud.base_height * bloom_scale;
        node.width = px(w);
        node.height = px(h);
        node.left = px(cloud.center_x - w * 0.5);
        node.top = px(cloud.center_y - h * 0.5);
        img.color = Color::WHITE.with_alpha(bloom_alpha * master_alpha);
    }

    let settle_y = brush_settle_offset_y(clock.age, clock.reduced);
    let target_frame = (clock.age * 30.0).floor() as i32;
    for (mut brush, mut node, mut img_node) in &mut brushes {
        node.top = px(brush.base_top + settle_y);
        img_node.color = brush.base_color.with_alpha(master_alpha);

        if !brush.finished && (clock.reduced || clock.age >= 2.55 || target_frame != brush.last_frame) {
            brush.last_frame = target_frame;
            if let Some(image) = images.get_mut(&img_node.image)
                && let Some(data) = image.data.as_mut()
                && brush.width > 0
                && brush.height > 0
            {
                let row_stride = brush.width as usize * 4;
                let h_denom = (brush.height.saturating_sub(1)).max(1) as f32;
                let finished_now = clock.reduced || clock.age >= 2.55;
                for (y, row) in data.chunks_exact_mut(row_stride).enumerate() {
                    let y_norm = y as f32 / h_denom;
                    let factor = brush_reveal_alpha(clock.age, y_norm, clock.reduced);
                    let src_offset = y * brush.width as usize;
                    for (x, pixel) in row.chunks_exact_mut(4).enumerate() {
                        let base_a = brush.source_alpha[src_offset + x] as f32;
                        pixel[3] = if finished_now {
                            brush.source_alpha[src_offset + x]
                        } else {
                            (base_a * factor).round().clamp(0.0, 255.0) as u8
                        };
                    }
                }
                if finished_now {
                    brush.finished = true;
                }
            }
        }
    }

    for (side, mut node, mut color) in &mut sides {
        let (ease, alpha) = left_element_state(clock.age, side.delay, side.duration, clock.reduced);
        node.left = px(side.base_left + side.shift_x * (1.0 - ease));
        node.top = px(side.base_top + side.shift_y * (1.0 - ease));
        *color = TextColor(side.base_color.with_alpha(alpha * master_alpha));
    }

    for (div, mut node, mut bg) in &mut dividers {
        let (ease, alpha) = left_element_state(clock.age, div.delay, div.duration, clock.reduced);
        node.width = px(div.full_width * ease);
        *bg = BackgroundColor(div.base_color.with_alpha(alpha * master_alpha));
    }

    for (mote, mut node, mut bg) in &mut motes {
        let (x, y, alpha) = mote_state(mote.index, clock.age, clock.reduced);
        node.left = px(x - mote.diameter * 0.5);
        node.top = px(y - mote.diameter * 0.5);
        bg.0 = Color::srgba(0.14, 0.14, 0.17, alpha * mote.opacity * master_alpha);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ink_bloom_expands_smoothly_and_breathes_gently() {
        let (s0, a0) = ink_bloom_state(0.0, false);
        assert!((s0 - 0.85).abs() < 1e-4);
        assert_eq!(a0, 0.0);

        let (s_mid, a_mid) = ink_bloom_state(0.85, false);
        assert!((0.85..1.0).contains(&s_mid));
        assert!((0.0..1.0).contains(&a_mid));

        let (_, a_settled) = ink_bloom_state(1.75, false);
        assert_eq!(a_settled, 1.0);

        // Breathing stays bounded in [0.99, 1.01] once bloom settles
        for step in 200..500 {
            let t = step as f32 * 0.05;
            let (s, a) = ink_bloom_state(t, false);
            assert!((0.99..=1.01).contains(&s), "t={t} s={s}");
            assert_eq!(a, 1.0);
        }
        assert_eq!(ink_bloom_state(0.2, true), (1.0, 1.0));
    }

    #[test]
    fn brush_reveal_flows_strictly_top_to_bottom_and_finishes() {
        assert_eq!(brush_reveal_alpha(0.50, 0.0, false), 0.0);
        assert!(brush_reveal_alpha(1.20, 0.15, false) > brush_reveal_alpha(1.20, 0.75, false));
        assert!(brush_reveal_alpha(1.85, 0.60, false) > brush_reveal_alpha(1.20, 0.60, false));
        for y in [0.0, 0.25, 0.5, 0.75, 1.0] {
            assert_eq!(brush_reveal_alpha(2.60, y, false), 1.0);
            assert_eq!(brush_reveal_alpha(0.10, y, true), 1.0);
        }
    }

    #[test]
    fn side_elements_and_motes_respect_bounds_and_reduced_motion() {
        assert_eq!(left_element_state(1.30, 1.30, 0.95, false), (0.0, 0.0));
        let (e_mid, a_mid) = left_element_state(1.80, 1.30, 0.95, false);
        assert!(e_mid > 0.0 && e_mid < 1.0 && a_mid > 0.0 && a_mid < 1.0);
        assert_eq!(left_element_state(2.40, 1.30, 0.95, false), (1.0, 1.0));
        assert_eq!(left_element_state(0.0, 1.30, 0.95, true), (1.0, 1.0));

        for index in 0..CHAPTER_TITLE_MOTE_COUNT {
            for step in 0..240 {
                let t = step as f32 * 0.1;
                let (x, y, a) = mote_state(index, t, false);
                assert!((440.0..=890.0).contains(&x), "x={x}");
                assert!((30.0..=480.0).contains(&y), "y={y}");
                assert!((0.0..=0.30).contains(&a), "a={a}");
            }
            assert_eq!(mote_state(index, 2.0, true).2, 0.0);
        }
    }
}
