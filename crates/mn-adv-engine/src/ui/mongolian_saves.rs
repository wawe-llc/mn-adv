//! Traditional-Mongolian save desk: the ordinary menu's 3x3 previews and
//! timestamps, with vertical native captions and the shared dialogue paper.
use super::mongolian_tips::{
    StyledButton, back, button, frame, navigation_node, plain, pointer_highlight, rect, vertical,
};
use super::*;

const PAPER: Color = Color::srgb_u8(241, 241, 243);
const INK: Color = Color::srgb_u8(38, 85, 155);
const FAINT: Color = Color::srgb(0.72, 0.77, 0.84);
const X: f32 = 214.;
const Y: f32 = 142.;
const W: f32 = 280.;
const H: f32 = 138.;
const GAP_X: f32 = 18.;
const GAP_Y: f32 = 14.;

#[derive(Component)]
pub(super) struct SaveCard;
#[derive(Component)]
struct ScenePreview;

fn title(mode: SaveLoadMode) -> &'static str {
    match mode {
        SaveLoadMode::Save => MN_UI_SAVE,
        SaveLoadMode::Load | SaveLoadMode::QuickLoad => MN_UI_LOAD,
    }
}

fn slot_key(mode: SaveLoadMode, slot: usize) -> String {
    if mode == SaveLoadMode::QuickLoad {
        quick_save_key(slot)
    } else {
        format!("slot{slot}")
    }
}

fn timestamp(saved: Option<&Session>) -> String {
    saved
        .map(|s| s.save_date_time.chars().take(19).collect())
        .filter(|s: &String| !s.is_empty())
        .unwrap_or_else(|| "—".into())
}

/// Use only complete words that fit the small preview. A save-card excerpt is
/// optional; unlike the reader, it must never turn into tiny lettering.
fn excerpt(source: &str, bytes: &[u8]) -> Vec<String> {
    mongolian_columns_by_width_for_font(source, 16., 88., usize::MAX, bytes)
        .into_iter()
        .take(2)
        .take_while(|s| {
            mongolian_text_ink_metrics(s, 16., bytes).is_some_and(|m| m.ink_length_px <= 88.)
        })
        .collect()
}

fn caption(p: &mut ChildSpawnerCommands, assets: &AssetServer, saved: Option<&Session>) {
    let Some(saved) = saved else {
        vertical(
            p,
            assets,
            MN_UI_EMPTY,
            rect(207., 37., 44., 90.),
            20.,
            90.,
            28.,
        );
        return;
    };
    let text = saved
        .speaker
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(saved.text.as_str());
    let is_native =
        is_legacy_pua_text(text) || text.chars().any(|c| ('\u{1820}'..='\u{18af}').contains(&c));
    if is_native {
        let (path, bytes) = if is_legacy_pua_text(text) {
            (MONGOLIAN_DIALOGUE_FONT, MONGOLIAN_DIALOGUE_FONT_BYTES())
        } else {
            (MONGOLIAN_UNICODE_FONT, MONGOLIAN_UI_FONT_BYTES())
        };
        let preview = excerpt(text, bytes);
        if !preview.is_empty() {
            p.spawn((rect(198., 37., 64., 90.), Pickable::IGNORE))
                .with_children(|p| {
                    spawn_prepared_mongolian_columns(
                        p,
                        &assets.load(path),
                        &preview,
                        16.,
                        INK,
                        90.,
                        25.,
                        bytes,
                    );
                });
            return;
        }
    } else if !text.trim().is_empty() {
        p.spawn((
            Text::new(text.chars().take(30).collect::<String>()),
            TextFont {
                font: assets.load(ui_font(saved.locale)),
                font_size: 13.,
                ..default()
            },
            TextColor(INK),
            Node {
                overflow: Overflow::clip(),
                ..rect(198., 39., 66., 84.)
            },
            Pickable::IGNORE,
        ));
        return;
    }
    vertical(
        p,
        assets,
        MN_UI_SAVED,
        rect(207., 37., 44., 90.),
        18.,
        90.,
        28.,
    );
}

pub(super) fn card(
    p: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    slot: usize,
    saved: Option<&Session>,
    mode: SaveLoadMode,
    action: UiAction,
    x: f32,
    y: f32,
) {
    let mut c = p.spawn((
        Button,
        action,
        SaveCard,
        StyledButton,
        Node {
            border: UiRect::all(px(1.)),
            ..rect(x, y, W, H)
        },
        BackgroundColor(PAPER),
        BorderColor::all(INK),
    ));
    if mode != SaveLoadMode::Save && saved.is_none() {
        c.insert(DisabledButton);
    }
    c.with_children(|p| {
        plain(
            p,
            assets,
            format!("{slot:02}"),
            rect(12., 6., 35., 23.),
            19.,
            INK,
        );
        plain(
            p,
            assets,
            timestamp(saved),
            rect(57., 10., 205., 17.),
            12.,
            INK,
        );
        p.spawn((
            rect(12., 31., 252., 1.),
            BackgroundColor(FAINT),
            Pickable::IGNORE,
        ));
        // Same scene-background preview as the ordinary save screen; never
        // stretch a 16:9 scene into the square decorative choice frame.
        let thumb = saved.and_then(|s| s.background.as_deref());
        p.spawn((
            Node {
                border: UiRect::all(px(1.)),
                overflow: Overflow::clip(),
                ..rect(12., 38., 160., 90.)
            },
            BackgroundColor(Color::srgb_u8(228, 232, 238)),
            BorderColor::all(FAINT),
            Pickable::IGNORE,
        ))
        .with_children(|p| {
            if let Some(path) = thumb {
                p.spawn((
                    ScenePreview,
                    ImageNode::new(assets.load(path.to_owned())).with_mode(NodeImageMode::Stretch),
                    rect(0., 0., 158., 88.),
                    Pickable::IGNORE,
                ));
            } else {
                // A restrained empty placeholder, not a repeated fake save.
                p.spawn((
                    rect(66., 44., 26., 1.),
                    BackgroundColor(FAINT),
                    Pickable::IGNORE,
                ));
                p.spawn((
                    rect(79., 31., 1., 26.),
                    BackgroundColor(FAINT),
                    Pickable::IGNORE,
                ));
            }
        });
        caption(p, assets, saved);
        pointer_highlight(p);
    });
}

pub(super) fn spawn(
    commands: &mut Commands,
    assets: &AssetServer,
    mode: SaveLoadMode,
    page: usize,
    store: &SaveStore,
) {
    let count = if mode == SaveLoadMode::QuickLoad {
        QUICK_SAVE_SLOT_COUNT
    } else {
        SAVELOAD_SLOT_COUNT
    };
    let pages = count.div_ceil(SAVELOAD_ITEMS_PER_PAGE);
    let page = page.min(pages - 1);
    commands
        .spawn((
            ModalRoot,
            controller::ControllerPromptKind::SaveLoad,
            controller::ControllerShoulderNav {
                prev: (page > 0).then(|| UiAction::SaveLoadPage(mode, page - 1)),
                next: (page + 1 < pages).then(|| UiAction::SaveLoadPage(mode, page + 1)),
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
                        title(mode),
                        rect(78., 130., 42., 220.),
                        34.,
                        220.,
                        38.,
                    );
                    plain(
                        p,
                        assets,
                        format!(
                            "{:02} — {:02} / {:02}",
                            page * 9 + 1,
                            ((page + 1) * 9).min(count),
                            count
                        ),
                        rect(X, 98., 350., 26.),
                        19.,
                        INK,
                    );
                    // Keep normal load / rolling quick-load navigation available.
                    if mode != SaveLoadMode::Save {
                        for (index, (tab, label)) in [
                            (SaveLoadMode::Load, "01 — 99"),
                            (SaveLoadMode::QuickLoad, "Q 01 — 18"),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            let action = if tab == SaveLoadMode::Load {
                                UiAction::LoadMenu
                            } else {
                                UiAction::QuickLoadMenu
                            };
                            let x = 770. + index as f32 * 165.;
                            button(
                                p,
                                assets,
                                action,
                                Node {
                                    width: px(150.),
                                    ..navigation_node(x, 89.)
                                },
                                label,
                                tab == mode,
                            );
                            if tab == mode {
                                p.spawn((
                                    rect(x, 134., 150., 2.),
                                    BackgroundColor(INK),
                                    Pickable::IGNORE,
                                ));
                            }
                        }
                    }
                    for offset in 0..9 {
                        let slot = page * 9 + offset + 1;
                        if slot > count {
                            break;
                        }
                        let saved = store.load(&slot_key(mode, slot)).ok();
                        let action = match mode {
                            SaveLoadMode::Save => UiAction::Save(slot),
                            SaveLoadMode::Load => UiAction::Load(slot),
                            SaveLoadMode::QuickLoad => UiAction::QuickLoadSlot(slot),
                        };
                        card(
                            p,
                            assets,
                            slot,
                            saved.as_ref(),
                            mode,
                            action,
                            X + (offset % 3) as f32 * (W + GAP_X),
                            Y + (offset / 3) as f32 * (H + GAP_Y),
                        );
                    }
                    plain(
                        p,
                        assets,
                        format!("{:02} / {:02}", page + 1, pages),
                        rect(X, 619., 150., 24.),
                        19.,
                        INK,
                    );
                    button(
                        p,
                        assets,
                        UiAction::SaveLoadPage(mode, page.saturating_sub(1)),
                        navigation_node(986., 608.),
                        "←",
                        page == 0,
                    );
                    button(
                        p,
                        assets,
                        UiAction::SaveLoadPage(mode, (page + 1).min(pages - 1)),
                        navigation_node(1046., 608.),
                        "→",
                        page + 1 == pages,
                    );
                    back(p, assets, UiAction::CloseModal);
                });
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cards_reuse_real_save_metadata_without_modifying_or_duplicating_it() {
        let mut saved = Session::new(Locale::Mongolian, "stage3");
        saved.save_date_time = "2026-10-28 19:24:30".into();
        saved.background = Some("assets/backgrounds/test.webp".into());
        assert_eq!(timestamp(Some(&saved)), "2026-10-28 19:24:30");
        assert_eq!(timestamp(None), "—");
        assert_eq!(slot_key(SaveLoadMode::QuickLoad, 1), "quick");
        assert_eq!(slot_key(SaveLoadMode::QuickLoad, 18), "quick18");
        assert_eq!(slot_key(SaveLoadMode::Save, 99), "slot99");
        assert!(Y + 3. * H + 2. * GAP_Y < 608.);
        assert!(X + 3. * W + 2. * GAP_X < 1140.);
        assert!((160_f32 / 90. - 16. / 9.).abs() < 0.01);
    }
    #[test]
    fn excerpts_keep_complete_words_and_never_shrink_long_runs_to_tiny_print() {
        let source = "ᠪᠠᠲᠤ ᠰᠠᠢᠨ";
        let preview = excerpt(source, MONGOLIAN_UI_FONT_BYTES());
        for col in &preview {
            assert!(
                mongolian_text_ink_metrics(col, 16., MONGOLIAN_UI_FONT_BYTES())
                    .unwrap()
                    .ink_length_px
                    <= 88.
            );
        }
        assert!(excerpt(&"ᠮ".repeat(100), MONGOLIAN_UI_FONT_BYTES()).is_empty());
    }

    #[test]
    fn empty_loads_are_disabled_but_empty_saves_work_and_real_previews_are_used() {
        for mode in [SaveLoadMode::Save, SaveLoadMode::Load] {
            for occupied in [false, true] {
                let mut app = App::new();
                app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
                    .init_asset::<Font>()
                    .init_asset::<Image>();
                let assets = app.world().resource::<AssetServer>().clone();
                let mut saved = Session::new(Locale::Mongolian, "Stage1");
                saved.background = Some("Assets/scene-preview-qa.png".into());
                saved.save_date_time = "2026-10-28 20:01:02".into();
                app.world_mut()
                    .commands()
                    .spawn(Node::default())
                    .with_children(|p| {
                        card(
                            p,
                            &assets,
                            1,
                            occupied.then_some(&saved),
                            mode,
                            UiAction::Save(1),
                            X,
                            Y,
                        );
                    });
                app.world_mut().flush();
                let world = app.world_mut();
                let disabled = world
                    .query_filtered::<Entity, (With<SaveCard>, With<DisabledButton>)>()
                    .iter(world)
                    .count();
                assert_eq!(
                    disabled,
                    usize::from(mode == SaveLoadMode::Load && !occupied)
                );
                let previews: Vec<_> = world
                    .query_filtered::<&ImageNode, With<ScenePreview>>()
                    .iter(world)
                    .collect();
                assert_eq!(previews.len(), usize::from(occupied));
                if occupied {
                    assert_eq!(
                        previews[0].image,
                        assets.load::<Image>("Assets/scene-preview-qa.png")
                    );
                    assert!(
                        world
                            .query::<&Text>()
                            .iter(world)
                            .any(|t| t.0 == saved.save_date_time)
                    );
                }
            }
        }
    }
}
