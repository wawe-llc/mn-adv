//! A dialogue-framed catalogue and reading desk for traditional Mongolian.
//! Reuses A1 ornament UVs and the existing fonts, actions and horizontal drag.
use super::*;

const PAPER_INK: Color = Color::srgb_u8(241, 241, 243);
const INK: Color = Color::srgb_u8(38, 85, 155);
const FAINT: Color = Color::srgb(0.72, 0.77, 0.84);
const CARD_W: f32 = 144.0;
const CARD_GAP: f32 = 16.0;
const CARD_H: f32 = 388.0;
const LIST_X: f32 = 214.0;
const LIST_Y: f32 = 144.0;
const LIST_W: f32 = 954.0;
const VIEW_H: f32 = 404.0;
const READ_X: f32 = 394.0;
const READ_W: f32 = 734.0;
const BODY_H: f32 = 392.0;
const BODY_SIZE: f32 = 25.0;
const BODY_COLUMN: f32 = 38.0;
const BODY_GAP: f32 = 12.0;
const READER_TOP: f32 = 6.0;
const READER_BOTTOM: f32 = 12.0;
const READER_BASELINE: f32 = BODY_H - READER_BOTTOM;
#[derive(Component, Clone)]
struct ReadingColumn {
    source: String,
    legacy: bool,
    height: f32,
    font_size: f32,
}
impl ReadingColumn {
    fn font(&self) -> (&'static str, &'static [u8]) {
        if self.legacy {
            (MONGOLIAN_TIPS_FONT, MONGOLIAN_TIPS_FONT_BYTES())
        } else {
            (MONGOLIAN_UNICODE_FONT, MONGOLIAN_UI_FONT_BYTES())
        }
    }
}
#[derive(Resource, Default)]
struct ReadingTextures(Vec<Handle<Image>>);
const BACK_W: f32 = 48.0;
const BACK_H: f32 = 100.0;
const BACK_SCALE: f32 = 0.16;
#[derive(Component)]
struct FramePiece;
#[derive(Component)]
struct CenteredBackLabel;
#[derive(Resource, Default)]
struct BackLabelTexture(Option<(Handle<Image>, Vec2)>);

#[derive(Component)]
pub(super) struct StyledButton;
#[derive(Component)]
struct PointerHighlight;
#[derive(Component)]
pub(super) struct DeskViewport;
#[derive(Component)]
pub(super) struct ProgressThumb {
    pub width: f32,
    pub origin: f32,
    pub vertical: bool,
}
#[derive(Component)]
pub(super) struct ScrollTrack {
    pub width: f32,
    pub vertical: bool,
}
#[derive(Resource, Default)]
pub(super) struct ScrollbarDrag {
    pointer: Option<GalleryPointer>,
    viewport: Option<Entity>,
    track: Option<Entity>,
    grab_offset: f32,
}
impl ScrollbarDrag {
    pub(super) fn is_active(&self) -> bool {
        self.pointer.is_some()
    }
}
#[derive(Component)]
struct RangeLabel {
    count: usize,
    list: bool,
}
#[derive(Message)]
pub(super) struct ScrollRequest(pub i8);
#[derive(Component)]
struct ReadingSurface;

pub(super) fn install(app: &mut App) {
    app.init_resource::<BackLabelTexture>()
        .init_resource::<ScrollbarDrag>()
        .init_resource::<ReadingTextures>()
        .add_systems(Update, sync_reading_columns.after(handle_actions))
        .add_systems(
            Update,
            scrollbar_pointer
                .after(handle_actions)
                .after(update_tips_horizontal_drag)
                .before(scroll),
        )
        .add_systems(
            Update,
            (
                sync_frame_artwork.after(sync_dialogue_frame_texture),
                sync_back_label,
            ),
        )
        .add_message::<ScrollRequest>()
        .add_systems(
            Update,
            (visuals, scroll)
                .after(handle_actions)
                .after(update_tips_horizontal_drag),
        );
}

pub(super) fn rect(x: f32, y: f32, w: f32, h: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(x),
        top: px(y),
        width: px(w),
        height: px(h),
        ..default()
    }
}

fn rule(p: &mut ChildSpawnerCommands, x: f32, y: f32, w: f32, h: f32, color: Color) {
    p.spawn((rect(x, y, w, h), BackgroundColor(color), Pickable::IGNORE));
}

/// Use the same connected curls and tangent joins as the dialogue printer.
/// Fixed-size transition caps preserve the curve; only straight middles stretch.
fn frame_patches(w: f32, h: f32, s: f32) -> [(Rect, Rect); 14] {
    // The vector hook reaches the flat rule at source x=136 (right x=1664).
    // Cutting corners at 132/1669 clips that tangent and makes the stretched
    // middle begin with a visible step. Include the full curve plus flat ink.
    let cw = 144. * s;
    let ch = 111. * s;
    let mid = (h - 91. * s) * 0.5;
    [
        (Rect::new(0., 0., 144., 111.), Rect::new(0., 0., cw, ch)),
        (
            Rect::new(1657., 0., 1801., 111.),
            Rect::new(w - cw, 0., w, ch),
        ),
        (
            Rect::new(0., 202., 144., 312.),
            Rect::new(0., h - 110. * s, cw, h),
        ),
        (
            Rect::new(1657., 202., 1801., 312.),
            Rect::new(w - cw, h - 110. * s, w, h),
        ),
        (
            Rect::new(900., 0., 901., 40.),
            Rect::new(cw - s, 0., w - cw + s, 40. * s),
        ),
        (
            Rect::new(900., 272., 901., 312.),
            Rect::new(cw - s, h - 40. * s, w - cw + s, h),
        ),
        (
            Rect::new(0., 110., 32., 134.),
            Rect::new(0., 110. * s, 32. * s, 134. * s),
        ),
        (
            Rect::new(1769., 110., 1801., 134.),
            Rect::new(w - 32. * s, 110. * s, w, 134. * s),
        ),
        (
            Rect::new(0., 178., 32., 203.),
            Rect::new(0., h - 134. * s, 32. * s, h - 109. * s),
        ),
        (
            Rect::new(1769., 178., 1801., 203.),
            Rect::new(w - 32. * s, h - 134. * s, w, h - 109. * s),
        ),
        (
            Rect::new(0., 155., 32., 156.),
            Rect::new(0., 133. * s, 32. * s, h - 133. * s),
        ),
        (
            Rect::new(1769., 155., 1801., 156.),
            Rect::new(w - 32. * s, 133. * s, w, h - 133. * s),
        ),
        (
            Rect::new(32., 111., 80., 202.),
            Rect::new(32. * s, mid, 80. * s, mid + 91. * s),
        ),
        (
            Rect::new(1721., 111., 1769., 202.),
            Rect::new(w - 80. * s, mid, w - 32. * s, mid + 91. * s),
        ),
    ]
}

pub(super) fn frame(
    p: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    w: f32,
    h: f32,
    scale: f32,
) {
    let image = assets.load("assets/ui/A1-linear-alpha.png");
    for (source, target) in frame_patches(w, h, scale) {
        p.spawn((
            FramePiece,
            ImageNode {
                rect: Some(source),
                ..ImageNode::new(image.clone())
            },
            rect(target.min.x, target.min.y, target.width(), target.height()),
            Visibility::Hidden,
            Pickable::IGNORE,
        ));
    }
    p.spawn((
        Node {
            border: UiRect::all(px(7. * scale)),
            ..rect(0., 0., w, h)
        },
        BorderColor::all(INK),
        Pickable::IGNORE,
    ));
}

fn sync_frame_artwork(
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut cache: ResMut<DialogueFrameTexture>,
    mut pieces: Query<(&mut ImageNode, &mut Visibility), With<FramePiece>>,
) {
    if pieces.is_empty() {
        return;
    }
    if cache.0.is_none() {
        let source = assets.load("assets/ui/A1-linear-alpha.png");
        let Some(original) = images.get(&source) else {
            return;
        };
        let Some(data) = original.data.as_ref() else {
            return;
        };
        if data.len() != 1801 * 312 * 4 {
            return;
        }
        let mut connected = original.clone();
        connected.data = Some(compose_dialogue_frame(data));
        cache.0 = Some(images.add(connected));
    }
    for (mut image, mut visible) in &mut pieces {
        let handle = cache.0.as_ref().unwrap();
        if image.image != *handle {
            image.image = handle.clone();
        }
        if *visible != Visibility::Inherited {
            *visible = Visibility::Inherited;
        }
    }
}

fn sync_back_label(
    mut images: ResMut<Assets<Image>>,
    mut cache: ResMut<BackLabelTexture>,
    mut labels: Query<(&mut ImageNode, &mut Node, &mut Visibility), With<CenteredBackLabel>>,
) {
    if labels.is_empty() {
        return;
    }
    if cache.0.is_none() {
        // Existing dialogue shaping, the same font file and symmetric ink bounds.
        let Some((image, size)) = rasterize_mongolian_column(MN_UI_BACK, 19.) else {
            return;
        };
        cache.0 = Some((images.add(image), size));
    }
    let (handle, size) = cache.0.as_ref().unwrap();
    for (mut image, mut node, mut visible) in &mut labels {
        if image.image != *handle {
            image.image = handle.clone();
            image.color = INK;
            *node = rect(
                (BACK_W - size.x) * 0.5,
                (BACK_H - size.y) * 0.5,
                size.x,
                size.y,
            );
        }
        if *visible != Visibility::Inherited {
            *visible = Visibility::Inherited;
        }
    }
}

/// Hover feedback belongs outside the paper, not underneath translucent slices.
pub(super) fn pointer_highlight(p: &mut ChildSpawnerCommands) {
    p.spawn((
        PointerHighlight,
        Node {
            position_type: PositionType::Absolute,
            left: px(-4.),
            right: px(-4.),
            top: px(-4.),
            bottom: px(-4.),
            border: UiRect::all(px(1.5)),
            display: Display::None,
            ..default()
        },
        BorderColor::all(INK),
        Pickable::IGNORE,
    ));
}

pub(super) fn plain(
    p: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    text: impl Into<String>,
    node: Node,
    size: f32,
    color: Color,
) {
    p.spawn((
        Text::new(text),
        TextFont {
            font: assets.load(FONT),
            font_size: size,
            ..default()
        },
        TextColor(color),
        TextLayout::new_with_no_wrap(),
        node,
        Pickable::IGNORE,
    ));
}

fn face(source: &str) -> (&'static str, &'static [u8]) {
    if is_legacy_pua_text(source) {
        (MONGOLIAN_TIPS_FONT, MONGOLIAN_TIPS_FONT_BYTES())
    } else {
        (MONGOLIAN_UNICODE_FONT, MONGOLIAN_UI_FONT_BYTES())
    }
}

fn is_vertical(source: &str) -> bool {
    is_legacy_pua_text(source)
        || source
            .chars()
            .any(|c| ('\u{1820}'..='\u{18af}').contains(&c))
}

fn closes_quote(c: char) -> bool {
    matches!(
        c,
        '》' | '〉' | '」' | '』' | '）' | ')' | ']' | '】' | '”' | '’' | '»' | '›'
    )
}

/// A closing mark belongs to the preceding word, even when the imported PDF
/// inserted a space before it. Keep every character and word boundary; only
/// change which visual column owns the mark. No localization data is rewritten.
pub(super) fn attach_closing_marks(columns: Vec<String>) -> Vec<String> {
    let mut result = Vec::<String>::new();
    for column in columns {
        let mut remaining = column.trim();
        while !result.is_empty() && remaining.chars().next().is_some_and(closes_quote) {
            // Move complete tokens, never split a mark attached to another word.
            let end = remaining
                .find(char::is_whitespace)
                .unwrap_or(remaining.len());
            let previous = result.last_mut().unwrap();
            previous.push(' ');
            previous.push_str(&remaining[..end]);
            remaining = remaining[end..].trim_start();
        }
        if !remaining.is_empty() {
            result.push(remaining.to_owned());
        }
    }
    result
}

fn columns(source: &str, size: f32, height: f32) -> Vec<String> {
    attach_closing_marks(mongolian_columns_by_width_for_font(
        source,
        size,
        mongolian_column_usable_height(height),
        usize::MAX,
        face(source).1,
    ))
}

/// Reuse dialogue word wrapping and its oversized-word fitting policy.
/// A word is indivisible, including legacy PUA presentation glyph runs.
/// Only a column that cannot fit at the normal size is reduced, uniformly.
fn reading_columns(source: &str) -> Vec<ReadingColumn> {
    let legacy = is_legacy_pua_text(source);
    let (_, bytes) = face(source);
    let usable = READER_BASELINE - READER_TOP - 2.;
    // The reviewed squares are list bullets, not missing glyphs. Start each
    // item in a fresh column and keep its bullet attached to its first word.
    source.split('■').enumerate().filter_map(|(index, part)| {
        let part = part.trim();
        if index == 0 && part.is_empty() { return None; }
        Some(if index == 0 { part.to_owned() } else { format!("■\u{00a0}{part}") })
    }).flat_map(|part| attach_closing_marks(mongolian_columns_by_width_for_font(
        &part, BODY_SIZE, usable, usize::MAX, bytes,
    )))
    .into_iter()
    .map(|source| {
        let natural = mongolian_text_ink_metrics(&source, BODY_SIZE, bytes)
            .map(|m| m.ink_length_px)
            .unwrap_or(usable);
        let font_size = BODY_SIZE * (usable / natural.max(1.)).min(1.);
        ReadingColumn {
            legacy,
            source,
            height: BODY_H,
            font_size,
        }
    })
    .collect()
}

fn alpha_rows(image: &Image) -> Option<(f32, f32)> {
    let width = image.texture_descriptor.size.width as usize;
    let data = image.data.as_ref()?;
    let mut first = None;
    let mut last = 0;
    for (y, row) in data.chunks_exact(width * 4).enumerate() {
        if row.chunks_exact(4).any(|p| p[3] > 8) {
            first.get_or_insert(y);
            last = y + 1;
        }
    }
    first.map(|first| (first as f32, last as f32))
}

fn reading_image_top(image: &Image) -> f32 {
    // Align actual ink, not the font's differing bearings, on one top edge.
    READER_TOP - alpha_rows(image).map(|(first, _)| first).unwrap_or(0.)
}

fn sync_reading_columns(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut cache: ResMut<ReadingTextures>,
    mut columns: Query<(
        Entity,
        &ReadingColumn,
        &ChildOf,
        &mut ImageNode,
        &mut Node,
        &mut Visibility,
    )>,
) {
    let live = columns
        .iter()
        .map(|(_, _, _, image, _, _)| image.image.id())
        .collect::<std::collections::HashSet<_>>();
    cache.0.retain(|h| {
        if live.contains(&h.id()) {
            true
        } else {
            images.remove(h.id());
            false
        }
    });
    for (entity, spec, parent, mut image, mut node, mut visible) in &mut columns {
        if image.image != Handle::<Image>::default() {
            continue;
        }
        let (font, bytes) = spec.font();
        let Some((texture, size)) =
            rasterize_mongolian_column_for_font(&spec.source, spec.font_size, bytes, 0.)
        else {
            // Retain the old font-fallback path rather than dropping an unusual
            // dynamic update which the authored face cannot rasterize.
            commands.entity(parent.parent()).with_children(|p| {
                spawn_prepared_mongolian_columns(
                    p,
                    &assets.load(font),
                    &[spec.source.clone()],
                    spec.font_size,
                    Color::srgb(0.12, 0.19, 0.29),
                    spec.height,
                    BODY_COLUMN,
                    bytes,
                );
            });
            commands.entity(entity).despawn();
            continue;
        };
        let top = reading_image_top(&texture);
        let handle = images.add(texture);
        cache.0.push(handle.clone());
        image.image = handle;
        *node = rect((BODY_COLUMN - size.x) * 0.5, top, size.x, size.y);
        *visible = Visibility::Inherited;
    }
}

pub(super) fn vertical(
    p: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    source: &str,
    node: Node,
    size: f32,
    height: f32,
    width: f32,
) {
    p.spawn((node, Pickable::IGNORE)).with_children(|p| {
        let (path, bytes) = face(source);
        spawn_mongolian_columns_for_font(
            p,
            &assets.load(path),
            source,
            size,
            INK,
            usize::MAX,
            height,
            width,
            bytes,
        );
    });
}

fn title_layout(source: &str) -> (Vec<String>, f32) {
    let mut size = 25.0;
    loop {
        let prepared = columns(source, size, 280.0);
        if prepared.len() <= 3 || size <= 14.0 {
            return (prepared, size);
        }
        size -= 0.5;
    }
}

fn title(p: &mut ChildSpawnerCommands, assets: &AssetServer, source: &str, y: f32) {
    if !is_vertical(source) {
        p.spawn((
            Text::new(source),
            TextFont {
                font: assets.load(FONT),
                font_size: 22.,
                ..default()
            },
            TextColor(INK),
            TextLayout::default(),
            rect(28., y, CARD_W - 56., 280.),
            Pickable::IGNORE,
        ));
        return;
    }
    let (prepared, size) = title_layout(source);
    let width = prepared.len() as f32 * 28.0;
    p.spawn((
        rect((CARD_W - width) * 0.5, y, width, 280.0),
        Pickable::IGNORE,
    ))
    .with_children(|p| {
        let (path, bytes) = face(source);
        spawn_prepared_mongolian_columns(
            p,
            &assets.load(path),
            &prepared,
            size,
            INK,
            280.0,
            28.0,
            bytes,
        );
    });
}

pub(super) fn button(
    p: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    action: UiAction,
    node: Node,
    label: &str,
    disabled: bool,
) {
    let mut b = p.spawn((
        Button,
        action,
        StyledButton,
        node,
        BackgroundColor(PAPER_INK),
        BorderColor::all(INK),
    ));
    if disabled {
        b.insert(DisabledButton);
    }
    b.with_children(|p| {
        plain(p, assets, label, Node::default(), 25.0, INK);
        pointer_highlight(p);
    });
}

pub(super) fn navigation_node(x: f32, y: f32) -> Node {
    Node {
        border: UiRect::all(px(1.5)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..rect(x, y, 48., 42.)
    }
}

fn shell(
    commands: &mut Commands,
    assets: &AssetServer,
    session: &Session,
    tips: usize,
    body: impl FnOnce(&mut ChildSpawnerCommands),
) {
    let unlocked = session
        .unlocked
        .iter()
        .filter(|s| s.starts_with("Tips/"))
        .count()
        .min(tips);
    commands
        .spawn((
            ModalRoot,
            controller::ControllerPromptKind::Tips,
            controller::ControllerShoulderNav {
                prev: Some(UiAction::MongolianTipsScroll(-1)),
                next: Some(UiAction::MongolianTipsScroll(1)),
            },
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(PAPER_INK),
            GlobalZIndex(50),
        ))
        .with_children(|root| {
            root.spawn((ReferenceStage, reference_stage_node()))
                .with_children(|stage| {
                    stage
                        .spawn((
                            rect(24., 32., 1232., 656.),
                            BackgroundColor(PAPER_INK),
                            Pickable::IGNORE,
                        ))
                        .with_children(|p| frame(p, assets, 1232., 656., 0.5));
                    rule(stage, 176., 112., 1.5, 476., INK);
                    rule(stage, 181., 112., 0.75, 476., FAINT);
                    vertical(
                        stage,
                        assets,
                        MN_UI_TIPS,
                        Node {
                            column_gap: px(4.),
                            ..rect(78., 130., 42., 220.)
                        },
                        34.,
                        220.,
                        38.,
                    );
                    vertical(
                        stage,
                        assets,
                        "ᠨᠡᠭᠡᠭᠡᠭᠰᠡᠨ",
                        rect(83., 414., 30., 116.),
                        19.,
                        116.,
                        28.,
                    );
                    plain(
                        stage,
                        assets,
                        format!("{unlocked:02} / {tips:02}"),
                        rect(55., 554., 105., 32.),
                        20.,
                        INK,
                    );
                    body(stage);
                });
        });
}

pub(super) fn back(p: &mut ChildSpawnerCommands, assets: &AssetServer, action: UiAction) {
    p.spawn((
        Button,
        action,
        StyledButton,
        rect(1176. - BACK_W * 0.5, 562., BACK_W, BACK_H),
        BackgroundColor(PAPER_INK),
        BorderColor::all(INK),
    ))
    .with_children(|b| {
        frame(b, assets, BACK_W, BACK_H, BACK_SCALE);
        pointer_highlight(b);
        b.spawn((
            CenteredBackLabel,
            ImageNode::default(),
            Node::default(),
            Visibility::Hidden,
            Pickable::IGNORE,
        ));
    });
}

fn scroll_footer(
    p: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    x: f32,
    width: f32,
    vertical: bool,
) {
    // Keep the slender artwork, but give mouse/touch a real 44px hit target.
    p.spawn((
        ScrollTrack { width, vertical },
        rect(x, 558., width, 44.),
        Pickable::IGNORE,
    ));
    rule(p, x, 579., width, 2., FAINT);
    p.spawn((
        ProgressThumb {
            width,
            origin: x,
            vertical,
        },
        rect(x, 577., width, 6.),
        BackgroundColor(INK),
        Pickable::IGNORE,
    ));
    for (step, x, label) in if vertical {
        [(-2, 1000., "↑"), (2, 1060., "↓")]
    } else {
        [(-1, 1000., "←"), (1, 1060., "→")]
    } {
        button(
            p,
            assets,
            UiAction::MongolianTipsScroll(step),
            navigation_node(x, 608.),
            label,
            false,
        );
    }
}

pub(super) fn gallery(
    commands: &mut Commands,
    assets: &AssetServer,
    library: &GameLibrary,
    session: &Session,
    page: usize,
) {
    let tips = library.tips(session.locale);
    let total = tips.len();
    let content = (total as f32 * (CARD_W + CARD_GAP) - CARD_GAP + 16.).max(LIST_W);
    shell(commands, assets, session, tips.len(), |p| {
        p.spawn((
            RangeLabel {
                count: total,
                list: true,
            },
            Text::new(format!("001 — 006 / {total:03}")),
            TextFont {
                font: assets.load(FONT),
                font_size: 19.,
                ..default()
            },
            TextColor(INK),
            rect(LIST_X, 94., 520., 28.),
            Pickable::IGNORE,
        ));
        p.spawn((
            DeskViewport,
            TipsHorizontalViewport,
            ScrollPosition(Vec2::new(
                page as f32 * TIPS_PER_PAGE as f32 * (CARD_W + CARD_GAP),
                0.,
            )),
            Node {
                overflow: Overflow::scroll_x(),
                ..rect(LIST_X, LIST_Y, LIST_W, VIEW_H)
            },
        ))
        .with_children(|viewport| {
            viewport
                .spawn((
                    TipsHorizontalContent,
                    UiTransform::IDENTITY,
                    Node {
                        width: px(content),
                        min_width: px(content),
                        height: percent(100),
                        column_gap: px(CARD_GAP),
                        padding: UiRect::all(px(8.)),
                        ..default()
                    },
                ))
                .with_children(|list| {
                    for (index, tip) in tips.iter().enumerate() {
                        let unlocked = session.unlocked.contains(&format!("Tips/{}", tip.id));
                        list.spawn((
                            Button,
                            StyledButton,
                            TipsItemAction(UiAction::ViewTip(index, index / TIPS_PER_PAGE)),
                            Node {
                                width: px(CARD_W),
                                min_width: px(CARD_W),
                                height: px(CARD_H),
                                flex_shrink: 0.,
                                ..default()
                            },
                            BackgroundColor(PAPER_INK),
                            BorderColor::all(INK),
                        ))
                        .with_children(|card| {
                            frame(card, assets, CARD_W, CARD_H, 0.35);
                            pointer_highlight(card);
                            plain(
                                card,
                                assets,
                                tip.id.clone(),
                                rect(54., 20., 64., 26.),
                                20.,
                                INK,
                            );
                            title(card, assets, &tip.title, 70.);
                            if unlocked {
                                rule(card, 52., 366., 40., 2., INK);
                            }
                        });
                    }
                });
        });
        scroll_footer(p, assets, LIST_X, 900., false);
        back(p, assets, UiAction::CloseModal);
    });
}

pub(super) fn detail(
    commands: &mut Commands,
    assets: &AssetServer,
    library: &GameLibrary,
    session: &Session,
    index: usize,
    page: usize,
) {
    let tips = library.tips(session.locale);
    let Some(tip) = tips.get(index) else {
        return;
    };
    let prepared = reading_columns(&tip.body);
    let content = (prepared.len() as f32 * (BODY_COLUMN + BODY_GAP) - BODY_GAP + 32.).max(READ_W);
    shell(commands, assets, session, tips.len(), |p| {
        plain(
            p,
            assets,
            format!("{:03} / {:03}", index + 1, tips.len()),
            rect(LIST_X, 94., 240., 28.),
            19.,
            INK,
        );
        p.spawn((
            rect(LIST_X, 136., CARD_W, 416.),
            BackgroundColor(PAPER_INK),
            Pickable::IGNORE,
        ))
        .with_children(|summary| {
            frame(summary, assets, CARD_W, 416., 0.35);
            plain(
                summary,
                assets,
                tip.id.clone(),
                rect(54., 20., 64., 26.),
                20.,
                INK,
            );
            title(summary, assets, &tip.title, 78.);
        });
        rule(p, 370., 151., 1., 381., FAINT);
        if is_vertical(&tip.body) {
            p.spawn((
                ReadingSurface,
                DeskViewport,
                TipsHorizontalViewport,
                ScrollPosition::default(),
                Node {
                    overflow: Overflow::scroll_x(),
                    ..rect(READ_X, LIST_Y, READ_W, VIEW_H)
                },
            ))
            .with_children(|viewport| {
                viewport
                    .spawn((
                        TipsHorizontalContent,
                        UiTransform::IDENTITY,
                        Node {
                            width: px(content),
                            min_width: px(content),
                            height: px(VIEW_H),
                            min_height: px(VIEW_H),
                            column_gap: px(BODY_GAP),
                            padding: UiRect::axes(px(16.), px(6.)),
                            ..default()
                        },
                    ))
                    .with_children(|body| {
                        for spec in &prepared {
                            body.spawn((
                                Node {
                                    width: px(BODY_COLUMN),
                                    min_width: px(BODY_COLUMN),
                                    height: px(spec.height),
                                    ..default()
                                },
                                Pickable::IGNORE,
                            ))
                            .with_child((
                                spec.clone(),
                                ImageNode {
                                    image: Handle::default(),
                                    color: Color::srgb(0.12, 0.19, 0.29),
                                    ..default()
                                },
                                Node::default(),
                                Visibility::Hidden,
                                Pickable::IGNORE,
                            ));
                        }
                    });
            });
            scroll_footer(p, assets, READ_X, 720., false);
        } else {
            // Retain authored non-Mongolian tip updates with the original CJK
            // fallback face; they require vertical, not horizontal, scrolling.
            let height = (standard_tip_body_height(&tip.body) * UNITY_UI_SCALE).max(VIEW_H);
            p.spawn((
                ReadingSurface,
                TipsDescriptionViewport,
                ScrollPosition::default(),
                Node {
                    overflow: Overflow::scroll_y(),
                    ..rect(READ_X, LIST_Y, READ_W, VIEW_H)
                },
            ))
            .with_children(|v| {
                v.spawn((
                    TipsScrollContent(TipsDragTarget::Description),
                    UiTransform::IDENTITY,
                    Node {
                        width: percent(100),
                        height: px(height),
                        min_height: px(height),
                        padding: UiRect::all(px(12.)),
                        ..default()
                    },
                ))
                .with_child((
                    Text::new(tip.body.clone()),
                    TextFont {
                        font: assets.load(FONT),
                        font_size: 22.,
                        ..default()
                    },
                    TextLayout::default(),
                    TextColor(INK),
                    Node {
                        width: percent(100),
                        ..default()
                    },
                    Pickable::IGNORE,
                ));
            });
            p.spawn((
                TipsScrollbar(TipsDragTarget::Description),
                ImageNode::new(assets.load("assets/ui/A7.png")),
                rect(1132., LIST_Y, 8., VIEW_H),
                Pickable::IGNORE,
            ))
            .with_child((
                TipsDescriptionScrollThumb,
                ImageNode::new(assets.load("assets/ui/A8.png")),
                rect(-3., 0., 14., 24.),
                Pickable::IGNORE,
            ));
        }
        button(
            p,
            assets,
            UiAction::ViewTip(index.saturating_sub(1), page),
            navigation_node(LIST_X, 608.),
            "<",
            index == 0,
        );
        button(
            p,
            assets,
            UiAction::ViewTip((index + 1).min(tips.len() - 1), page),
            navigation_node(LIST_X + 60., 608.),
            ">",
            index + 1 >= tips.len(),
        );
        back(p, assets, UiAction::TipsPage(index / TIPS_PER_PAGE));
    });
}

fn visuals(
    mut buttons: Query<
        (
            &Interaction,
            Option<&DisabledButton>,
            &Children,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        (With<StyledButton>, Without<PointerHighlight>),
    >,
    mut highlights: Query<
        (&mut Node, &mut BorderColor),
        (With<PointerHighlight>, Without<StyledButton>),
    >,
) {
    for (interaction, disabled, children, mut fill, mut border) in &mut buttons {
        // A single paper color in every state, including locked entries.
        if fill.0 != PAPER_INK {
            fill.0 = PAPER_INK;
        }
        let edge = BorderColor::all(if disabled.is_some() { FAINT } else { INK });
        if *border != edge {
            *border = edge;
        }
        for child in children.iter() {
            if let Ok((mut node, mut line)) = highlights.get_mut(child) {
                let display = if disabled.is_none() && *interaction != Interaction::None {
                    Display::Flex
                } else {
                    Display::None
                };
                if node.display != display {
                    node.display = display;
                }
                let color = BorderColor::all(if *interaction == Interaction::Pressed {
                    INK
                } else {
                    FAINT
                });
                if *line != color {
                    *line = color;
                }
            }
        }
    }
}

/// Browser CSS coordinates and the render surface can have different pixel
/// ratios. Prefer the actual canvas mapping over the backend's cached DPR.
pub(super) fn browser_pointer(window: &Window) -> Option<Vec2> {
    #[cfg(target_arch = "wasm32")]
    {
        let document = web_sys::window()?.document()?;
        let root = document.document_element()?;
        let canvas = document.get_element_by_id("bevy")?;
        let x = root
            .get_attribute("data-mn_adv-pointer-x")?
            .parse::<f32>()
            .ok()?;
        let y = root
            .get_attribute("data-mn_adv-pointer-y")?
            .parse::<f32>()
            .ok()?;
        let width = canvas.client_width() as f32;
        let height = canvas.client_height() as f32;
        (width > 0. && height > 0.).then(|| {
            Vec2::new(
                x * window.resolution.physical_width() as f32 / width,
                y * window.resolution.physical_height() as f32 / height,
            )
        })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = window;
        None
    }
}

pub(super) fn canvas_pointer(window: &Window, fallback: Vec2) -> Vec2 {
    browser_pointer(window).unwrap_or(fallback)
}

pub(super) fn canvas_cursor(window: &Window) -> Option<Vec2> {
    // Read the browser point first: a stale backend DPR may reject an otherwise
    // valid CSS cursor as outside the window before a caller can normalize it.
    browser_pointer(window).or_else(|| window.physical_cursor_position())
}

fn scrollbar_thumb_width(track: f32, viewport: f32, content: f32) -> f32 {
    (track * (viewport / content.max(viewport).max(1.))).clamp(36.0_f32.min(track), track)
}

fn scrollbar_progress(pointer: f32, grab_offset: f32, fraction: f32) -> f32 {
    let travel = 1. - fraction;
    if travel <= 0.0001 {
        0.
    } else {
        ((pointer - grab_offset) / travel).clamp(0., 1.)
    }
}

/// Capture the originating pointer until release, including outside the rail.
/// Coordinates are normalized in the track's own transform, so aspect ratio,
/// browser scaling and device pixel ratio do not change the drag mapping.
fn scrollbar_pointer(
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut wheel: MessageReader<MouseWheel>,
    mut state: ResMut<ScrollbarDrag>,
    mut horizontal: ResMut<TipsHorizontalDragState>,
    mut views: Query<(Entity, &mut ScrollPosition, &ComputedNode), With<DeskViewport>>,
    tracks: Query<(Entity, &ScrollTrack, &ComputedNode, &UiGlobalTransform)>,
    mut content: Query<&mut UiTransform, With<TipsHorizontalContent>>,
) {
    let mut wheel_delta = 0.;
    for e in wheel.read() {
        wheel_delta -= (e.x + e.y)
            * if e.unit == MouseScrollUnit::Line {
                70.
            } else {
                1.
            };
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let Ok((viewport, mut pos, node)) = views.single_mut() else {
        *state = ScrollbarDrag::default();
        return;
    };
    if state.viewport.is_some_and(|id| id != viewport) {
        *state = ScrollbarDrag::default();
        return;
    }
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
    let captured = state.pointer;
    let (point, released) = if let Some(pointer) = captured {
        match pointer {
            GalleryPointer::Mouse => (canvas_cursor(window), !mouse.pressed(MouseButton::Left)),
            GalleryPointer::Touch(id) => (
                touches
                    .get_pressed(id)
                    .or_else(|| touches.get_released(id))
                    .map(|t| canvas_pointer(window, t.position() * window.scale_factor())),
                touches.get_pressed(id).is_none(),
            ),
        }
    } else {
        (
            start.map(|(_, p)| p).or_else(|| canvas_cursor(window)),
            false,
        )
    };
    let Some(point) = point else {
        *state = ScrollbarDrag::default();
        return;
    };
    let rail = if captured.is_some() {
        state.track.and_then(|id| tracks.get(id).ok())
    } else if start.is_some() || wheel_delta != 0. {
        tracks
            .iter()
            .find(|(_, _, n, t)| n.contains_point(**t, point))
    } else {
        None
    };
    let Some((track, spec, computed, transform)) = rail else {
        if captured.is_some() {
            *state = ScrollbarDrag::default();
        }
        return;
    };
    let size = node.size() * node.inverse_scale_factor();
    let extent = node.content_size() * node.inverse_scale_factor();
    let limit = (extent - size).max(Vec2::ZERO);
    let (view, total, at, max) = if spec.vertical {
        (size.y, extent.y, pos.y, limit.y)
    } else {
        (size.x, extent.x, pos.x, limit.x)
    };
    if max <= 0.1 || computed.size().x <= 0.1 {
        *state = ScrollbarDrag::default();
        return;
    }
    let Some(inverse) = transform.try_inverse() else {
        *state = ScrollbarDrag::default();
        return;
    };
    let fraction = scrollbar_thumb_width(spec.width, view, total) / spec.width;
    let pointer = inverse.transform_point2(point).x / computed.size().x + 0.5;
    if let Some((pointer_id, _)) = start.filter(|_| captured.is_none()) {
        let left = (at / max).clamp(0., 1.) * (1. - fraction);
        state.pointer = Some(pointer_id);
        state.viewport = Some(viewport);
        state.track = Some(track);
        state.grab_offset = if (left..=left + fraction).contains(&pointer) {
            pointer - left
        } else {
            fraction * 0.5
        };
    }
    let target = if state.pointer.is_some() {
        scrollbar_progress(pointer, state.grab_offset, fraction) * max
    } else {
        (at + wheel_delta).clamp(0., max)
    };
    if spec.vertical {
        pos.y = target;
    } else {
        pos.x = target;
    }
    pos.x = pos.x.clamp(0., limit.x);
    pos.y = pos.y.clamp(0., limit.y);
    // Cancel content inertia/overscroll instead of fighting its spring next frame.
    *horizontal = TipsHorizontalDragState::default();
    for mut t in &mut content {
        t.translation.x = px(0.);
    }
    if released {
        *state = ScrollbarDrag::default();
    }
}

fn scroll(
    bar: Res<ScrollbarDrag>,
    mut wheel: MessageReader<MouseWheel>,
    mut requests: MessageReader<ScrollRequest>,
    mut commands: Commands,
    nav: Query<(Entity, &UiAction, Option<&DisabledButton>), With<StyledButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut drag: ResMut<TipsHorizontalDragState>,
    mut view: Query<(&mut ScrollPosition, &ComputedNode, &UiGlobalTransform), With<DeskViewport>>,
    mut thumbs: Query<(&ProgressThumb, &mut Node)>,
    mut labels: Query<(&RangeLabel, &mut Text)>,
    mut content: Query<&mut UiTransform, With<TipsHorizontalContent>>,
) {
    let mut wheel_xy = Vec2::ZERO;
    for e in wheel.read() {
        let scale = if e.unit == MouseScrollUnit::Line {
            70.
        } else {
            1.
        };
        wheel_xy -= Vec2::new(e.x, e.y) * scale;
    }
    let mut steps = Vec2::ZERO;
    for r in requests.read() {
        if r.0.abs() == 2 {
            steps.y += r.0.signum() as f32;
        } else {
            steps.x += r.0 as f32;
        }
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let cursor = canvas_cursor(window);
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    for (mut pos, node, transform) in &mut view {
        let size = node.size() * node.inverse_scale_factor();
        let extent = node.content_size() * node.inverse_scale_factor();
        if size.x <= 0.1 {
            continue;
        }
        let limit = Vec2::new((extent.x - size.x).max(0.), 0.);
        pos.y = 0.;
        let hovered = cursor.is_some_and(|p| node.contains_point(*transform, p));
        if bar.pointer.is_none()
            && (steps != Vec2::ZERO
                || (hovered && drag.pointer.is_none() && wheel_xy != Vec2::ZERO))
        {
            pos.x += steps.x * size.x * 0.92;
            pos.y += steps.y * size.y * 0.85;
            if hovered {
                pos.x += wheel_xy.x;
                if limit.y > 0.1 && !shift {
                    pos.y += wheel_xy.y;
                } else {
                    pos.x += wheel_xy.y;
                }
            }
            pos.x = pos.x.clamp(0., limit.x);
            pos.y = pos.y.clamp(0., limit.y);
            *drag = TipsHorizontalDragState::default();
            for mut t in &mut content {
                t.translation.x = px(0.);
            }
        }
        for (entity, action, disabled) in &nav {
            if let UiAction::MongolianTipsScroll(direction) = action {
                let (at, max) = if direction.abs() == 2 {
                    (pos.y, limit.y)
                } else {
                    (pos.x, limit.x)
                };
                let blocked = max <= 0.1
                    || (*direction < 0 && at <= 0.1)
                    || (*direction > 0 && at >= max - 0.1);
                if blocked && disabled.is_none() {
                    commands.entity(entity).insert(DisabledButton);
                } else if !blocked && disabled.is_some() {
                    commands.entity(entity).remove::<DisabledButton>();
                }
            }
        }
        for (spec, mut thumb) in &mut thumbs {
            let (view, total, at, max) = if spec.vertical {
                (size.y, extent.y, pos.y, limit.y)
            } else {
                (size.x, extent.x, pos.x, limit.x)
            };
            let progress = if max > 0. {
                at.clamp(0., max) / max
            } else {
                0.
            };
            let width = scrollbar_thumb_width(spec.width, view, total);
            thumb.width = px(width);
            thumb.left = px(spec.origin + (spec.width - width) * progress);
        }
        for (spec, mut label) in &mut labels {
            if spec.list {
                let first = (pos.x.max(0.) / (CARD_W + CARD_GAP)).floor() as usize;
                let last = ((pos.x + size.x) / (CARD_W + CARD_GAP)).ceil() as usize;
                let value = format!(
                    "{:03} — {:03} / {:03}",
                    (first + 1).min(spec.count),
                    last.min(spec.count),
                    spec.count
                );
                if label.0 != value {
                    label.0 = value;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;



    #[test]
    fn scrollbar_mapping_preserves_the_grab_point_and_clamps_both_ends() {
        for (track, view, total) in [(900., 954., 8480.), (720., 404., 900.), (300., 404., 404.)] {
            let fraction = scrollbar_thumb_width(track, view, total) / track;
            assert!(fraction > 0. && fraction <= 1.);
            if fraction < 1. {
                for at in [0., 0.25, 0.75, 1.] {
                    let grab = fraction * 0.23;
                    let pointer = at * (1. - fraction) + grab;
                    assert!((scrollbar_progress(pointer, grab, fraction) - at).abs() < 0.0001);
                }
                assert_eq!(scrollbar_progress(-1., fraction * 0.5, fraction), 0.);
                assert_eq!(scrollbar_progress(2., fraction * 0.5, fraction), 1.);
                assert!((scrollbar_progress(0.5, fraction * 0.5, fraction) - 0.5).abs() < 0.0001);
            } else {
                assert_eq!(scrollbar_progress(0.9, 0.5, fraction), 0.);
            }
        }
    }


    #[test]
    fn back_button_is_narrow_and_its_original_font_ink_is_centered() {
        let (image, size) = rasterize_mongolian_column(MN_UI_BACK, 19.).unwrap();
        assert!(BACK_W < 64. && size.x < BACK_W && size.y < BACK_H);
        let data = image.data.as_ref().unwrap();
        let w = size.x as usize;
        let h = size.y as usize;
        let mut min = Vec2::splat(f32::MAX);
        let mut max = Vec2::ZERO;
        for y in 0..h {
            for x in 0..w {
                if data[(y * w + x) * 4 + 3] > 32 {
                    min = min.min(Vec2::new(x as f32, y as f32));
                    max = max.max(Vec2::new(x as f32 + 1., y as f32 + 1.));
                }
            }
        }
        let center = (Vec2::new(BACK_W, BACK_H) - size) * 0.5 + (min + max) * 0.5;
        assert!((center.x - BACK_W * 0.5).abs() < 1. && (center.y - BACK_H * 0.5).abs() < 1.);
    }

    #[test]
    fn hover_and_press_never_tint_the_paper_behind_translucent_corners() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_systems(Update, visuals);
        let child = app
            .world_mut()
            .spawn((PointerHighlight, Node::default(), BorderColor::all(INK)))
            .id();
        let button = app
            .world_mut()
            .spawn((
                Button,
                StyledButton,
                BackgroundColor(Color::BLACK),
                BorderColor::all(INK),
            ))
            .add_child(child)
            .id();
        for interaction in [
            Interaction::None,
            Interaction::Hovered,
            Interaction::Pressed,
        ] {
            app.world_mut().entity_mut(button).insert(interaction);
            app.update();
            assert_eq!(
                app.world().get::<BackgroundColor>(button).unwrap().0,
                PAPER_INK
            );
            assert_eq!(
                app.world().get::<Node>(child).unwrap().display,
                if interaction == Interaction::None {
                    Display::None
                } else {
                    Display::Flex
                }
            );
        }
    }

    #[test]
    fn frame_strips_overlap_corners_and_keep_the_authored_double_rules() {
        for (w, h, s) in [
            (1232., 656., 0.5),
            (144., 388., 0.35),
            (84., 240., 0.22),
            (BACK_W, BACK_H, BACK_SCALE),
        ] {
            let p = frame_patches(w, h, s);
            for (source, target) in p {
                assert!(source.width() > 0. && source.height() > 0.);
                assert!(target.width() > 0. && target.height() > 0.);
            }
            assert!(p[4].1.min.x < p[0].1.max.x && p[4].1.max.x > p[1].1.min.x);
            assert!(p[5].1.min.x < p[2].1.max.x && p[5].1.max.x > p[3].1.min.x);
            assert!(p[6].1.min.y < p[0].1.max.y && p[6].1.max.y > p[10].1.min.y);
            assert!(p[0].0.max.x > 136. && p[2].0.max.x > 136.);
            assert!(p[1].0.min.x < 1664. && p[3].0.min.x < 1664.);
            assert_eq!(p[0].0.max.y, 111.);
            assert_eq!(p[2].0.min.y, 202.);
            assert_eq!(p[4].0, Rect::new(900., 0., 901., 40.));
            assert_eq!(p[5].0, Rect::new(900., 272., 901., 312.));
            for i in [0, 1, 2, 3, 6, 7, 8, 9, 12, 13] {
                let ratio = p[i].1.size() / p[i].0.size();
                assert!((ratio.x - s).abs() < 0.0001 && (ratio.y - s).abs() < 0.0001);
            }
        }
    }

    #[test]
    fn glossary_layout_reserves_a_real_footer_and_preserves_all_words() {
        assert!(LIST_Y + VIEW_H < 577.);
        assert!(LIST_X + LIST_W < 1144. + 64.);
        let library = GameLibrary::default();
        for tip in library.tips(Locale::Mongolian) {
            let (title, size) = title_layout(&tip.title);
            assert!(title.len() <= 3, "{}: title too wide at {}", tip.id, size);
            assert_eq!(
                title.join(" ").split_whitespace().collect::<Vec<_>>(),
                tip.title.split_whitespace().collect::<Vec<_>>()
            );
            let body = columns(&tip.body, BODY_SIZE, BODY_H);
            assert_eq!(
                body.join(" ").split_whitespace().collect::<Vec<_>>(),
                tip.body.split_whitespace().collect::<Vec<_>>()
            );
        }
    }

}
