//! One horizontal row of the original six pause actions, with vertical native
//! captions and the same connected ornament/backdrop as the confirmation UI.
use super::mongolian_confirmation::centered_label;
use super::mongolian_tips::{StyledButton, frame, pointer_highlight, rect};
use super::*;

const PAPER: Color = Color::srgb_u8(241, 241, 243);
const INK: Color = Color::srgb_u8(38, 85, 155);

pub(super) fn spawn(commands: &mut Commands, assets: &AssetServer) {
    commands.spawn((ModalRoot, controller::ControllerPromptKind::Pause, Node {
        position_type: PositionType::Absolute, width: percent(100), height: percent(100),
        align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default()
    }, BackgroundColor(Color::srgba(0.04, 0.08, 0.15, 0.38)), GlobalZIndex(50)))
        .with_children(|root| {
            root.spawn((ReferenceStage, reference_stage_node())).with_children(|stage| {
                stage.spawn((rect(288., 200., 704., 320.), BackgroundColor(PAPER)))
                    .with_children(|p| {
                        frame(p, assets, 704., 320., 0.38);
                        for (index, (token, action)) in PAUSE_ACTIONS.into_iter().enumerate() {
                            p.spawn((Button, StyledButton, action,
                                rect(50. + index as f32 * 104., 40., 84., 240.),
                                BackgroundColor(PAPER), BorderColor::all(INK)))
                                .with_children(|p| {
                                    frame(p, assets, 84., 240., 0.22);
                                    centered_label(p, pause_label(Locale::Mongolian, token),
                                        rect(10., 28., 64., 184.), Vec2::new(64., 184.), 22.);
                                    pointer_highlight(p);
                                });
                        }
                    });
            });
        });
}
