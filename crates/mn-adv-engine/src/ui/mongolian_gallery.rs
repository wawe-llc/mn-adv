//! Traditional-Mongolian appreciation desk. Uses the same paper, connected
//! dialogue ornament and narrow framed navigation as settings/save/glossary.
//! Pagination never changes the unlock registry or loads locked CG textures.
use super::mongolian_tips::{
    StyledButton, back, button, frame, navigation_node, plain, pointer_highlight, rect, vertical,
};
use super::*;

const PAPER: Color = Color::srgb_u8(241, 241, 243);
const INK: Color = Color::srgb_u8(38, 85, 155);
const FAINT: Color = Color::srgb(0.72, 0.77, 0.84);
const CG_PER_PAGE: usize = 6;
pub(super) const MUSIC_PER_PAGE: usize = 5;
const MUSIC: &str = "ᠬᠥᠭᠵᠢᠮ";
const PICTURES: &str = "ᠵᠢᠷᠤᠭ";
const LOCKED: &str = "ᠨᠡᠭᠡᠭᠡᠭᠡᠳᠦᠢ";

#[derive(Resource, Default)]
pub(super) struct GalleryState {
    pub cg_page: usize,
    pub bgm_page: usize,
    pub selected: Option<usize>,
}
#[derive(Component)]
struct NativeCgCard;
#[derive(Component)]
struct NativeTrack;
#[derive(Component)]
struct NativePreview;
#[derive(Component)]
struct InkLabel(&'static str);
#[derive(Resource, Default)]
struct LabelTextures(std::collections::HashMap<&'static str, (Handle<Image>, Vec2)>);

pub(super) fn install(app: &mut App) {
    app.init_resource::<GalleryState>()
        .init_resource::<LabelTextures>()
        .add_systems(Update, sync_labels.after(handle_actions));
}

fn sync_labels(
    mut images: ResMut<Assets<Image>>,
    mut cache: ResMut<LabelTextures>,
    mut labels: Query<(&InkLabel, &mut ImageNode, &mut Node, &mut Visibility)>,
) {
    for (label, mut image, mut node, mut visible) in &mut labels {
        if image.image != Handle::<Image>::default() { continue; }
        if !cache.0.contains_key(label.0) {
            let Some((mut texture, mut size)) = rasterize_mongolian_column(label.0, 19.) else { continue; };
            if size.y > 64. {
                let Some(fitted) = rasterize_mongolian_column(label.0, 19. * 64. / size.y) else { continue; };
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

fn page_range(count: usize, per_page: usize, requested: usize) -> (usize, usize, usize, usize) {
    let pages = count.div_ceil(per_page).max(1);
    let page = requested.min(pages - 1);
    (page, pages, page * per_page, ((page + 1) * per_page).min(count))
}

fn shell(
    commands: &mut Commands,
    assets: &AssetServer,
    mode: GalleryMode,
    unlocked: usize,
    count: usize,
    body: impl FnOnce(&mut ChildSpawnerCommands),
) {
    let other_mode = match mode {
        GalleryMode::Cg => GalleryMode::Bgm,
        GalleryMode::Bgm => GalleryMode::Cg,
    };
    commands.spawn((
        ModalRoot,
        controller::ControllerPromptKind::Gallery,
        controller::ControllerShoulderNav {
            prev: Some(UiAction::GalleryTab(other_mode)),
            next: Some(UiAction::GalleryTab(other_mode)),
        },
        Node {
        position_type: PositionType::Absolute, width: percent(100), height: percent(100),
        align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default()
    }, BackgroundColor(PAPER), GlobalZIndex(50))).with_children(|root| {
        root.spawn((ReferenceStage, reference_stage_node())).with_children(|p| {
            p.spawn((rect(24., 32., 1232., 656.), BackgroundColor(PAPER), Pickable::IGNORE))
                .with_children(|p| frame(p, assets, 1232., 656., 0.5));
            for (x, width, color) in [(176., 1.5, INK), (181., 0.75, FAINT)] {
                p.spawn((rect(x, 112., width, 476.), BackgroundColor(color), Pickable::IGNORE));
            }
            vertical(p, assets, "ᠰᠣᠨᠢᠷᠬᠠᠬᠤ", rect(78., 116., 48., 150.), 32., 150., 38.);
            // Two independent, unnumbered frames, with ink-centred native labels.
            for (i, (target, label)) in [(GalleryMode::Cg, PICTURES), (GalleryMode::Bgm, MUSIC)].into_iter().enumerate() {
                let y = 280. + i as f32 * 118.;
                let mut tab = p.spawn((Button, UiAction::GalleryTab(target), StyledButton,
                    rect(79., y, 48., 100.), BackgroundColor(PAPER), BorderColor::all(INK)));
                if target == mode { tab.insert(DisabledButton); }
                tab.with_children(|p| {
                    frame(p, assets, 48., 100., 0.16);
                    p.spawn((InkLabel(label), ImageNode { image: Handle::default(), color: INK, ..default() },
                        Node::default(), Visibility::Hidden, Pickable::IGNORE));
                    if target == mode {
                        p.spawn((rect(-6., 20., 2., 60.), BackgroundColor(INK), Pickable::IGNORE));
                    }
                    pointer_highlight(p);
                });
            }
            plain(p, assets, format!("{unlocked:02} / {count:02}"), rect(72., 560., 100., 26.), 18., INK);
            body(p);
            back(p, assets, UiAction::CloseModal);
        });
    });
}

fn footer(p: &mut ChildSpawnerCommands, assets: &AssetServer, mode: GalleryMode,
    count: usize, per_page: usize, requested: usize) {
    let (page, pages, start, end) = page_range(count, per_page, requested);
    plain(p, assets, format!("{:02} / {pages:02}", page + 1), rect(214., 619., 150., 24.), 19., INK);
    plain(p, assets, format!("{:03} — {end:03} / {count:03}", if count == 0 { 0 } else { start + 1 }),
        rect(214., 98., 350., 26.), 19., INK);
    button(p, assets, UiAction::NativeGalleryPage(mode, page.saturating_sub(1)),
        navigation_node(986., 608.), "←", page == 0);
    button(p, assets, UiAction::NativeGalleryPage(mode, (page + 1).min(pages - 1)),
        navigation_node(1046., 608.), "→", page + 1 == pages);
}

fn lock(p: &mut ChildSpawnerCommands, x: f32, y: f32) {
    // A code-native, non-interactive lock; no concealed CG texture is requested.
    p.spawn((Node { border: UiRect::all(px(2.)), border_radius: BorderRadius::top(px(12.)),
        ..rect(x + 7., y, 22., 24.) }, BorderColor::all(FAINT), Pickable::IGNORE));
    p.spawn((Node { border: UiRect::all(px(1.5)), ..rect(x, y + 18., 36., 28.) },
        BackgroundColor(PAPER), BorderColor::all(FAINT), Pickable::IGNORE));
    p.spawn((rect(x + 17., y + 28., 2., 9.), BackgroundColor(FAINT), Pickable::IGNORE));
}

pub(super) fn cg(commands: &mut Commands, assets: &AssetServer, library: &GameLibrary,
    session: &Session, requested: usize) {
    let entries = sorted_cg_entries(library);
    let (_, _, start, end) = page_range(entries.len(), CG_PER_PAGE, requested);
    let unlocked = entries.iter().filter(|(id, _, _)| cg_is_unlocked(session, library, id)).count();
    shell(commands, assets, GalleryMode::Cg, unlocked, entries.len(), |p| {
        for (index, (id, path, _)) in entries.iter().enumerate().take(end).skip(start) {
            let at = index - start;
            let available = cg_is_unlocked(session, library, id);
            let mut card = p.spawn((Button, NativeCgCard, StyledButton,
                UiAction::ViewCg(index), Node { border: UiRect::all(px(1.)),
                    ..rect(214. + (at % 3) as f32 * 298., 142. + (at / 3) as f32 * 236., 280., 218.) },
                BackgroundColor(PAPER), BorderColor::all(INK)));
            if !available { card.insert(DisabledButton); }
            card.with_children(|p| {
                plain(p, assets, format!("{:03}", index + 1), rect(13., 8., 60., 24.), 19., INK);
                p.spawn((rect(12., 40., 256., 144.), BackgroundColor(Color::srgb_u8(230, 234, 240)), Pickable::IGNORE))
                    .with_children(|p| {
                        if available {
                            p.spawn((NativePreview, ImageNode::new(assets.load(path.clone()))
                                .with_mode(NodeImageMode::Stretch), rect(0., 0., 256., 144.), Pickable::IGNORE));
                        } else { lock(p, 110., 47.); }
                    });
                // Unlock progress belongs in the sidebar; avoid a second caption
                // under every image or any fake screenshot on a locked slot.
                pointer_highlight(p);
            });
        }
        footer(p, assets, GalleryMode::Cg, entries.len(), CG_PER_PAGE, requested);
    });
}

fn native_name_layout(text: &str, size: f32, height: f32) -> (Vec<String>, &'static [u8], &'static str) {
    let (path, bytes) = if is_legacy_pua_text(text) { (MONGOLIAN_TIPS_FONT, MONGOLIAN_TIPS_FONT_BYTES()) }
        else { (MONGOLIAN_UNICODE_FONT, MONGOLIAN_UI_FONT_BYTES()) };
    let columns = mongolian_tips::attach_closing_marks(mongolian_columns_by_width_for_font(
        text, size, mongolian_column_usable_height(height), usize::MAX, bytes));
    (columns, bytes, path)
}

fn native_name(p: &mut ChildSpawnerCommands, assets: &AssetServer, text: &str, node: Node,
    width: f32, height: f32, size: f32) {
    if is_legacy_pua_text(text) || text.chars().any(|c| ('\u{1820}'..='\u{18af}').contains(&c)) {
        let column_width = 28.;
        let (columns, bytes, path, size) = fitted_name_layout(text, size, width, height, column_width);
        let ink_width = columns.len().max(1) as f32 * column_width;
        p.spawn((node, Pickable::IGNORE)).with_children(|p| {
            p.spawn((rect((width - ink_width) * 0.5, 0., ink_width, height), Pickable::IGNORE)).with_children(|p| {
                spawn_prepared_mongolian_columns(p, &assets.load(path), &columns, size, INK, height, column_width, bytes);
            });
        });
    } else {
        // The Chinese registry also contains original Japanese track names.
        // Preserve those names, set CJK vertically, and do not invent a translation.
        let lines = text.chars().map(|c| c.to_string()).collect::<Vec<_>>().join("\n");
        let fitted = size.min(height / (text.chars().count().max(1) as f32 * 1.35));
        p.spawn((Text::new(lines), TextFont { font: assets.load(FONT), font_size: fitted, ..default() },
            TextColor(INK), TextLayout::new_with_justify(Justify::Center), node, Pickable::IGNORE));
    }
}

fn fitted_name_layout(text: &str, mut size: f32, width: f32, height: f32, column_width: f32)
    -> (Vec<String>, &'static [u8], &'static str, f32)
{
    loop {
        let (columns, bytes, path) = native_name_layout(text, size, height);
        if columns.len() as f32 * column_width <= width || size <= 14. {
            return (columns, bytes, path, size);
        }
        size -= 1.;
    }
}

pub(super) fn music(commands: &mut Commands, assets: &AssetServer, library: &GameLibrary,
    session: &Session, requested: usize, selected: Option<usize>) {
    let tracks = sorted_bgm_tracks(library, session.locale);
    let available = tracks.iter().enumerate().filter_map(|(i, (id, path, _))|
        (!path.is_empty() && bgm_is_unlocked(session, library, id)).then_some(i)).collect::<Vec<_>>();
    let selected = selected.filter(|i| available.contains(i));
    let focus = selected.or_else(|| available.first().copied());
    let (_, _, start, end) = page_range(tracks.len(), MUSIC_PER_PAGE, requested);
    shell(commands, assets, GalleryMode::Bgm, available.len(), tracks.len(), |p| {
        for (index, (_, _, name)) in tracks.iter().enumerate().take(end).skip(start) {
            let unlocked = available.contains(&index);
            let active = selected == Some(index);
            let mut track = p.spawn((Button, NativeTrack, StyledButton, UiAction::PreviewBgm(index),
                rect(214. + (index - start) as f32 * 114., 160., 100., 420.),
                BackgroundColor(PAPER), BorderColor::all(INK)));
            if !unlocked { track.insert(DisabledButton); }
            track.with_children(|p| {
                frame(p, assets, 100., 420., 0.22);
                plain(p, assets, format!("{:02}", index + 1), rect(25., 20., 60., 26.), 20., INK);
                native_name(p, assets, if unlocked { name } else { LOCKED },
                    rect(16., 76., 68., 270.), 68., 270., 22.);
                if active {
                    let mut icon = ImageNode::new(assets.load("assets/ui/icons/play.png"));
                    icon.color = INK;
                    p.spawn((icon, rect(42., 366., 16., 16.), Pickable::IGNORE));
                } else if !unlocked { lock(p, 32., 354.); }
                pointer_highlight(p);
            });
        }
        // Compact, truthful player: no fictional duration/progress or inert icons.
        p.spawn((rect(814., 160., 280., 420.), BackgroundColor(PAPER), Pickable::IGNORE))
            .with_children(|p| {
                frame(p, assets, 280., 420., 0.3);
                p.spawn((ImageNode::new(assets.load("assets/ui/A28.png")), rect(109., 32., 62., 62.), Pickable::IGNORE));
                let name = focus.and_then(|i| tracks.get(i)).map(|(_, _, name)| name.as_str()).unwrap_or(LOCKED);
                native_name(p, assets, name, rect(40., 124., 200., 190.), 200., 190., 25.);
                let slot = focus.and_then(|i| available.iter().position(|v| *v == i));
                let previous = slot.map(|i| available[(i + available.len() - 1) % available.len()]);
                let next = slot.map(|i| available[(i + 1) % available.len()]);
                for (x, icon, flip, index) in [(28., "next.png", true, previous), (116., "play.png", false, focus), (204., "next.png", false, next)] {
                    let mut b = p.spawn((Button, StyledButton,
                        Node { border: UiRect::all(px(1.5)), ..rect(x, 350., 48., 42.) },
                        BackgroundColor(PAPER), BorderColor::all(if index.is_some() { INK } else { FAINT })));
                    if let Some(index) = index { b.insert(UiAction::PreviewBgm(index)); }
                    else { b.insert(DisabledButton); }
                    b.with_children(|p| {
                        let mut image = ImageNode::new(assets.load(format!("assets/ui/icons/{icon}")));
                        image.color = if index.is_some() { INK } else { FAINT };
                        image.flip_x = flip;
                        p.spawn((image, rect(14., 11., 20., 20.), Pickable::IGNORE));
                        pointer_highlight(p);
                    });
                }
            });
        footer(p, assets, GalleryMode::Bgm, tracks.len(), MUSIC_PER_PAGE, requested);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pages_are_clamped_and_keep_original_registry_indices() {
        assert_eq!(page_range(64, CG_PER_PAGE, 0), (0, 11, 0, 6));
        assert_eq!(page_range(64, CG_PER_PAGE, usize::MAX), (10, 11, 60, 64));
        assert_eq!(page_range(23, MUSIC_PER_PAGE, 4), (4, 5, 20, 23));
        assert_eq!(page_range(0, CG_PER_PAGE, 8), (0, 1, 0, 0));
    }
    #[test]
    fn frames_and_thumbnails_fit_the_shared_stage() {
        assert!(214. + 2. * 298. + 280. < 1140.);
        assert!(142. + 236. + 218. < 608.);
        assert!((256_f32 / 144. - 16. / 9.).abs() < 0.001);
        assert!(214. + 4. * 114. + 100. < 814.);
        assert!(814. + 280. < 1140.);
    }
}
