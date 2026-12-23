//! Baked avatars do no mesh/physics work and create no offscreen cameras.
//! Decode only active expressions on IO threads. Static art remains visible
//! until all pages are ready; despawning releases texture handles normally.
use crate::{
    AppState,
    model::{GameLibrary, Session},
    ui::{ActorImage, GamePresentation, ModalRoot, TextReveal},
};
use bevy::{
    prelude::*,
    tasks::{IoTaskPool, Task, futures_lite::future},
};
use bevy_mesh_avatar::baked::{BakedImages, BakedManifest};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

#[derive(Resource, Default)]
pub(crate) struct BakedRegistry(pub HashMap<String, PathBuf>);
impl BakedRegistry {
    pub(crate) fn resolve(&self, library: &GameLibrary, actor: &str, pose: &str) -> Option<&PathBuf> {
        if let Some(path) = self.0.get(&key(actor, pose)) {
            return Some(path);
        }
        // Some NPCs are registered as e.g. changkea/changkea but scripts show
        // them through the engine's default `normal` alias. Resolve by the
        // SAME actor's exact source image; never substitute an unreviewed face.
        let source = library.character_pose(actor, pose)?;
        let prefix = format!("{}/", actor.to_ascii_lowercase());
        self.0.iter().find_map(|(key, path)| {
            let registered_pose = key.strip_prefix(&prefix)?;
            (library.character_pose(actor, registered_pose) == Some(source)).then_some(path)
        })
    }
}
#[derive(Resource, Default)]
struct Failed(HashSet<String>);
#[derive(Resource, Default)]
struct LoadingGate(Arc<AtomicUsize>);
struct LoadPermit(Arc<AtomicUsize>);
impl LoadingGate {
    fn acquire(&self) -> Option<LoadPermit> {
        self.0
            .fetch_update(Ordering::AcqRel, Ordering::Acquire, |n| {
                if n < 2 { Some(n + 1) } else { None }
            })
            .ok()
            .map(|_| LoadPermit(self.0.clone()))
    }
}
impl Drop for LoadPermit {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}
#[derive(Component)]
struct Pending {
    owner: Entity,
    key: String,
    task: Task<Result<BakedImages, String>>,
}
#[derive(Component)]
struct BakedActor {
    owner: Entity,
    key: String,
    manifest: BakedManifest,
    clips: BTreeMap<String, Vec<Handle<Image>>>,
    layout: Handle<TextureAtlasLayout>,
    seconds: f64,
}
pub(crate) fn key(actor: &str, appearance: &str) -> String {
    format!("{actor}/{appearance}").to_ascii_lowercase()
}
pub(crate) struct BakedActorsPlugin;
impl Plugin for BakedActorsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BakedRegistry>()
            .init_resource::<Failed>()
            .init_resource::<LoadingGate>()
            .add_systems(
                Update,
                (sync_baked, play_baked)
                    .chain()
                    .after(GamePresentation)
                    .after(super::mesh_avatar::GameMeshSystems)
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(OnExit(AppState::Playing), cleanup);
        #[cfg(debug_assertions)]
        app.add_systems(
            Update,
            qa_sequence
                .after(play_baked)
                .run_if(in_state(AppState::Playing)),
        );
    }
}

/// Explicit local-only render QA. Not compiled into release/Steam builds.
#[cfg(debug_assertions)]
fn qa_sequence(
    mut commands: Commands,
    time: Res<Time>,
    mut session: ResMut<Session>,
    live: Query<&BakedActor>,
    meshes: Query<(), With<bevy_mesh_avatar::MeshAvatar>>,
    mut stage: Local<usize>,
    mut age: Local<f32>,
    mut initialized: Local<bool>,
    mut captured: Local<bool>,
    registry: Res<BakedRegistry>,
    mut library: ResMut<GameLibrary>,
    mut sources_loaded: Local<bool>,
    mut capture_result: Local<Option<std::sync::Arc<std::sync::atomic::AtomicU8>>>,
    mut capture_retries: Local<usize>,
    mut windows: Query<&mut Window, With<bevy::window::PrimaryWindow>>,
) {
    let Ok(out) = std::env::var("MN_ADV_AVATAR_QA_DIR") else {
        return;
    };
    let id = std::env::var("MN_ADV_AVATAR_QA_ACTOR").unwrap_or_else(|_| "du".into());
    if !*sources_loaded {
        if let Ok(path) = std::env::var("MN_ADV_AVATAR_QA_SOURCES") {
            let sources: BTreeMap<String, String> = serde_json::from_slice(
                &std::fs::read(path).expect("QA source map must be readable"),
            ).expect("QA source map must be valid JSON");
            for (key, source) in sources {
                assert!(source.starts_with("Assets/char/") && !source.contains("..")
                    && !source.contains('\\'), "QA sources must be original character assets");
                // Debug-only preview IDs for unregistered source artwork.
                // This does not modify scripts, packaged mappings or saves.
                library.characters.entry(key.to_ascii_lowercase()).or_insert(source);
            }
        }
        *sources_loaded = true;
    }
    let prefix = format!("{}/", id.to_ascii_lowercase());
    let mut poses: Vec<_> = registry
        .0
        .keys()
        .filter_map(|key| key.strip_prefix(&prefix).map(str::to_owned))
        .collect();
    poses.sort();
    if poses.is_empty() {
        error!("No baked QA poses for {id}");
        commands.write_message(AppExit::error());
        return;
    }
    if *stage >= poses.len() {
        commands.write_message(AppExit::Success);
        return;
    }
    // QA owns its isolated session. A saved auto/skip setting or incidental
    // input must not advance the story and silently replace the pose under test.
    session.auto = false;
    session.skip = false;
    if *initialized
        && !session
            .actors
            .iter()
            .any(|a| a.id == id && a.appearance == poses[*stage])
    {
        *initialized = false;
        *captured = false;
        *capture_result = None;
    }
    *age += time.delta_secs();
    if !*initialized {
        if let Some(actor) = session.actors.iter_mut().find(|a| a.id == id) {
            actor.appearance = poses[*stage].clone();
        } else {
            session.actors = vec![crate::model::ActorState {
                id: id.clone(),
                appearance: poses[*stage].clone(),
                tint_grey: false,
                tint_rgba: None,
                position: None,
                scale: 1.,
                look_right: None,
            }];
        }
        session.speaker = Some(library.speaker_name(session.locale, &id));
        session.visual_revision += 1;
        *initialized = true;
        *age = 0.;
        return;
    }
    if *age > 30. {
        error!("Avatar QA timed out at {}", poses[*stage]);
        commands.write_message(AppExit::error());
        return;
    }
    if !*captured && *age > 3. && live.iter().any(|a| a.key == key(&id, &poses[*stage])) {
        assert!(
            meshes.is_empty(),
            "Baked-only configuration must not compute runtime meshes"
        );
        let path = PathBuf::from(&out).join(format!("{id}-{}.png", poses[*stage]));
        let result = std::sync::Arc::new(std::sync::atomic::AtomicU8::new(0));
        let callback_result = result.clone();
        let mut save = bevy::render::view::screenshot::save_to_disk(path);
        commands
            .spawn(bevy::render::view::screenshot::Screenshot::primary_window())
            .observe(move |event: On<bevy::render::view::screenshot::ScreenshotCaptured>| {
                let size = event.image.texture_descriptor.size;
                if size.width >= 640 && size.height >= 360 {
                    save(event);
                    callback_result.store(1, std::sync::atomic::Ordering::SeqCst);
                } else {
                    // A minimized/transient swapchain can yield a 1x1 image.
                    // It is not evidence of a successfully rendered character.
                    callback_result.store(2, std::sync::atomic::Ordering::SeqCst);
                }
            });
        *capture_result = Some(result);
        *captured = true;
        *age = 0.;
    }
    if *captured {
        let result = capture_result.as_ref().map(|r| r.load(std::sync::atomic::Ordering::SeqCst)).unwrap_or(0);
        if result == 2 {
            *capture_retries += 1;
            if *capture_retries > 3 {
                error!("Avatar QA screenshot remained invalid: {id}/{}", poses[*stage]);
                commands.write_message(AppExit::error());
                return;
            }
            warn!("Retrying invalid avatar screenshot: {id}/{}", poses[*stage]);
            // Other local render jobs may steal focus/minimize the QA window.
            // Restore this debug-only test window before requesting new proof.
            if let Ok(mut window) = windows.single_mut() {
                window.set_minimized(false);
                window.mode = bevy::window::WindowMode::Windowed;
                window.resolution.set_physical_resolution(1280, 720);
            }
            *captured = false;
            *capture_result = None;
            *age = 0.;
        } else if result == 1 && *age > 0.8 {
            info!("AVATAR_QA_PASS {id}/{} runtime_meshes=0", poses[*stage]);
            *stage += 1;
            *initialized = false;
            *captured = false;
            *capture_result = None;
            *capture_retries = 0;
        }
    }
}
fn sync_baked(
    mut commands: Commands,
    prefs: Res<crate::save::Preferences>,
    registry: Res<BakedRegistry>,
    mut failed: ResMut<Failed>,
    assets: Res<AssetServer>,
    library: Res<GameLibrary>,
    mut actors: Query<(Entity, &ActorImage, &mut ImageNode)>,
    live: Query<(Entity, &BakedActor)>,
    mut pending: Query<(Entity, &mut Pending)>,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    gate: Res<LoadingGate>,
) {
    if !prefs.live2d_enabled {
        for (entity, live) in &live {
            if let Ok((_, actor, mut image)) = actors.get_mut(live.owner) {
                image.texture_atlas = None;
                if let Some(path) = library.character_pose(&actor.id, &actor.appearance) {
                    image.image = assets.load(path.to_owned());
                }
            }
            commands.entity(entity).despawn();
        }
        for (entity, _) in &mut pending { commands.entity(entity).despawn(); }
        return;
    }
    let mut occupied = HashSet::new();
    for (entity, live) in &live {
        match actors.get_mut(live.owner) {
            Ok((_, actor, mut image)) if live.key != key(&actor.id, &actor.appearance) => {
                image.texture_atlas = None;
                if let Some(path) = library.character_pose(&actor.id, &actor.appearance) {
                    image.image = assets.load(path.to_owned());
                }
                commands.entity(entity).despawn();
            }
            Ok(_) => {
                occupied.insert(live.owner);
            }
            Err(_) => {
                commands.entity(entity).despawn();
            }
        }
    }
    for (entity, mut pending) in &mut pending {
        if !actors
            .get(pending.owner)
            .is_ok_and(|(_, a, _)| pending.key == key(&a.id, &a.appearance))
        {
            commands.entity(entity).despawn();
            continue;
        }
        occupied.insert(pending.owner);
        if let Some(result) = future::block_on(future::poll_once(&mut pending.task)) {
            match result {
                Ok(baked) => {
                    let m = &baked.manifest;
                    let layout = layouts.add(TextureAtlasLayout::from_grid(
                        UVec2::new(m.frame_width, m.frame_height),
                        m.columns,
                        m.rows,
                        None,
                        None,
                    ));
                    let pages: Vec<_> = baked.pages.into_iter().map(|i| images.add(i)).collect();
                    let clips = baked
                        .clips
                        .into_iter()
                        .map(|(k, v)| (k, v.into_iter().map(|i| pages[i].clone()).collect()))
                        .collect();
                    commands.spawn(BakedActor {
                        owner: pending.owner,
                        key: pending.key.clone(),
                        manifest: baked.manifest,
                        clips,
                        layout,
                        seconds: 0.,
                    });
                    info!("Baked avatar ready: {} (no runtime mesh)", pending.key);
                }
                Err(e) => {
                    warn!(
                        "Baked avatar {} failed: {e}; retaining static portrait",
                        pending.key
                    );
                    failed.0.insert(pending.key.clone());
                }
            }
            commands.entity(entity).despawn();
        }
    }
    for (owner, actor, _) in &mut actors {
        let key = key(&actor.id, &actor.appearance);
        if occupied.contains(&owner) || failed.0.contains(&key) {
            continue;
        }
        let Some(path) = registry.resolve(&library, &actor.id, &actor.appearance).cloned() else {
            continue;
        };
        let Some(permit) = gate.acquire() else {
            continue;
        };
        commands.spawn(Pending {
            owner,
            key,
            task: IoTaskPool::get().spawn(async move {
                let _permit = permit;
                BakedImages::load(&path)
            }),
        });
    }
}
fn play_baked(
    time: Res<Time>,
    prefs: Res<crate::save::Preferences>,
    session: Res<Session>,
    library: Res<GameLibrary>,
    reveal: Res<TextReveal>,
    modals: Query<(), With<ModalRoot>>,
    mut actors: Query<(&ActorImage, &mut ImageNode)>,
    mut live: Query<&mut BakedActor>,
) {
    if !prefs.live2d_enabled { return; }
    for mut live in &mut live {
        let Ok((actor, mut image)) = actors.get_mut(live.owner) else {
            continue;
        };
        if live.key != key(&actor.id, &actor.appearance) {
            continue;
        }
        live.seconds += time.delta_secs_f64();
        let talking = crate::build_mode::character_mouth_animation_enabled() && crate::mesh_avatar::is_speaking(
            &actor.id,
            &session,
            &library,
            !reveal.complete(),
            !modals.is_empty(),
        );
        let (page, index) = live.manifest.sample(live.seconds);
        image.image = live.clips[if talking { "talk" } else { "idle" }][page].clone();
        image.texture_atlas = Some(TextureAtlas {
            layout: live.layout.clone(),
            index,
        });
    }
}
fn cleanup(
    mut commands: Commands,
    live: Query<Entity, With<BakedActor>>,
    pending: Query<Entity, With<Pending>>,
) {
    for e in live.iter().chain(pending.iter()) {
        commands.entity(e).despawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_npc_alias_uses_only_the_same_reviewed_source() {
        let library = GameLibrary::default();
        let mut registry = BakedRegistry::default();
        let path = PathBuf::from("test-reviewed-bake.json");
        registry.0.insert(key("changkea", "changkea"), path.clone());
        assert_eq!(registry.resolve(&library, "changkea", "normal"), Some(&path));
        assert!(registry.resolve(&library, "changkeb", "normal").is_none());
        assert!(registry.resolve(&library, "changkea", "missing").is_none());
        registry.0.insert(key("du", "yhappy"), path);
        assert!(registry.resolve(&library, "du", "yangry").is_none());
    }
    #[test]
    fn rapidly_skipping_expressions_cannot_start_unbounded_decoders() {
        let gate = LoadingGate::default();
        let a = gate.acquire().unwrap();
        let b = gate.acquire().unwrap();
        assert!(gate.acquire().is_none());
        drop(a);
        let c = gate.acquire().unwrap();
        assert!(gate.acquire().is_none());
        drop(b);
        drop(c);
        assert_eq!(gate.0.load(Ordering::Acquire), 0);
    }
}
