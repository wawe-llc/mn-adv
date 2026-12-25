//! Compact Mongolian confirmation, sharing the dialogue/menu ornament.
//! Changes presentation only: original copy, safe Cancel default, actions and
//! overwrite/return destinations are retained.
use super::mongolian_tips::{StyledButton, frame, pointer_highlight, rect};
use super::*;

const PAPER: Color = Color::srgb_u8(241, 241, 243);
const INK: Color = Color::srgb_u8(38, 85, 155);
const YES: &str = "ᠲᠡᠢᠢᠮᠦ";
const NO: &str = "ᠦᠭᠡᠢ";
const WIDTH: f32 = 400.;
const HEIGHT: f32 = 368.;

#[derive(Component)]
struct InkLabel {
    source: &'static str,
    size: f32,
    area: Vec2,
}
type TextureColumns = Vec<(Handle<Image>, Vec2)>;
#[derive(Resource, Default)]
struct LabelTextures(std::collections::HashMap<(&'static str, u32, u32, u32), TextureColumns>);

pub(super) fn install(app: &mut App) {
    app.init_resource::<LabelTextures>()
        .add_systems(Update, prepare_labels.after(handle_actions));
}

fn label_columns(source: &str, preferred: f32, area: Vec2) -> (Vec<String>, f32) {
    let mut size = preferred;
    loop {
        let columns = mongolian_columns_by_width_for_font(source, size,
            mongolian_column_usable_height(area.y), usize::MAX, MONGOLIAN_UI_FONT_BYTES());
        let fits = columns.len() as f32 * (size + 4.) <= area.x && columns.iter().all(|col|
            mongolian_text_ink_metrics(col, size, MONGOLIAN_UI_FONT_BYTES())
                .is_some_and(|m| m.ink_length_px + 4. <= area.y));
        if fits || size <= 16. { return (columns, size); }
        size -= 0.5;
    }
}

fn prepare_labels(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut cache: ResMut<LabelTextures>,
    labels: Query<(Entity, &InkLabel), Added<InkLabel>>,
) {
    for (entity, label) in &labels {
        let key = (label.source, label.size.to_bits(), label.area.x.to_bits(), label.area.y.to_bits());
        let prepared = cache.0.entry(key).or_insert_with(|| {
            let (columns, size) = label_columns(label.source, label.size, label.area);
            columns.iter().filter_map(|col| rasterize_mongolian_column(col, size))
                .map(|(image, size)| (images.add(image), size)).collect()
        });
        let gap = if prepared.len() > 1 { 12. } else { 0. };
        let total_width = prepared.iter().map(|(_, size)| size.x).sum::<f32>()
            + gap * prepared.len().saturating_sub(1) as f32;
        let tallest = prepared.iter().map(|(_, size)| size.y).fold(0., f32::max);
        let mut x = (label.area.x - total_width) * 0.5;
        let y = (label.area.y - tallest) * 0.5;
        commands.entity(entity).with_children(|p| {
            for (image, size) in prepared.iter() {
                p.spawn((ImageNode { color: INK, ..ImageNode::new(image.clone()) },
                    rect(x, y, size.x, size.y), Pickable::IGNORE));
                x += size.x + gap;
            }
        });
    }
}

/// Shared measured native caption for the compact confirmation/pause frames.
pub(super) fn centered_label(p: &mut ChildSpawnerCommands, source: &'static str,
    node: Node, area: Vec2, size: f32) {
    p.spawn((InkLabel { source, size, area }, node, Pickable::IGNORE));
}

pub(super) fn spawn(commands: &mut Commands, assets: &AssetServer,
    action: ConfirmationAction, return_to: ConfirmationReturn) {
    commands.spawn((ModalRoot, controller::ControllerPromptKind::Confirmation, Node {
        position_type: PositionType::Absolute, width: percent(100), height: percent(100),
        align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default()
    }, BackgroundColor(Color::srgba(0.04, 0.08, 0.15, 0.38)), GlobalZIndex(999)))
        .with_children(|root| {
            root.spawn((ReferenceStage, reference_stage_node())).with_children(|stage| {
                stage.spawn((rect((1280. - WIDTH) * 0.5, (720. - HEIGHT) * 0.5, WIDTH, HEIGHT),
                    BackgroundColor(PAPER))).with_children(|panel| {
                    frame(panel, assets, WIDTH, HEIGHT, 0.32);
                    panel.spawn((InkLabel {
                        source: confirmation_message(Locale::Mongolian, action),
                        size: 26., area: Vec2::new(304., 176.),
                    }, rect(48., 34., 304., 176.), Pickable::IGNORE));
                    // Both options use exactly the same 48x100 frame as Back
                    // and the reviewed settings/gallery navigation buttons.
                    for (x, source, target) in [
                        (136., YES, UiAction::Confirm(action)),
                        (216., NO, UiAction::CancelConfirmation(return_to)),
                    ] {
                        panel.spawn((Button, ConfirmationButton, StyledButton, target,
                            rect(x, 234., 48., 100.), BackgroundColor(PAPER), BorderColor::all(INK)))
                            .with_children(|button| {
                                frame(button, assets, 48., 100., 0.16);
                                button.spawn((InkLabel { source, size: 19., area: Vec2::new(32., 64.) },
                                    rect(8., 18., 32., 64.), Pickable::IGNORE));
                                pointer_highlight(button);
                            });
                    }
                });
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn horizontal_pause_captions_keep_all_words_at_readable_sizes() {
        for (token, _) in PAUSE_ACTIONS {
            let source = pause_label(Locale::Mongolian, token);
            let (columns, size) = label_columns(source, 22., Vec2::new(64., 184.));
            assert!(size >= 20., "pause label too small: {token}");
            assert!(columns.len() <= 2);
            assert_eq!(columns.join(" ").split_whitespace().collect::<Vec<_>>(), source.split_whitespace().collect::<Vec<_>>());
        }
    }
    #[test]
    fn original_questions_and_options_fit_without_cutting_their_glyphs() {
        for action in [ConfirmationAction::ToTitle, ConfirmationAction::OverwriteSave { slot: 99, page: 10 }, ConfirmationAction::OpenStoreUrl] {
            let source = confirmation_message(Locale::Mongolian, action);
            let (columns, size) = label_columns(source, 26., Vec2::new(304., 176.));
            assert!(size >= 24.);
            assert!(columns.len() <= 4);
            assert_eq!(columns.join(" ").split_whitespace().collect::<Vec<_>>(), source.split_whitespace().collect::<Vec<_>>());
            for col in columns {
                assert!(mongolian_text_ink_metrics(&col, size, MONGOLIAN_UI_FONT_BYTES()).unwrap().ink_length_px + 4. <= 176.);
            }
        }
        for source in [YES, NO] {
            let (columns, size) = label_columns(source, 19., Vec2::new(32., 64.));
            assert_eq!(columns, [source]);
            assert!(size >= 16.);
            let (_, ink) = rasterize_mongolian_column(source, size).unwrap();
            assert!(ink.x <= 32. && ink.y <= 64.);
        }
    }
}
