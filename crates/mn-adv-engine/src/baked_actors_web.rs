//! Browser playback of already-reviewed bake atlases. No mesh/physics, file IO,
//! absolute PC paths, or new baking. Only the active expressions are requested.
use crate::{
    AppState,
    model::{GameLibrary, Session},
    ui::{ActorImage, GamePresentation, ModalRoot, TextReveal},
};
use bevy::{
    asset::{AssetLoader, LoadContext, LoadState, io::Reader},
    prelude::*,
};
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap, HashSet};

const REGISTRY: &str = match option_env!("MN_ADV_WEB_BAKED_REGISTRY") {
    Some(path) => path,
    None => "assets/avatars/actors.web.mnavatars",
};
const ROOT: &str = "assets/avatars/baked/";

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Bake {
    version: u32,
    frame_width: u32,
    frame_height: u32,
    columns: u32,
    rows: u32,
    fps: f32,
    frames: usize,
    clips: BTreeMap<String, Vec<String>>,
}
impl Bake {
    fn validate(&self, key: &str) -> Result<(), &'static str> {
        if self.version != 1
            || !self.fps.is_finite()
            || !(1.0..=60.0).contains(&self.fps)
            || self.frames == 0
            || self.frames > 600
            || self.columns == 0
            || self.rows == 0
            || self.columns > 8
            || self.rows > 8
            || self.frame_width == 0
            || self.frame_height == 0
            || self.frame_width > 2048
            || self.frame_height > 2048
            || self.frame_width * self.columns > 8192
            || self.frame_height * self.rows > 8192
        {
            return Err("invalid web bake dimensions/timing");
        }
        let pages = self.frames.div_ceil((self.columns * self.rows) as usize);
        let prefix = format!("{ROOT}{key}/");
        for clip in ["idle", "talk"] {
            let Some(files) = self.clips.get(clip) else {
                return Err("missing bake clip");
            };
            if files.len() != pages {
                return Err("incomplete bake clip");
            }
            for file in files {
                if !file.starts_with(&prefix)
                    || !file.ends_with(".png")
                    || file
                        .split('/')
                        .any(|p| p.is_empty() || p == "." || p == "..")
                    || !file
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b"/._-".contains(&c))
                {
                    return Err("unsafe web bake asset path");
                }
            }
        }
        Ok(())
    }
    fn sample(&self, seconds: f64) -> (usize, usize) {
        let frame = if seconds.is_finite() && seconds >= 0.0 {
            ((seconds * f64::from(self.fps)).floor() as usize) % self.frames
        } else {
            0
        };
        let size = (self.columns * self.rows) as usize;
        (frame / size, frame % size)
    }
}

#[derive(Asset, TypePath, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Registry {
    version: u32,
    baked: HashMap<String, Bake>,
}
impl Registry {
    fn validate(&self) -> Result<(), &'static str> {
        if self.version != 1 || self.baked.len() > 4096 {
            return Err("invalid web bake registry");
        }
        for (key, bake) in &self.baked {
            if key.split('/').count() != 2
                || key.split('/').any(str::is_empty)
                || key != &key.to_ascii_lowercase()
                || !key
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"/_-".contains(&c))
            {
                return Err("invalid actor/appearance key");
            }
            bake.validate(key)?;
        }
        Ok(())
    }
    fn resolve(&self, library: &GameLibrary, actor: &str, appearance: &str) -> Option<&Bake> {
        if let Some(bake) = self
            .baked
            .get(&format!("{actor}/{appearance}").to_ascii_lowercase())
        {
            return Some(bake);
        }
        // Preserve the native player's same-actor, exact-source normal alias.
        let source = library.character_pose(actor, appearance)?;
        let prefix = format!("{}/", actor.to_ascii_lowercase());
        self.baked.iter().find_map(|(k, bake)| {
            let pose = k.strip_prefix(&prefix)?;
            (library.character_pose(actor, pose) == Some(source)).then_some(bake)
        })
    }
}

#[derive(Default, TypePath)]
struct RegistryLoader;
impl AssetLoader for RegistryLoader {
    type Asset = Registry;
    type Settings = ();
    type Error = std::io::Error;
    async fn load(
        &self,
        reader: &mut dyn Reader,
        _: &(),
        _: &mut LoadContext<'_>,
    ) -> Result<Registry, Self::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        if bytes.len() > 2 * 1024 * 1024 {
            return Err(std::io::Error::other("web bake registry too large"));
        }
        let registry: Registry = serde_json::from_slice(&bytes).map_err(std::io::Error::other)?;
        registry.validate().map_err(std::io::Error::other)?;
        Ok(registry)
    }
    fn extensions(&self) -> &[&str] {
        &["mn_advavatars"]
    }
}

#[derive(Resource, Default)]
struct State {
    registry: Handle<Registry>,
    failed: HashSet<String>,
    // Keep obsolete requests in the gate until they finish. Dropping a pose
    // must not let fast-forward start unlimited PNG downloads/decoders.
    in_flight: Vec<Vec<Handle<Image>>>,
}
#[derive(Component)]
struct Playing {
    key: String,
    bake: Bake,
    clips: BTreeMap<String, Vec<Handle<Image>>>,
    layout: Handle<TextureAtlasLayout>,
    seconds: f64,
    ready: bool,
    talking: Option<bool>,
}
fn key(actor: &ActorImage) -> String {
    format!("{}/{}", actor.id, actor.appearance).to_ascii_lowercase()
}

pub(crate) struct WebBakedActorsPlugin;
impl Plugin for WebBakedActorsPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<Registry>()
            .init_asset_loader::<RegistryLoader>()
            .init_resource::<State>()
            .add_systems(Startup, setup)
            .add_systems(
                Update,
                (sync, play)
                    .chain()
                    .after(GamePresentation)
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(OnExit(AppState::Playing), cleanup);
    }
}
fn setup(mut state: ResMut<State>, assets: Res<AssetServer>) {
    state.registry = assets.load(REGISTRY);
}

fn sync(
    mut commands: Commands,
    prefs: Res<crate::save::Preferences>,
    mut state: ResMut<State>,
    registries: Res<Assets<Registry>>,
    server: Res<AssetServer>,
    library: Res<GameLibrary>,
    images: Res<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut actors: Query<(Entity, &ActorImage, &mut ImageNode, Option<&mut Playing>)>,
) {
    if !prefs.live2d_enabled {
        for (entity, actor, mut image, playing) in &mut actors {
            if playing.is_some() {
                image.texture_atlas = None;
                if let Some(path) = library.character_pose(&actor.id, &actor.appearance) {
                    image.image = server.load(path.to_owned());
                }
                commands.entity(entity).remove::<Playing>();
            }
        }
        return;
    }
    let Some(registry) = registries.get(&state.registry) else {
        return;
    };
    state.in_flight.retain(|pages| {
        !pages.iter().all(|h| {
            matches!(
                server.load_state(h.id()),
                LoadState::Loaded | LoadState::Failed(_)
            )
        })
    });
    for (entity, actor, mut image, playing) in &mut actors {
        let k = key(actor);
        if let Some(mut playing) = playing {
            if playing.key != k {
                image.texture_atlas = None;
                if let Some(path) = library.character_pose(&actor.id, &actor.appearance) {
                    image.image = server.load(path.to_owned());
                }
                commands.entity(entity).remove::<Playing>();
                continue;
            }
            if playing.ready {
                continue;
            }
            let pages: Vec<_> = playing.clips.values().flatten().collect();
            let failed = pages
                .iter()
                .any(|h| matches!(server.load_state(h.id()), LoadState::Failed(_)));
            if failed {
                warn!("Web baked avatar {k} failed to load; preserving static art");
                state.failed.insert(k);
                commands.entity(entity).remove::<Playing>();
                continue;
            }
            if !pages
                .iter()
                .all(|h| server.is_loaded_with_dependencies(h.id()))
            {
                continue;
            }
            let expected = UVec2::new(
                playing.bake.frame_width * playing.bake.columns,
                playing.bake.frame_height * playing.bake.rows,
            );
            if !pages
                .iter()
                .all(|h| images.get(*h).is_some_and(|i| i.size() == expected))
            {
                warn!("Web baked avatar {k} has invalid atlas dimensions; preserving static art");
                state.failed.insert(k);
                commands.entity(entity).remove::<Playing>();
                continue;
            }
            playing.ready = true;
            playing.seconds = 0.0;
            info!(
                "Web baked avatar ready: {k} ({} frames at {} fps, no runtime mesh)",
                playing.bake.frames, playing.bake.fps
            );
            continue;
        }
        if state.failed.contains(&k) || state.in_flight.len() >= 2 {
            continue;
        }
        let Some(bake) = registry.resolve(&library, &actor.id, &actor.appearance) else {
            continue;
        };
        let clips: BTreeMap<String, Vec<Handle<Image>>> = bake
            .clips
            .iter()
            .filter(|(clip, _)| matches!(clip.as_str(), "idle" | "talk"))
            .map(|(clip, pages)| {
                (
                    clip.clone(),
                    pages.iter().map(|p| server.load(p.clone())).collect(),
                )
            })
            .collect();
        state
            .in_flight
            .push(clips.values().flatten().cloned().collect());
        let layout = layouts.add(TextureAtlasLayout::from_grid(
            UVec2::new(bake.frame_width, bake.frame_height),
            bake.columns,
            bake.rows,
            None,
            None,
        ));
        commands.entity(entity).insert(Playing {
            key: k,
            bake: bake.clone(),
            clips,
            layout,
            seconds: 0.,
            ready: false,
            talking: None,
        });
    }
}

fn speaking(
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
fn play(
    time: Res<Time>,
    prefs: Res<crate::save::Preferences>,
    session: Res<Session>,
    library: Res<GameLibrary>,
    reveal: Res<TextReveal>,
    modals: Query<(), With<ModalRoot>>,
    mut actors: Query<(&ActorImage, &mut ImageNode, &mut Playing)>,
) {
    if !prefs.live2d_enabled { return; }
    for (actor, mut image, mut p) in &mut actors {
        if !p.ready || p.key != key(actor) {
            continue;
        }
        p.seconds += time.delta_secs_f64();
        let talking = crate::build_mode::character_mouth_animation_enabled() && speaking(
            &actor.id,
            &session,
            &library,
            !reveal.complete(),
            !modals.is_empty(),
        );
        if p.talking != Some(talking) {
            p.talking = Some(talking);
            info!(
                "Web baked avatar clip: {} {}",
                p.key,
                if talking { "talk" } else { "idle" }
            );
        }
        let (page, index) = p.bake.sample(p.seconds);
        image.image = p.clips[if talking { "talk" } else { "idle" }][page].clone();
        image.texture_atlas = Some(TextureAtlas {
            layout: p.layout.clone(),
            index,
        });
    }
}
fn cleanup(
    mut commands: Commands,
    mut actors: Query<(Entity, &ActorImage, &mut ImageNode), With<Playing>>,
    server: Res<AssetServer>,
    library: Res<GameLibrary>,
) {
    for (entity, actor, mut image) in &mut actors {
        image.texture_atlas = None;
        if let Some(path) = library.character_pose(&actor.id, &actor.appearance) {
            image.image = server.load(path.to_owned());
        }
        commands.entity(entity).remove::<Playing>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normal_alias_never_borrows_another_actors_bake() {
        let registry = Registry {
            version: 1,
            baked: HashMap::from([("changkea/changkea".into(), fixture())]),
        };
        let library = GameLibrary::default();
        assert!(registry.resolve(&library, "changkea", "normal").is_some());
        assert!(registry.resolve(&library, "changkeb", "normal").is_none());
        assert!(registry.resolve(&library, "changkea", "missing").is_none());
    }
    #[test]
    fn web_mouth_matches_native_speaker_reveal_and_modal_rules() {
        use crate::model::Locale;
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
            assert!(speaking("du", &session, &library, true, false));
            assert!(!speaking("tana", &session, &library, true, false));
            assert!(!speaking("du", &session, &library, false, false));
            assert!(!speaking("du", &session, &library, true, true));
            session.finished = true;
            assert!(!speaking("du", &session, &library, true, false));
        }
    }
    fn fixture() -> Bake {
        Bake {
            version: 1,
            frame_width: 640,
            frame_height: 720,
            columns: 4,
            rows: 4,
            fps: 16.,
            frames: 32,
            clips: BTreeMap::from([
                (
                    "idle".into(),
                    vec![
                        format!("{ROOT}du/yhappy/idle-0.png"),
                        format!("{ROOT}du/yhappy/idle-1.png"),
                    ],
                ),
                (
                    "talk".into(),
                    vec![
                        format!("{ROOT}du/yhappy/idle-0.png"),
                        format!("{ROOT}du/yhappy/idle-1.png"),
                    ],
                ),
            ]),
        }
    }
    #[test]
    fn exact_animation_page_and_loop_boundaries() {
        let b = fixture();
        assert!(b.validate("du/yhappy").is_ok());
        assert_eq!(b.sample(0.), (0, 0));
        assert_eq!(b.sample(1.), (1, 0));
        assert_eq!(b.sample(1.999), (1, 15));
        assert_eq!(b.sample(2.), (0, 0));
        assert_eq!(b.sample(f64::NAN), (0, 0));
    }
    #[test]
    fn unsafe_or_cross_actor_paths_are_rejected() {
        for path in [
            "../other.png",
            "https://example.com/a.png",
            "assets/avatars/baked/du/yhappy/../evil.png",
            "assets/avatars/baked/other/normal/a.png",
            "assets/avatars/baked/du/yhappy/a.png#label",
        ] {
            let mut b = fixture();
            b.clips.get_mut("idle").unwrap()[0] = path.into();
            assert!(b.validate("du/yhappy").is_err());
        }
    }
    #[test]
    fn incomplete_clips_and_unsafe_dimensions_are_rejected() {
        let mut b = fixture();
        b.clips.get_mut("talk").unwrap().pop();
        assert!(b.validate("du/yhappy").is_err());
        let mut b = fixture();
        b.fps = f32::NAN;
        assert!(b.validate("du/yhappy").is_err());
        let mut b = fixture();
        b.frame_width = u32::MAX;
        assert!(b.validate("du/yhappy").is_err());
    }
    #[test]
    fn static_bakes_remain_single_frame_and_empty_public_config_is_valid() {
        let mut b = fixture();
        b.columns = 1;
        b.rows = 1;
        b.frames = 1;
        b.fps = 1.;
        for files in b.clips.values_mut() {
            files.truncate(1);
        }
        assert!(b.validate("du/yhappy").is_ok());
        assert_eq!(b.sample(100.5), (0, 0));
        assert!(
            Registry {
                version: 1,
                baked: HashMap::new()
            }
            .validate()
            .is_ok()
        );
    }
}
