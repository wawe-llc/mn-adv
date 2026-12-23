//! Landscape adaptation of the original mn-adv BacklogUI/BacklogMessage:
//! dark full-screen reading, white author/body text, real rollback controls,
//! 100-message capacity and automatic positioning at the newest message.
use super::mongolian_tips::{DeskViewport, ProgressThumb, ScrollTrack, rect};
use super::*;

const DARK: Color = Color::srgb_u8(35, 31, 32);
const X: f32 = 100.;
const Y: f32 = 48.;
const WIDTH: f32 = 1080.;
const HEIGHT: f32 = 520.;
const SIZE: f32 = 24.;
const COLUMN: f32 = 40.;
const GROUP_GAP: f32 = 40.;

#[derive(Component)]
struct HistoryViewport;
#[derive(Component)]
struct OpenAtEnd(u8);
#[derive(Component)]
struct HistoryRail;
#[derive(Component)]
struct DarkButton;
#[derive(Component)]
struct RollbackIcon;
#[derive(Component)]
struct HistoryMessage(usize);
#[derive(Component)]
struct Glyph {
    source: String,
    size: f32,
    legacy: bool,
    area: Vec2,
    centered: bool,
}
#[derive(Resource, Default)]
struct GlyphTextures(Vec<Handle<Image>>);

struct ColumnPlan {
    source: String,
    cjk: bool,
    size: f32,
    legacy: bool,
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<GlyphTextures>().add_systems(Update,
        (prepare_glyphs, open_at_end, visuals).after(handle_actions));
}

fn font(legacy: bool) -> (&'static str, &'static [u8]) {
    if legacy { (MONGOLIAN_DIALOGUE_FONT, MONGOLIAN_DIALOGUE_FONT_BYTES()) }
    else { (MONGOLIAN_UNICODE_FONT, MONGOLIAN_UI_FONT_BYTES()) }
}

fn is_cjk(c: char) -> bool {
    matches!(c, '\u{2e80}'..='\u{9fff}' | '\u{ff01}'..='\u{ff9f}')
}

fn append_run(result: &mut Vec<ColumnPlan>, source: &str, cjk: bool, legacy: bool) {
    if source.trim().is_empty() { return; }
    let usable = HEIGHT - 12.;
    if cjk {
        let chars = source.chars().collect::<Vec<_>>();
        let per_column = (usable / (SIZE * 1.25)).floor().max(1.) as usize;
        for chunk in chars.chunks(per_column) {
            result.push(ColumnPlan { source: chunk.iter().collect(), cjk: true, size: SIZE, legacy: false });
        }
    } else {
        let bytes = font(legacy).1;
        // Complete Mongolian words are indivisible; only oversized whole-word
        // columns are uniformly fitted. CJK uses its own real fallback face.
        for source in mongolian_columns_by_width_for_font(source, SIZE, usable, usize::MAX, bytes) {
            let natural = mongolian_text_ink_metrics(&source, SIZE, bytes)
                .map(|m| m.ink_length_px).unwrap_or(usable);
            result.push(ColumnPlan { source, cjk: false, legacy, size: SIZE * (usable / natural.max(1.)).min(1.) });
        }
    }
}

fn plan(source: &str) -> Vec<ColumnPlan> {
    let legacy = is_legacy_pua_text(source);
    let mut result = Vec::new();
    let mut run = String::new();
    let mut cjk = source.chars().next().is_some_and(is_cjk);
    for ch in source.chars() {
        let next = is_cjk(ch);
        if next != cjk { append_run(&mut result, &run, cjk, legacy);run.clear();cjk = next; }
        run.push(ch);
    }
    append_run(&mut result, &run, cjk, legacy);
    result
}

fn cjk_column(p: &mut ChildSpawnerCommands, assets: &AssetServer, col: &ColumnPlan, x: f32) {
    for (i, ch) in col.source.chars().enumerate() {
        p.spawn((Text::new(ch.to_string()), TextFont { font: assets.load(FONT), font_size: col.size, ..default() },
            TextColor(Color::WHITE), TextLayout::new_with_justify(Justify::Center),
            rect(x, 4. + i as f32 * col.size * 1.25, COLUMN, col.size * 1.25), Pickable::IGNORE));
    }
}

fn glyph(p: &mut ChildSpawnerCommands, source: String, size: f32, legacy: bool,
    node: Node, area: Vec2, centered: bool) {
    p.spawn((Glyph { source, size, legacy, area, centered },
        ImageNode { image: Handle::default(), ..default() }, node,
        Visibility::Hidden, Pickable::IGNORE));
}

fn prepare_glyphs(
    mut commands: Commands, assets: Res<AssetServer>, mut images: ResMut<Assets<Image>>,
    mut cache: ResMut<GlyphTextures>,
    mut query: Query<(Entity, &Glyph, &mut ImageNode, &mut Node, &mut Visibility)>,
) {
    let live = query.iter().map(|(_, _, image, _, _)| image.image.id())
        .collect::<std::collections::HashSet<_>>();
    cache.0.retain(|h| if live.contains(&h.id()) { true } else { images.remove(h.id()); false });
    for (entity, spec, mut image, mut node, mut visible) in &mut query {
        if image.image != Handle::<Image>::default() { continue; }
        let (path, bytes) = font(spec.legacy);
        let Some((texture, size)) = rasterize_mongolian_column_for_font(&spec.source, spec.size, bytes, 0.) else {
            // Preserve unusual dynamic source text through the existing font
            // fallback, rather than silently dropping an authored line.
            commands.entity(entity).with_children(|p| {
                spawn_prepared_mongolian_columns(p, &assets.load(path), &[spec.source.clone()],
                    spec.size, Color::WHITE, spec.area.y, spec.area.x, bytes);
            });
            commands.entity(entity).remove::<(Glyph, ImageNode)>();
            *visible = Visibility::Inherited;
            continue;
        };
        let width = texture.texture_descriptor.size.width as usize;
        let first = texture.data.as_ref().and_then(|d| d.chunks_exact(width * 4)
            .position(|row| row.chunks_exact(4).any(|p| p[3] > 8))).unwrap_or(0) as f32;
        // Node's original position identifies the message/column; position the
        // actual ink inside it, not the font's inconsistent vertical bearings.
        let Val::Px(left) = node.left else { continue; };
        let Val::Px(top) = node.top else { continue; };
        *node = rect(left + (spec.area.x - size.x) * 0.5,
            top + if spec.centered { (spec.area.y - size.y) * 0.5 } else { 4. - first },
            size.x, size.y);
        let handle = images.add(texture);cache.0.push(handle.clone());image.image = handle;
        *visible = Visibility::Inherited;
    }
}

fn author(p: &mut ChildSpawnerCommands, assets: &AssetServer, source: &str) -> f32 {
    if is_legacy_pua_text(source) || source.chars().any(|c| ('\u{1820}'..='\u{18af}').contains(&c)) {
        let legacy = is_legacy_pua_text(source);
        let natural = mongolian_text_ink_metrics(source, 22., font(legacy).1)
            .map(|m| m.ink_length_px).unwrap_or(212.);
        let size = 22. * (212. / natural.max(1.)).min(1.);
        glyph(p, source.to_owned(), size, legacy, rect(0., 0., 44., 220.), Vec2::new(44., 220.), false);
        natural.min(212.) + 8.
    } else {
        // Keep untranslated CJK actor names upright and complete, as in the
        // dialogue speaker fitter; do not rotate them or invent translations.
        let size = 20_f32.min(212. / (source.chars().count().max(1) as f32 * 1.3));
        let text = source.chars().map(|c| c.to_string()).collect::<Vec<_>>().join("\n");
        p.spawn((Text::new(text), TextFont { font: assets.load(FONT), font_size: size, ..default() },
            TextColor(Color::WHITE), TextLayout::new_with_justify(Justify::Center),
            rect(0., 4., 44., 220.), Pickable::IGNORE));
        source.chars().count() as f32 * size * 1.3 + 8.
    }
}

pub(super) fn spawn(commands: &mut Commands, assets: &AssetServer, session: &Session,
    rollback: &RollbackHistory) {
    let first = session.history.len().saturating_sub(BACKLOG_CAPACITY);
    let planned = session.history.iter().enumerate().skip(first).map(|(index, line)| {
        let columns = plan(&line.text);
        let can_rollback = rollback_snapshot_position(rollback, index + 1).is_some();
        let speaker = line.speaker.as_deref().filter(|s| !s.trim().is_empty());
        let header = if speaker.is_some() || can_rollback { 52. } else { 0. };
        let width = header + columns.len().max(1) as f32 * COLUMN;
        (index, line, columns, can_rollback, speaker, header, width)
    }).collect::<Vec<_>>();
    let total = (planned.iter().map(|p| p.6).sum::<f32>()
        + planned.len().saturating_sub(1) as f32 * GROUP_GAP).max(WIDTH);
    commands.spawn((ModalRoot, controller::ControllerPromptKind::Backlog, Node { position_type: PositionType::Absolute,
        width: percent(100), height: percent(100), align_items: AlignItems::Center,
        justify_content: JustifyContent::Center, ..default() }, BackgroundColor(DARK), GlobalZIndex(50)))
        .with_children(|root| {
            root.spawn((ReferenceStage, reference_stage_node())).with_children(|p| {
                p.spawn((HistoryViewport, DeskViewport, TipsHorizontalViewport, OpenAtEnd(4),
                    ScrollPosition(Vec2::new(f32::MAX, 0.)),
                    Node { overflow: Overflow::scroll_x(), ..rect(X, Y, WIDTH, HEIGHT) }))
                    .with_children(|viewport| {
                        viewport.spawn((TipsHorizontalContent, UiTransform::IDENTITY,
                            Node { width: px(total), min_width: px(total), height: px(HEIGHT),
                                flex_direction: FlexDirection::Row, column_gap: px(GROUP_GAP), ..default() }))
                            .with_children(|content| {
                                for (index, _, columns, can_rollback, speaker, header, width) in &planned {
                                    content.spawn((HistoryMessage(index + 1), Node { width: px(*width),
                                        min_width: px(*width), height: px(HEIGHT), flex_shrink: 0., ..default() }))
                                        .with_children(|message| {
                                            let height = speaker.map(|s| author(message, assets, s)).unwrap_or(0.);
                                            if *can_rollback {
                                                message.spawn((Button, InvisibleButton, DarkButton,
                                                    TipsItemAction(UiAction::RollbackToHistory(index + 1)),
                                                    rect(0., height + 12., 44., 44.), BackgroundColor(Color::NONE)))
                                                    .with_child((RollbackIcon, ImageNode {
                                                        color: Color::WHITE.with_alpha(0.490_196_08),
                                                        ..ImageNode::new(assets.load("assets/ui/icons/backlog_rollback.png"))
                                                    }, rect(9., 9., 26., 26.), Pickable::IGNORE));
                                            }
                                            for (i, col) in columns.iter().enumerate() {
                                                let x = header + i as f32 * COLUMN;
                                                if col.cjk { cjk_column(message, assets, col, x); }
                                                else { glyph(message, col.source.clone(), col.size, col.legacy,
                                                    rect(x, 0., COLUMN, HEIGHT), Vec2::new(COLUMN, HEIGHT), false); }
                                            }
                                        });
                                }
                            });
                    });
                p.spawn((HistoryRail, ScrollTrack { width: WIDTH, vertical: false },
                    rect(X, 584., WIDTH, 44.), Pickable::IGNORE)).with_children(|p| {
                    p.spawn((rect(0., 16., WIDTH, 12.), BackgroundColor(Color::srgba(0., 0., 0., 0.392_156_87)), Pickable::IGNORE));
                    p.spawn((ProgressThumb { width: WIDTH, origin: 0., vertical: false },
                        rect(0., 16., WIDTH, 12.), BackgroundColor(Color::WHITE), Pickable::IGNORE));
                });
                p.spawn((Button, ControlButton, InvisibleButton, DarkButton, UiAction::CloseModal,
                    rect(X, 636., WIDTH, 64.), BackgroundColor(Color::NONE))).with_children(|p| {
                    let close = "ᠬᠠᠭᠠᠬᠤ";
                    let natural = mongolian_text_ink_metrics(close, 19., MONGOLIAN_UI_FONT_BYTES())
                        .map(|m| m.ink_length_px).unwrap_or(52.);
                    glyph(p, close.into(), 19. * (52. / natural.max(1.)).min(1.), false,
                        rect((WIDTH - 32.) * 0.5, 4., 32., 56.), Vec2::new(32., 56.), true);
                });
            });
        });
}

fn open_at_end(mut commands: Commands,
    mut views: Query<(Entity, &mut ScrollPosition, &ComputedNode, &mut OpenAtEnd), With<HistoryViewport>>,
) {
    for (entity, mut pos, node, mut count) in &mut views {
        pos.x = ((node.content_size().x - node.size().x) * node.inverse_scale_factor()).max(0.);
        pos.y = 0.;count.0 = count.0.saturating_sub(1);
        if count.0 == 0 { commands.entity(entity).remove::<OpenAtEnd>(); }
    }
}

fn visuals(
    mut buttons: Query<(&Interaction, &Children, &mut BackgroundColor), With<DarkButton>>,
    mut icons: Query<&mut ImageNode, With<RollbackIcon>>,
    views: Query<&ComputedNode, With<HistoryViewport>>,
    mut rails: Query<&mut Visibility, With<HistoryRail>>,
) {
    for (interaction, children, mut fill) in &mut buttons {
        fill.0 = Color::WHITE.with_alpha(match interaction {
            Interaction::Pressed => 0.12, Interaction::Hovered => 0.06, _ => 0.,
        });
        for child in children.iter() {
            if let Ok(mut icon) = icons.get_mut(child) {
                icon.color = Color::WHITE.with_alpha(if *interaction == Interaction::None { 0.490_196_08 } else { 1. });
            }
        }
    }
    let overflow = views.single().is_ok_and(|n| n.content_size().x > n.size().x + 0.5);
    for mut visible in &mut rails { *visible = if overflow { Visibility::Inherited } else { Visibility::Hidden }; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn untranslated_cjk_history_uses_real_upright_glyphs_not_mongolian_tofu() {
        let source = "（我应该怎么回答他呢？如果说自己是被神父带来的会不会很奇怪？）";
        let cols = plan(source);
        assert!(cols.len() >= 2 && cols.iter().all(|c| c.cjk));
        assert_eq!(cols.iter().map(|c| c.source.as_str()).collect::<String>(), source);
        let face = ttf_parser::Face::parse(game_asset_bytes!("assets/fonts/NotoSansSC-Regular.otf", "../../../../examples/mongolian-wind-demo/assets/fonts/NotoSansSC-Regular.otf"), 0).unwrap();
        for c in source.chars() { assert!(face.glyph_index(c).is_some(), "CJK fallback lacks {c}"); }
        let mixed = plan("ᠰᠠᠢᠨ（你好）ᠪᠠᠲᠤ");
        assert!(mixed.iter().any(|c| c.cjk) && mixed.iter().any(|c| !c.cjk));
    }
    #[test]
    fn export_backlog_qa_layout_when_requested() {
        let Ok(path) = std::env::var("MN_ADV_BACKLOG_QA_DIR") else { return; };
        let root = std::path::PathBuf::from(path);
        for name in ["backlog-real", "backlog-capacity"] {
            let session: Session = serde_json::from_slice(&std::fs::read(root.join(format!("fixtures/{name}.json"))).unwrap()).unwrap();
            let mut x = 0.;
            let mut rows = Vec::new();
            for (i, line) in session.history.iter().enumerate().skip(session.history.len().saturating_sub(BACKLOG_CAPACITY)) {
                let saved = session.saved_rollback.iter().rev().find(|s|
                    (if s.shared_history { s.history_len } else { s.state.history.len() }) == i + 1);
                let speaker = line.speaker.as_deref().filter(|s| !s.trim().is_empty());
                let header = if speaker.is_some() || saved.is_some() { 52. } else { 0. };
                let columns = plan(&line.text);
                let width = header + columns.len().max(1) as f32 * COLUMN;
                let author_height = speaker.map(|source| {
                    if is_legacy_pua_text(source) || source.chars().any(|c| ('\u{1820}'..='\u{18af}').contains(&c)) {
                        mongolian_text_ink_metrics(source, 22., font(is_legacy_pua_text(source)).1)
                            .map(|m| m.ink_length_px).unwrap_or(212.).min(212.) + 8.
                    } else {
                        let size = 20_f32.min(212. / (source.chars().count().max(1) as f32 * 1.3));
                        source.chars().count() as f32 * size * 1.3 + 8.
                    }
                }).unwrap_or(0.);
                rows.push(serde_json::json!({"history_len":i+1,"x":x,"width":width,"rollback_y":author_height+34.,
                    "target":saved.map(|s| serde_json::json!({"script_name":s.state.script_name,"ip":s.state.ip,
                        "text":s.state.text,"history_len":if s.shared_history{s.history_len}else{s.state.history.len()}})),
                    "columns":columns.iter().map(|c| serde_json::json!({"source":c.source,"font_size":c.size,"cjk":c.cjk})).collect::<Vec<_>>()}));
                x += width + GROUP_GAP;
            }
            std::fs::write(root.join(format!("fixtures/{name}-layout.json")),
                serde_json::to_vec_pretty(&serde_json::json!({"rows":rows,"total_width":(x-GROUP_GAP).max(WIDTH),"viewport": [X,Y,WIDTH,HEIGHT]})).unwrap()).unwrap();
        }
    }
    #[test]
    fn complete_words_fit_one_horizontal_reading_lane() {
        for source in ["ᠪᠠᠲᠤ ᠰᠠᠢᠨ", &"ᠮ".repeat(120)] {
            let columns = plan(source);
            assert_eq!(columns.iter().map(|p| p.source.as_str()).collect::<Vec<_>>().join(" ")
                .split_whitespace().collect::<Vec<_>>(), source.split_whitespace().collect::<Vec<_>>());
            for col in columns {
                assert!(mongolian_text_ink_metrics(&col.source, col.size, font(col.legacy).1)
                    .unwrap().ink_length_px <= HEIGHT - 11.);
            }
        }
    }
    #[test]
    fn keeps_original_capacity_and_real_absolute_rollback_targets() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Font>().init_asset::<Image>();
        let assets = app.world().resource::<AssetServer>().clone();
        let mut session = Session::new(Locale::Mongolian, "Stage1");
        session.history = (0..120).map(|_| crate::model::HistoryLine {
            speaker: Some("ᠪᠠᠲᠤ".into()), text: "ᠰᠠᠢᠨ".into(),
        }).collect();
        let mut history = RollbackHistory::default();
        let mut old = session.clone();old.history.truncate(119);history.snapshots.push_back(old);
        spawn(&mut app.world_mut().commands(), &assets, &session, &history);app.world_mut().flush();
        let world = app.world_mut();
        let indices = world.query::<&HistoryMessage>().iter(world).map(|m| m.0).collect::<Vec<_>>();
        assert_eq!(indices, (21..=120).collect::<Vec<_>>());
        let actions = world.query::<&TipsItemAction>().iter(world).map(|a| a.0).collect::<Vec<_>>();
        assert_eq!(format!("{actions:?}"), "[RollbackToHistory(119)]");
        assert_eq!(session.history.len(), 120);
    }
}
