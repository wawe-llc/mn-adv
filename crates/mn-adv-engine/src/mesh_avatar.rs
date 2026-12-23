//! Native mesh actors are rendered into transparent textures, then composed by
//! the existing UI actor nodes. This preserves camera movement, fades, tint,
//! flipping, dialogue occlusion and save/rollback behavior without a second
//! competing stage renderer. No avatar data is added to save files.
use crate::{
    AppState,
    model::{GameLibrary, Session},
    ui::{ActorImage, GamePresentation},
};
use bevy::{
    camera::{RenderTarget, visibility::RenderLayers},
    prelude::*,
    render::render_resource::TextureFormat,
};
use bevy_mesh_avatar::{
    AvatarMaterial, AvatarProject, MeshAvatar, MeshAvatarPlugin, MeshAvatarSystems, Parameters,
};
use serde::Deserialize;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Arc,
};

const FIRST_LAYER: usize = 32;
const MAX_ACTORS: usize = 8;
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct GameMeshSystems;

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Config {
    #[serde(default)]
    actors: HashMap<String, Binding>,
    #[serde(default)]
    baked: HashMap<String, PathBuf>,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Binding {
    project: PathBuf,
    /// Only listed appearances are replaced. Unlisted expressions keep their art.
    appearances: HashMap<String, Parameters>,
}
struct LoadedBinding {
    project: Arc<AvatarProject>,
    appearances: HashMap<String, Parameters>,
}
#[derive(Resource, Default)]
struct Registry(HashMap<String, LoadedBinding>);
#[derive(Component)]
struct LiveActor {
    owner: Entity,
    camera: Entity,
    slot: usize,
    target: Handle<Image>,
    appearance: String,
}

pub(crate) struct GameMeshAvatarPlugin;
impl Plugin for GameMeshAvatarPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MeshAvatarPlugin)
            .add_plugins(crate::baked_actors::BakedActorsPlugin)
            .init_resource::<Registry>()
            .add_systems(Startup, load_registry)
            .add_systems(
                Update,
                (reconcile, drive_dialogue)
                    .chain()
                    .in_set(GameMeshSystems)
                    .after(GamePresentation)
                    .before(MeshAvatarSystems),
            )
            .add_systems(OnExit(AppState::Playing), clear_live_actors);
    }
}

fn read_config(path: &Path) -> Result<Config, String> {
    #[cfg(feature="packed-assets")]
    let text = String::from_utf8(mn_adv_asset_pack::read(path).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    #[cfg(not(feature="packed-assets"))]
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut config: Config = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    for binding in config.actors.values_mut() {
        if binding.project.is_relative() {
            binding.project = path
                .parent()
                .unwrap_or(Path::new("."))
                .join(&binding.project);
        }
        if binding.appearances.is_empty() {
            return Err("appearances must explicitly list supported poses".into());
        }
    }
    for baked in config.baked.values_mut() {
        if baked.is_relative() {
            *baked = path.parent().unwrap_or(Path::new(".")).join(&*baked);
        }
    }
    Ok(config)
}

fn should_register_baked(manifest: &bevy_mesh_avatar::baked::BakedManifest) -> bool {
    // Match tools/stage_native_baked_avatars.py: skip 1-frame static snapshots
    // so updated Assets/char artwork (e.g. guanggao/yan_card.png and
    // guanggao/xiongzhen_card.png) is never masked locally.
    manifest.frames > 1
}

fn load_registry(
    mut registry: ResMut<Registry>,
    mut baked: ResMut<crate::baked_actors::BakedRegistry>,
) {
    if std::env::var_os("MN_ADV_DISABLE_MESH_AVATARS").is_some() {
        return;
    }
    let root = PathBuf::from(crate::asset_root()).join("Assets/MeshAvatars");
    let local = root.join("actors.local.json");
    let path = std::env::var_os("MN_ADV_MESH_AVATARS")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            if resource_exists(&local) {
                local
            } else {
                root.join("actors.json")
            }
        });
    if !resource_exists(&path) {
        return;
    }
    let config = match read_config(&path) {
        Ok(c) => c,
        Err(e) => {
            warn!(
                "Mesh avatars: invalid config {}: {e}; keeping static portraits",
                path.display()
            );
            return;
        }
    };
    let mut cache = HashMap::<PathBuf, Arc<AvatarProject>>::new();
    for (key, path) in config.baked {
        match bevy_mesh_avatar::baked::BakedManifest::read(&path) {
            Ok(manifest) if !should_register_baked(&manifest) => {
                // Intentionally skipped; use the current static artwork in Assets/char.
            }
            Ok(_) => {
                baked.0.insert(key.to_ascii_lowercase(), path);
            }
            Err(e) => warn!("Invalid baked avatar {key}: {e}; using fallback"),
        }
    }
    for (actor, binding) in config.actors {
        let project = if let Some(p) = cache.get(&binding.project) {
            p.clone()
        } else {
            match AvatarProject::load(&binding.project) {
                Ok(p) => {
                    let p = Arc::new(p);
                    cache.insert(binding.project.clone(), p.clone());
                    p
                }
                Err(e) => {
                    warn!("Mesh avatar {actor}: {e}; keeping static portraits");
                    continue;
                }
            }
        };
        info!(
            "Mesh avatar loaded: {actor} ({} supported appearances)",
            binding.appearances.len()
        );
        registry.0.insert(
            actor.to_ascii_lowercase(),
            LoadedBinding {
                project,
                appearances: binding
                    .appearances
                    .into_iter()
                    .map(|(k, v)| (k.to_ascii_lowercase(), v))
                    .collect(),
            },
        );
    }
}

fn resource_exists(path:&Path)->bool {
    #[cfg(feature="packed-assets")]
    {mn_adv_asset_pack::exists(path)}
    #[cfg(not(feature="packed-assets"))]
    {path.is_file()}
}

fn reconcile(
    mut commands: Commands,
    prefs: Res<crate::save::Preferences>,
    state: Res<State<AppState>>,
    registry: Res<Registry>,
    baked: Res<crate::baked_actors::BakedRegistry>,
    library: Res<GameLibrary>,
    assets: Res<AssetServer>,
    mut actors: Query<(Entity, &ActorImage, &mut ImageNode)>,
    mut live: Query<(Entity, &mut LiveActor, &mut MeshAvatar)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<AvatarMaterial>>,
) {
    if *state.get() != AppState::Playing {
        return;
    }
    let mut slots = [false; MAX_ACTORS];
    let mut owners = HashMap::new();
    for (entity, actor, _) in &mut live {
        // Retiring slots remain reserved until the next frame; never let two
        // cameras see each other's meshes during deferred despawning.
        slots[actor.slot] = true;
        owners.insert(actor.owner, entity);
        if actors.get(actor.owner).is_err() {
            commands.entity(entity).despawn();
            commands.entity(actor.camera).despawn();
        }
    }
    for (owner, actor, mut image) in &mut actors {
        let has_bake = baked.resolve(&library, &actor.id, &actor.appearance).is_some();
        let binding = if has_bake || !prefs.live2d_enabled {
            None
        } else {
            registry.0.get(&actor.id.to_ascii_lowercase())
        };
        let params =
            binding.and_then(|b| b.appearances.get(&actor.appearance.to_ascii_lowercase()));
        if let Some(&entity) = owners.get(&owner) {
            let (_, mut live_actor, mut avatar) = live.get_mut(entity).unwrap();
            if let Some(params) = params {
                if live_actor.appearance != actor.appearance {
                    avatar.parameters = *params;
                    avatar.stop_lip_sync();
                    live_actor.appearance = actor.appearance.clone();
                }
                // sync_visuals may have assigned the static texture on a pose
                // change; keep its tint/flip/fade, replace only the texture.
                image.image = live_actor.target.clone();
            } else {
                if let Some(path) = library.character_pose(&actor.id, &actor.appearance) {
                    image.image = assets.load(path.to_owned());
                }
                commands.entity(entity).despawn();
                commands.entity(live_actor.camera).despawn();
            }
            continue;
        }
        let (Some(binding), Some(params)) = (binding, params) else {
            continue;
        };
        let Some(slot) = slots.iter().position(|used| !used) else {
            continue;
        };
        slots[slot] = true;
        let rig = &binding.project.rig;
        let w = rig.image.width as u32;
        let h = rig.image.height as u32;
        // Limit offscreen fill/memory, retain aspect. Ordinary game portraits
        // occupy ~540x576 reference pixels; 1080px is sufficient for 1080p UI.
        let scale = (1080. / h.max(w) as f32).min(1.);
        let target = images.add(Image::new_target_texture(
            ((w as f32 * scale).round() as u32).max(1),
            ((h as f32 * scale).round() as u32).max(1),
            TextureFormat::Rgba8UnormSrgb,
            None,
        ));
        let layer = RenderLayers::layer(FIRST_LAYER + slot);
        let camera = commands
            .spawn((
                Camera2d,
                Camera {
                    order: -10 - slot as isize,
                    clear_color: ClearColorConfig::Custom(Color::NONE),
                    ..default()
                },
                RenderTarget::Image(target.clone().into()),
                Msaa::Off,
                layer.clone(),
            ))
            .id();
        let entity = binding.project.spawn(
            &mut commands,
            &mut meshes,
            &mut images,
            &mut materials,
            Transform::from_xyz(0., -(h as f32) * scale * 0.5, 0.).with_scale(Vec3::splat(scale)),
        );
        commands.entity(entity).insert(LiveActor {
            owner,
            camera,
            slot,
            target: target.clone(),
            appearance: actor.appearance.clone(),
        });
        let params = *params;
        commands.queue(move |world: &mut World| {
            world.get_mut::<MeshAvatar>(entity).unwrap().parameters = params;
            // RenderLayers is not inherited, so assign every mesh child.
            let children: Vec<_> = world.get::<Children>(entity).unwrap().iter().collect();
            world.entity_mut(entity).insert(layer.clone());
            for child in children {
                world.entity_mut(child).insert(layer.clone());
            }
        });
        image.image = target;
        info!("Mesh avatar attached: {}/{}", actor.id, actor.appearance);
    }
}

pub(crate) fn is_speaking(
    actor: &str,
    session: &Session,
    library: &GameLibrary,
    revealing: bool,
    modal: bool,
) -> bool {
    revealing
        && !modal
        && !session.finished
        && session.choices.is_empty()
        && session.speaker.as_deref().is_some_and(|speaker| {
            let name = library.speaker_name(session.locale, actor);
            speaker == name || speaker == crate::traditional::convert(&name)
        })
}

fn drive_dialogue(
    actors: Query<&ActorImage>,
    mut live: Query<(&LiveActor, &mut MeshAvatar)>,
) {
    for (live_actor, mut avatar) in &mut live {
        let Ok(_actor) = actors.get(live_actor.owner) else {
            continue;
        };
        // Match the baked/browser policy even in explicitly enabled live-rig previews.
        // Only facial mouth drivers are stopped: idle/breath/eye/physics stay intact.
        avatar.stop_lip_sync();
        avatar.parameters.mouth_open = 0.;
        avatar.parameters.mouth_form = 0.;
    }
}

fn clear_live_actors(mut commands: Commands, live: Query<(Entity, &LiveActor)>) {
    for (entity, actor) in &live {
        commands.entity(entity).despawn();
        commands.entity(actor.camera).despawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Locale;
    #[test]
    fn explicit_appearance_mapping_prevents_overriding_other_expressions() {
        let config: Config = serde_json::from_str(
            r#"{"actors":{"du":{"project":"demo","appearances":{"yhappy":{}}}}}"#,
        )
        .unwrap();
        assert!(config.actors["du"].appearances.contains_key("yhappy"));
        assert!(!config.actors["du"].appearances.contains_key("yangry"));
        assert!(serde_json::from_str::<Config>(r#"{"actors":{"du":{"project":"demo"}}}"#).is_err());
    }
    #[test]
    fn dialogue_mouth_only_moves_for_current_speaker_while_revealing() {
        let library = GameLibrary::default();
        for locale in [
            Locale::Chinese,
            Locale::Japanese,
            Locale::Mongolian,
            Locale::MongolianCyrillic,
            Locale::TraditionalChinese,
        ] {
            let mut session = Session::new(locale, "Stage1");
            session.speaker = Some(library.speaker_name(locale, "du"));
            assert!(is_speaking("du", &session, &library, true, false));
            assert!(!is_speaking("tana", &session, &library, true, false));
            assert!(!is_speaking("du", &session, &library, false, false));
            assert!(!is_speaking("du", &session, &library, true, true));
            session.finished = true;
            assert!(!is_speaking("du", &session, &library, true, false));
        }
    }
    #[test]
    fn locate_authored_du_scene_for_rendered_smoke_test() {
        let library = GameLibrary::default();
        let mut session = Session::new(Locale::Chinese, "stage3");
        session.advance(&library);
        for count in 0..3000 {
            if session
                .actors
                .iter()
                .any(|a| a.id == "du" && a.appearance == "yhappy")
                && session.speaker == Some(library.speaker_name(session.locale, "du"))
            {
                println!("Mesh smoke: MN_ADV_START_SCRIPT=stage3 MN_ADV_SMOKE_ADVANCES={count}");
                return;
            }
            session.wait_remaining = 0.;
            if session.choices.is_empty() {
                session.advance(&library);
            } else {
                session.choose(0, &library);
            }
            if session.finished {
                break;
            }
        }
        panic!("Authored du/yhappy speaking scene was not reached");
    }
    #[test]
    fn static_single_frame_baked_manifest_is_not_registered() {
        let make = |frames| bevy_mesh_avatar::baked::BakedManifest {
            version: 1,
            frame_width: 64,
            frame_height: 64,
            columns: 1,
            rows: 1,
            fps: 12.0,
            frames,
            clips: std::collections::BTreeMap::new(),
        };
        assert!(!should_register_baked(&make(0)));
        assert!(!should_register_baked(&make(1)));
        assert!(should_register_baked(&make(2)));
    }
}
