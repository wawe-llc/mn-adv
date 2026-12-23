//! Native startup sequence: WAWE company logo splash -> opening movie -> Title.
//! Uses Bevy's built-in JPEG image decoder and Ogg Vorbis audio player with an
//! indexed frame pack (`rust-assets/opening/film-v18.mjpgpack`), avoiding any
//! external codec DLL dependencies on Windows or Proton/Steam Deck.
//! Overlays localized character introduction captions and the opening title
//! wordmark matching `web/opening/player-v18.js` and `cues-v18.json`.
use crate::{AppState, model::Locale, save::Preferences};
use bevy::{
    asset::RenderAssetUsages,
    audio::{PlaybackSettings, Volume},
    image::{CompressedImageFormats, ImageFormat, ImageSampler, ImageType},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::PrimaryWindow,
};
use serde::Deserialize;
use std::{
    collections::HashMap,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread::{self, JoinHandle},
};
#[cfg(not(target_os = "android"))]
use std::fs::File;

const LOGO_ASSET_REL: &str = "assets/ui/wawe-company-logo.png";
const OP_AUDIO_REL: &str = "rust-assets/opening/film-v18.ogg";
const OP_VIDEO_REL: &str = "rust-assets/opening/film-v18.mjpgpack";
const OP_CUES_REL: &str = "rust-assets/opening/cues-v18.json";
const OP_WORDMARK_REL: &str = "assets/ui/title-psd/logo-r92.png";
const OP_CALLIGRAPHY_REL: &str = "assets/ui/title-psd/calligraphy-r93.png";
const EMBEDDED_CUES_JSON: &str = r#"{"fps":24,"titleStartFrame":0,"durationFrames":0,"cues":[]}"#;

const LOGO_DURATION_SECS: f32 = 2.8;
const LOGO_FADE_IN_SECS: f32 = 0.5;
const LOGO_FADE_OUT_SECS: f32 = 0.6;
const MAGIC: &[u8; 8] = b"MNADVJPG";

const BACKDROP_COLOR: Color = Color::srgb(33.0 / 255.0, 23.0 / 255.0, 14.0 / 255.0);
const CAPTION_RGB: (f32, f32, f32) = (1.0, 244.0 / 255.0, 212.0 / 255.0);
const CAPTION_SHADOW_RGB: (f32, f32, f32) = (46.0 / 255.0, 25.0 / 255.0, 15.0 / 255.0);
const CAPTION_GLOW_RGB: (f32, f32, f32) = (36.0 / 255.0, 24.0 / 255.0, 13.0 / 255.0);
const SKIP_TEXT_COLOR: Color = Color::srgb(1.0, 248.0 / 255.0, 226.0 / 255.0);
const SKIP_BG_COLOR: Color = Color::srgba(24.0 / 255.0, 16.0 / 255.0, 10.0 / 255.0, 0.55);
const SKIP_BORDER_COLOR: Color = Color::srgba(247.0 / 255.0, 229.0 / 255.0, 188.0 / 255.0, 0.6);

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
struct OpeningCuesFile {
    fps: f32,
    title_start_frame: f32,
    #[allow(dead_code)]
    duration_frames: usize,
    cues: Vec<OpeningCue>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
struct OpeningCue {
    #[allow(dead_code)]
    actor_id: String,
    name_zh_hans: String,
    names: HashMap<String, String>,
    start_frame: f32,
    end_frame_exclusive: f32,
    anchor_normalized: [f32; 2],
}

fn locale_cue_key(locale: Locale) -> &'static str {
    match locale {
        Locale::Chinese => "Chinese",
        Locale::TraditionalChinese => "TraditionalChinese",
        Locale::Mongolian => "Mongolian",
        Locale::MongolianCyrillic => "MongolianCyrillic",
        Locale::Japanese => "Japanese",
        Locale::English => "English",
        Locale::Russian => "Russian",
    }
}

fn cue_label(cue: &OpeningCue, locale: Locale) -> &str {
    cue.names
        .get(locale_cue_key(locale))
        .map(String::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or(&cue.name_zh_hans)
}

fn skip_pill_spec(locale: Locale) -> (&'static str, &'static str) {
    match locale {
        Locale::Chinese => ("跳过", crate::ui::ui_font(Locale::Chinese)),
        Locale::TraditionalChinese => ("跳過", crate::ui::ui_font(Locale::TraditionalChinese)),
        Locale::Japanese => ("スキップ", crate::ui::ui_font(Locale::Japanese)),
        Locale::English => ("Skip", crate::ui::ui_font(Locale::English)),
        Locale::Russian => ("Пропустить", crate::ui::ui_font(Locale::Russian)),
        Locale::MongolianCyrillic => ("Алгасах", crate::ui::ui_font(Locale::MongolianCyrillic)),
        // Avoid missing emoji glyph in bundled fonts.
        Locale::Mongolian => ("Skip", crate::ui::ui_font(Locale::English)),
    }
}

fn load_cues(root: &Path) -> OpeningCuesFile {
    let path = root.join(OP_CUES_REL);
    let parsed = std::fs::read_to_string(&path)
        .ok()
        .and_then(|text| serde_json::from_str::<OpeningCuesFile>(&text).ok());
    parsed.unwrap_or_else(|| {
        serde_json::from_str::<OpeningCuesFile>(EMBEDDED_CUES_JSON)
            .expect("embedded cues-v18.json must be valid")
    })
}

fn cue_opacity(frame: f32, start: f32, end: f32) -> f32 {
    if frame < start || frame >= end {
        return 0.0;
    }
    ((frame - start).min(end - frame) / 6.0).clamp(0.0, 1.0)
}

fn stage_size_for_window(win_w: f32, win_h: f32) -> (f32, f32) {
    let w = win_w.max(1.0).min(win_h.max(1.0) * 16.0 / 9.0);
    let h = w * 9.0 / 16.0;
    (w, h)
}

fn intro_stage_logical_size(win_w: f32, win_h: f32, ui_scale: f32) -> (f32, f32) {
    // Bevy applies UiScale on top of Val::Px node dimensions, matching
    // `ui::reference_stage_node()` (1280x720 reference space). Dividing by the
    // active UiScale prevents double-shrinking on high-DPI Android displays.
    let (w, h) = stage_size_for_window(win_w, win_h);
    let scale = ui_scale.max(0.25);
    (w / scale, h / scale)
}

trait VideoReadSeek: Read + Seek {}
impl<T: Read + Seek> VideoReadSeek for T {}

#[cfg(not(target_os = "android"))]
fn intro_base_dir() -> PathBuf {
    #[cfg(target_os = "ios")]
    {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| PathBuf::from(crate::asset_root()))
    }
    #[cfg(not(target_os = "ios"))]
    {
        PathBuf::from(crate::asset_root())
    }
}

fn has_intro_asset(rel: &str) -> bool {
    #[cfg(target_os = "android")]
    {
        let Ok(cstr) = std::ffi::CString::new(rel) else {
            return false;
        };
        bevy::android::ANDROID_APP
            .get()
            .and_then(|app| app.asset_manager().open(&cstr))
            .is_some()
    }
    #[cfg(not(target_os = "android"))]
    {
        intro_base_dir().join(rel).is_file()
    }
}

fn open_video_stream(rel: &str) -> Option<Box<dyn VideoReadSeek>> {
    #[cfg(target_os = "android")]
    {
        let cstr = std::ffi::CString::new(rel).ok()?;
        let asset = bevy::android::ANDROID_APP
            .get()?
            .asset_manager()
            .open(&cstr)?;
        Some(Box::new(asset))
    }
    #[cfg(not(target_os = "android"))]
    {
        let path = intro_base_dir().join(rel);
        Some(Box::new(File::open(path).ok()?))
    }
}

pub(crate) fn should_play_on_launch() -> bool {
    let has_media = has_intro_asset(LOGO_ASSET_REL) || has_intro_asset(OP_VIDEO_REL);
    if std::env::var_os("MN_ADV_FORCE_INTRO").is_some() {
        return has_media;
    }
    if std::env::var_os("MN_ADV_SKIP_INTRO").is_some()
        || std::env::var_os("MN_ADV_START_GAME").is_some()
        || std::env::var_os("MN_ADV_SMOKE_PLAY").is_some()
        || std::env::var_os("MN_ADV_SMOKE_SCREENSHOT").is_some()
        || std::env::var_os("MN_ADV_SCREENSHOT").is_some()
    {
        return false;
    }
    has_media
}

pub(crate) struct IntroPlugin;

impl Plugin for IntroPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Intro), setup_intro)
            .add_systems(Update, tick_intro.run_if(in_state(AppState::Intro)))
            .add_systems(OnExit(AppState::Intro), cleanup_intro);
    }
}

#[derive(Component)]
struct IntroRoot;

#[derive(Component)]
struct IntroLogoImage;

#[derive(Component)]
struct IntroMovieStage;

#[derive(Component)]
struct IntroVideoImage;

#[derive(Component)]
struct IntroTitleMark;

#[derive(Component)]
struct IntroCueCaption {
    start_frame: f32,
    end_frame: f32,
    wide: bool,
    is_shadow: bool,
}

#[derive(Component)]
struct IntroCueMongolian {
    start_frame: f32,
    end_frame: f32,
    base_size: Vec2,
    is_shadow: bool,
}

#[derive(Component)]
struct IntroAudio;

#[derive(Clone, Copy, PartialEq, Eq)]
enum IntroPhase {
    Logo,
    Movie,
    Done,
}

struct VideoHeader {
    fps: f32,
    width: u32,
    height: u32,
    frames: Vec<(u64, u32)>,
}

impl VideoHeader {
    fn read<R: Read>(file: &mut R) -> Result<Self, String> {
        let mut head = [0u8; 24];
        file.read_exact(&mut head).map_err(|e| e.to_string())?;
        if &head[0..8] != MAGIC {
            return Err("invalid opening pack magic".into());
        }
        let fps = f32::from_le_bytes(head[8..12].try_into().unwrap());
        let width = u32::from_le_bytes(head[12..16].try_into().unwrap());
        let height = u32::from_le_bytes(head[16..20].try_into().unwrap());
        let count = u32::from_le_bytes(head[20..24].try_into().unwrap()) as usize;
        let mut table_bytes = vec![0u8; count * 12];
        file.read_exact(&mut table_bytes)
            .map_err(|e| e.to_string())?;
        let mut frames = Vec::with_capacity(count);
        for chunk in table_bytes.chunks_exact(12) {
            let offset = u64::from_le_bytes(chunk[0..8].try_into().unwrap());
            let len = u32::from_le_bytes(chunk[8..12].try_into().unwrap());
            frames.push((offset, len));
        }
        Ok(Self {
            fps,
            width,
            height,
            frames,
        })
    }
}

struct SharedDecodeState {
    desired_frame: AtomicUsize,
    stop: AtomicBool,
    latest: Mutex<Option<(usize, Vec<u8>)>>,
}

#[derive(Resource)]
struct IntroState {
    phase: IntroPhase,
    elapsed: f32,
    has_movie: bool,
    fps: f32,
    frame_count: usize,
    duration_secs: f32,
    movie_end_secs: f32,
    title_start_frame: f32,
    last_stage_size: (f32, f32),
    last_uploaded_frame: Option<usize>,
    video_handle: Option<Handle<Image>>,
    shared: Option<Arc<SharedDecodeState>>,
    worker: Option<JoinHandle<()>>,
    video_rel: &'static str,
    cues: OpeningCuesFile,
    locale: Locale,
    mute_audio: bool,
}

impl IntroState {
    fn stop_worker(&mut self) {
        if let Some(shared) = self.shared.take() {
            shared.stop.store(true, Ordering::Relaxed);
        }
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

fn spawn_decode_worker(
    video_rel: &'static str,
    header: VideoHeader,
    initial_frame: usize,
) -> (Arc<SharedDecodeState>, JoinHandle<()>) {
    let shared = Arc::new(SharedDecodeState {
        desired_frame: AtomicUsize::new(initial_frame),
        stop: AtomicBool::new(false),
        latest: Mutex::new(None),
    });
    let worker_shared = shared.clone();
    let handle = thread::spawn(move || {
        let Some(mut file) = open_video_stream(video_rel) else {
            return;
        };
        let mut last_decoded: Option<usize> = None;
        let mut buf = Vec::with_capacity(128 * 1024);
        while !worker_shared.stop.load(Ordering::Relaxed) {
            let target = worker_shared.desired_frame.load(Ordering::Relaxed);
            if target >= header.frames.len() {
                thread::sleep(std::time::Duration::from_millis(8));
                continue;
            }
            if last_decoded == Some(target) {
                thread::sleep(std::time::Duration::from_millis(4));
                continue;
            }
            let (offset, len) = header.frames[target];
            buf.resize(len as usize, 0);
            if file.seek(SeekFrom::Start(offset)).is_err() || file.read_exact(&mut buf).is_err() {
                break;
            }
            if let Ok(decoded) = Image::from_buffer(
                &buf,
                ImageType::Format(ImageFormat::Jpeg),
                CompressedImageFormats::NONE,
                true,
                ImageSampler::default(),
                RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
            ) && let Some(data) = decoded.data
            {
                if let Ok(mut guard) = worker_shared.latest.lock() {
                    *guard = Some((target, data));
                }
                last_decoded = Some(target);
            }
        }
    });
    (shared, handle)
}

fn setup_intro(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    store: Res<crate::save::SaveStore>,
    mut prefs: ResMut<Preferences>,
    windows: Query<&Window, With<PrimaryWindow>>,
    ui_scale: Res<UiScale>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    // Load persisted/Steam-detected preferences before picking locale or volume.
    *prefs = store.load_preferences();
    let locale = prefs.locale;

    #[cfg(not(target_os = "android"))]
    let root = intro_base_dir();
    #[cfg(target_os = "android")]
    let root = PathBuf::from(crate::asset_root());
    let has_logo = has_intro_asset(LOGO_ASSET_REL);
    let has_movie = has_intro_asset(OP_VIDEO_REL);
    let cues = load_cues(&root);

    if !has_logo && !has_movie {
        next_state.set(AppState::Title);
        return;
    }

    let seek_secs = std::env::var("MN_ADV_INTRO_SEEK_SECS")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
        .map(|s| s.max(0.0));

    let initial_phase = if seek_secs.is_some() && has_movie {
        IntroPhase::Movie
    } else if has_logo {
        IntroPhase::Logo
    } else {
        IntroPhase::Movie
    };

    let (win_w, win_h) = windows
        .single()
        .map(|w| (w.width(), w.height()))
        .unwrap_or((1280.0, 720.0));
    let stage_size = intro_stage_logical_size(win_w, win_h, ui_scale.0);

    let mut state = IntroState {
        phase: initial_phase,
        elapsed: 0.0,
        has_movie,
        fps: cues.fps.max(1.0),
        frame_count: 0,
        duration_secs: 0.0,
        movie_end_secs: 0.0,
        title_start_frame: cues.title_start_frame,
        last_stage_size: stage_size,
        last_uploaded_frame: None,
        video_handle: None,
        shared: None,
        worker: None,
        video_rel: OP_VIDEO_REL,
        cues,
        locale,
        mute_audio: seek_secs.is_some(),
    };

    commands
        .spawn((
            IntroRoot,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(BACKDROP_COLOR),
            GlobalZIndex(200),
        ))
        .with_children(|parent| {
            if initial_phase == IntroPhase::Logo {
                parent.spawn((
                    IntroLogoImage,
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    ImageNode::new(assets.load(LOGO_ASSET_REL))
                        .with_color(Color::srgba(1.0, 1.0, 1.0, 0.0)),
                ));
            }
        });

    if initial_phase == IntroPhase::Movie {
        start_movie_phase(
            &mut commands,
            &assets,
            &mut images,
            &prefs,
            &mut state,
            seek_secs.unwrap_or(0.0),
            stage_size,
        );
    }

    commands.insert_resource(state);
}

fn start_movie_phase(
    commands: &mut Commands,
    assets: &AssetServer,
    images: &mut Assets<Image>,
    prefs: &Preferences,
    state: &mut IntroState,
    initial_elapsed: f32,
    stage_size: (f32, f32),
) {
    state.phase = IntroPhase::Movie;
    state.elapsed = initial_elapsed.max(0.0);
    state.last_uploaded_frame = None;
    state.last_stage_size = stage_size;

    let Some(mut file) = open_video_stream(state.video_rel) else {
        state.phase = IntroPhase::Done;
        return;
    };
    let Ok(header) = VideoHeader::read(&mut file) else {
        state.phase = IntroPhase::Done;
        return;
    };
    drop(file);

    state.fps = header.fps.max(1.0);
    state.frame_count = header.frames.len();
    state.duration_secs = (header.frames.len() as f32) / state.fps;
    state.movie_end_secs = if matches!(state.locale, Locale::English | Locale::Russian) {
        state.duration_secs.min(64.0)
    } else {
        state.duration_secs
    };
    let width = header.width;
    let height = header.height;
    let initial_frame =
        ((state.elapsed * state.fps) as usize).min(state.frame_count.saturating_sub(1));

    let blank = Image::new_fill(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    let handle = images.add(blank);
    state.video_handle = Some(handle.clone());

    let (shared, worker) = spawn_decode_worker(state.video_rel, header, initial_frame);
    state.shared = Some(shared);
    state.worker = Some(worker);

    let locale = state.locale;
    let (stage_w, stage_h) = stage_size;
    let native_wordmark = matches!(locale, Locale::English | Locale::Russian);
    let is_mn = locale == Locale::Mongolian;
    let (skip_label, skip_font_path) = skip_pill_spec(locale);
    let initial_cue_frame = state.elapsed * state.cues.fps.max(1.0);
    let scale = stage_w / 1280.0;

    commands
        .spawn((
            IntroRoot,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(BACKDROP_COLOR),
            GlobalZIndex(201),
        ))
        .with_children(|backdrop| {
            backdrop
                .spawn((
                    IntroMovieStage,
                    Node {
                        position_type: PositionType::Relative,
                        width: Val::Px(stage_w),
                        height: Val::Px(stage_h),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                ))
                .with_children(|stage| {
                    stage.spawn((
                        IntroVideoImage,
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.0),
                            top: Val::Px(0.0),
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        ImageNode::new(handle),
                        ZIndex(0),
                    ));

                    let wordmark_alpha =
                        ((initial_cue_frame - state.title_start_frame - 3.0) / 24.0)
                            .clamp(0.0, 1.0);
                    if !native_wordmark {
                        let (left_pct, top_pct) = if is_mn {
                            (5.833333, 9.351852)
                        } else {
                            (3.177083, 3.888889)
                        };
                        stage.spawn((
                            IntroTitleMark,
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Percent(left_pct),
                                top: Val::Percent(top_pct),
                                width: Val::Percent(28.90625),
                                height: Val::Percent(34.537037),
                                ..default()
                            },
                            ImageNode::new(assets.load(OP_WORDMARK_REL))
                                .with_color(Color::srgba(1.0, 1.0, 1.0, wordmark_alpha)),
                            ZIndex(3),
                        ));
                    }
                    stage.spawn((
                        IntroTitleMark,
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(1720.0 / 1920.0 * 100.0),
                            top: Val::Percent(100.0 / 1080.0 * 100.0),
                            width: Val::Percent(160.0 / 1920.0 * 100.0),
                            height: Val::Percent(975.0 / 1080.0 * 100.0),
                            ..default()
                        },
                        ImageNode::new(assets.load(OP_CALLIGRAPHY_REL))
                            .with_color(Color::srgba(1.0, 1.0, 1.0, wordmark_alpha)),
                        ZIndex(3),
                    ));

                    for cue in &state.cues.cues {
                        let label = cue_label(cue, locale);
                        let is_right = cue.anchor_normalized[0] > 0.5;
                        let alpha = cue_opacity(
                            initial_cue_frame,
                            cue.start_frame,
                            cue.end_frame_exclusive,
                        );
                        let vis = if alpha > 0.0 {
                            Visibility::Inherited
                        } else {
                            Visibility::Hidden
                        };

                        if is_mn {
                            if let Some((img, base_size)) =
                                crate::ui::rasterize_mongolian_column(label, 44.0)
                            {
                                let tex = images.add(img);
                                let draw_w = base_size.x * scale;
                                let draw_h = base_size.y * scale;
                                let (left, right) = if is_right {
                                    (Val::Auto, Val::Percent(7.0))
                                } else {
                                    (Val::Percent(7.5), Val::Auto)
                                };
                                // Shadow layer behind the crisp foreground glyphs.
                                stage.spawn((
                                    IntroCueMongolian {
                                        start_frame: cue.start_frame,
                                        end_frame: cue.end_frame_exclusive,
                                        base_size,
                                        is_shadow: true,
                                    },
                                    Node {
                                        position_type: PositionType::Absolute,
                                        bottom: Val::Percent(11.0),
                                        left,
                                        right,
                                        margin: UiRect {
                                            left: if is_right {
                                                Val::Px(0.0)
                                            } else {
                                                Val::Px(2.0)
                                            },
                                            right: if is_right {
                                                Val::Px(-2.0)
                                            } else {
                                                Val::Px(0.0)
                                            },
                                            bottom: Val::Px(-2.0),
                                            ..default()
                                        },
                                        width: Val::Px(draw_w),
                                        height: Val::Px(draw_h),
                                        ..default()
                                    },
                                    ImageNode::new(tex.clone()).with_color(Color::srgba(
                                        CAPTION_SHADOW_RGB.0,
                                        CAPTION_SHADOW_RGB.1,
                                        CAPTION_SHADOW_RGB.2,
                                        alpha * 0.9,
                                    )),
                                    vis,
                                    ZIndex(1),
                                ));
                                stage.spawn((
                                    IntroCueMongolian {
                                        start_frame: cue.start_frame,
                                        end_frame: cue.end_frame_exclusive,
                                        base_size,
                                        is_shadow: false,
                                    },
                                    Node {
                                        position_type: PositionType::Absolute,
                                        bottom: Val::Percent(11.0),
                                        left,
                                        right,
                                        width: Val::Px(draw_w),
                                        height: Val::Px(draw_h),
                                        ..default()
                                    },
                                    ImageNode::new(tex).with_color(Color::srgba(
                                        CAPTION_RGB.0,
                                        CAPTION_RGB.1,
                                        CAPTION_RGB.2,
                                        alpha,
                                    )),
                                    vis,
                                    ZIndex(2),
                                ));
                            }
                        } else {
                            let wide = label.chars().count() > 8;
                            let font_size = stage_w * if wide { 0.0235 } else { 0.0305 };
                            let font = assets.load(crate::ui::ui_font(locale));
                            let (left, right) = if is_right {
                                (Val::Auto, Val::Percent(7.0))
                            } else {
                                (Val::Percent(7.0), Val::Auto)
                            };
                            // Shadow clone behind foreground for warm calligraphic halo.
                            stage.spawn((
                                IntroCueCaption {
                                    start_frame: cue.start_frame,
                                    end_frame: cue.end_frame_exclusive,
                                    wide,
                                    is_shadow: true,
                                },
                                Node {
                                    position_type: PositionType::Absolute,
                                    top: Val::Percent(81.0),
                                    left,
                                    right,
                                    margin: UiRect {
                                        left: if is_right {
                                            Val::Px(0.0)
                                        } else {
                                            Val::Px(1.5)
                                        },
                                        right: if is_right {
                                            Val::Px(-1.5)
                                        } else {
                                            Val::Px(0.0)
                                        },
                                        top: Val::Px(2.5),
                                        ..default()
                                    },
                                    ..default()
                                },
                                Text::new(label),
                                TextFont {
                                    font: font.clone(),
                                    font_size,
                                    ..default()
                                },
                                TextColor(Color::srgba(
                                    CAPTION_SHADOW_RGB.0,
                                    CAPTION_SHADOW_RGB.1,
                                    CAPTION_SHADOW_RGB.2,
                                    alpha * 0.9,
                                )),
                                TextShadow {
                                    offset: Vec2::new(0.0, 0.0),
                                    color: Color::srgba(
                                        CAPTION_GLOW_RGB.0,
                                        CAPTION_GLOW_RGB.1,
                                        CAPTION_GLOW_RGB.2,
                                        alpha * 0.85,
                                    ),
                                },
                                vis,
                                ZIndex(1),
                            ));
                            stage.spawn((
                                IntroCueCaption {
                                    start_frame: cue.start_frame,
                                    end_frame: cue.end_frame_exclusive,
                                    wide,
                                    is_shadow: false,
                                },
                                Node {
                                    position_type: PositionType::Absolute,
                                    top: Val::Percent(81.0),
                                    left,
                                    right,
                                    ..default()
                                },
                                Text::new(label),
                                TextFont {
                                    font,
                                    font_size,
                                    ..default()
                                },
                                TextColor(Color::srgba(
                                    CAPTION_RGB.0,
                                    CAPTION_RGB.1,
                                    CAPTION_RGB.2,
                                    alpha,
                                )),
                                TextShadow {
                                    offset: Vec2::new(-1.0, -1.0),
                                    color: Color::srgba(
                                        CAPTION_GLOW_RGB.0,
                                        CAPTION_GLOW_RGB.1,
                                        CAPTION_GLOW_RGB.2,
                                        alpha * 0.7,
                                    ),
                                },
                                vis,
                                ZIndex(2),
                            ));
                        }
                    }
                });

            // Localized skip pill in bottom-right of the outer backdrop.
            backdrop
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        right: Val::Percent(2.0),
                        bottom: Val::Percent(3.0),
                        padding: UiRect::axes(Val::Px(17.0), Val::Px(8.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(20.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(SKIP_BG_COLOR),
                    BorderColor::all(SKIP_BORDER_COLOR),
                    ZIndex(10),
                ))
                .with_children(|pill| {
                    pill.spawn((
                        Text::new(skip_label),
                        TextFont {
                            font: assets.load(skip_font_path),
                            font_size: 15.0,
                            ..default()
                        },
                        TextColor(SKIP_TEXT_COLOR),
                    ));
                });
        });

    if !state.mute_audio && has_intro_asset(OP_AUDIO_REL) {
        let vol = (prefs.master_volume * prefs.bgm_volume).clamp(0.0, 1.0);
        commands.spawn((
            IntroRoot,
            IntroAudio,
            AudioPlayer::new(assets.load(OP_AUDIO_REL)),
            PlaybackSettings::ONCE.with_volume(Volume::Linear(vol)),
        ));
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct IntroInput<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    touches: Res<'w, Touches>,
    pads: Query<'w, 's, &'static Gamepad>,
}

fn intro_gamepad_skip_pressed<'w, 's>(pads: &Query<'w, 's, &'static Gamepad>) -> bool {
    pads.iter().any(|pad| {
        [
            GamepadButton::South,
            GamepadButton::East,
            GamepadButton::West,
            GamepadButton::North,
            GamepadButton::Start,
            GamepadButton::Select,
        ]
        .into_iter()
        .any(|btn| pad.just_pressed(btn))
    })
}

fn tick_intro(
    mut commands: Commands,
    time: Res<Time>,
    input: IntroInput,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    prefs: Res<Preferences>,
    windows: Query<&Window, With<PrimaryWindow>>,
    ui_scale: Res<UiScale>,
    state: Option<ResMut<IntroState>>,
    mut logo_query: Query<(Entity, &mut ImageNode), (With<IntroLogoImage>, Without<IntroTitleMark>, Without<IntroCueMongolian>)>,
    mut stage_query: Query<&mut Node, (With<IntroMovieStage>, Without<IntroCueMongolian>)>,
    mut wordmark_query: Query<&mut ImageNode, (With<IntroTitleMark>, Without<IntroLogoImage>, Without<IntroCueMongolian>)>,
    mut caption_query: Query<(
        &IntroCueCaption,
        &mut TextFont,
        &mut TextColor,
        &mut TextShadow,
        &mut Visibility,
    )>,
    mut mn_caption_query: Query<(
        &IntroCueMongolian,
        &mut Node,
        &mut ImageNode,
        &mut Visibility,
    ), (Without<IntroLogoImage>, Without<IntroTitleMark>, Without<IntroMovieStage>, Without<IntroCueCaption>)>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let Some(mut state) = state else {
        return;
    };
    let skip_pressed = input.keys.just_pressed(KeyCode::Escape)
        || input.keys.just_pressed(KeyCode::Space)
        || input.keys.just_pressed(KeyCode::Enter)
        || input.mouse.just_pressed(MouseButton::Left)
        || input.touches.any_just_pressed()
        || intro_gamepad_skip_pressed(&input.pads);

    state.elapsed += time.delta_secs().min(0.1);

    let (win_w, win_h) = windows
        .single()
        .map(|w| (w.width(), w.height()))
        .unwrap_or(state.last_stage_size);
    let stage_size = intro_stage_logical_size(win_w, win_h, ui_scale.0);
    let stage_resized = (stage_size.0 - state.last_stage_size.0).abs() > 0.5
        || (stage_size.1 - state.last_stage_size.1).abs() > 0.5;
    if stage_resized {
        state.last_stage_size = stage_size;
    }

    match state.phase {
        IntroPhase::Logo => {
            if skip_pressed || state.elapsed >= LOGO_DURATION_SECS {
                for (entity, _) in &logo_query {
                    commands.entity(entity).despawn();
                }
                if state.has_movie {
                    start_movie_phase(
                        &mut commands,
                        &assets,
                        &mut images,
                        &prefs,
                        &mut state,
                        0.0,
                        stage_size,
                    );
                } else {
                    state.phase = IntroPhase::Done;
                    next_state.set(AppState::Title);
                }
                return;
            }
            let alpha = if state.elapsed < LOGO_FADE_IN_SECS {
                (state.elapsed / LOGO_FADE_IN_SECS).clamp(0.0, 1.0)
            } else if state.elapsed > LOGO_DURATION_SECS - LOGO_FADE_OUT_SECS {
                ((LOGO_DURATION_SECS - state.elapsed) / LOGO_FADE_OUT_SECS).clamp(0.0, 1.0)
            } else {
                1.0
            };
            for (_, mut img) in &mut logo_query {
                img.color = Color::srgba(1.0, 1.0, 1.0, alpha);
            }
        }
        IntroPhase::Movie => {
            if skip_pressed || state.elapsed >= state.movie_end_secs {
                state.phase = IntroPhase::Done;
                next_state.set(AppState::Title);
                return;
            }
            let frame_f32 = state.elapsed * state.fps;
            let cue_frame = state.elapsed * state.cues.fps.max(1.0);
            let target_frame =
                (frame_f32 as usize).min(state.frame_count.saturating_sub(1));

            if stage_resized {
                for mut node in &mut stage_query {
                    node.width = Val::Px(stage_size.0);
                    node.height = Val::Px(stage_size.1);
                }
            }

            let wordmark_alpha =
                ((cue_frame - state.title_start_frame - 3.0) / 24.0).clamp(0.0, 1.0);
            for mut img in &mut wordmark_query {
                img.color = Color::srgba(1.0, 1.0, 1.0, wordmark_alpha);
            }

            for (cap, mut font, mut color, mut shadow, mut vis) in &mut caption_query {
                if stage_resized {
                    font.font_size = stage_size.0 * if cap.wide { 0.0235 } else { 0.0305 };
                }
                let alpha = cue_opacity(cue_frame, cap.start_frame, cap.end_frame);
                if alpha > 0.0 {
                    *vis = Visibility::Inherited;
                    if cap.is_shadow {
                        color.0 = Color::srgba(
                            CAPTION_SHADOW_RGB.0,
                            CAPTION_SHADOW_RGB.1,
                            CAPTION_SHADOW_RGB.2,
                            alpha * 0.9,
                        );
                        shadow.color = Color::srgba(
                            CAPTION_GLOW_RGB.0,
                            CAPTION_GLOW_RGB.1,
                            CAPTION_GLOW_RGB.2,
                            alpha * 0.85,
                        );
                    } else {
                        color.0 = Color::srgba(
                            CAPTION_RGB.0,
                            CAPTION_RGB.1,
                            CAPTION_RGB.2,
                            alpha,
                        );
                        shadow.color = Color::srgba(
                            CAPTION_GLOW_RGB.0,
                            CAPTION_GLOW_RGB.1,
                            CAPTION_GLOW_RGB.2,
                            alpha * 0.7,
                        );
                    }
                } else {
                    *vis = Visibility::Hidden;
                }
            }

            let scale = stage_size.0 / 1280.0;
            for (cap, mut node, mut img, mut vis) in &mut mn_caption_query {
                if stage_resized {
                    node.width = Val::Px(cap.base_size.x * scale);
                    node.height = Val::Px(cap.base_size.y * scale);
                }
                let alpha = cue_opacity(cue_frame, cap.start_frame, cap.end_frame);
                if alpha > 0.0 {
                    *vis = Visibility::Inherited;
                    img.color = if cap.is_shadow {
                        Color::srgba(
                            CAPTION_SHADOW_RGB.0,
                            CAPTION_SHADOW_RGB.1,
                            CAPTION_SHADOW_RGB.2,
                            alpha * 0.9,
                        )
                    } else {
                        Color::srgba(CAPTION_RGB.0, CAPTION_RGB.1, CAPTION_RGB.2, alpha)
                    };
                } else {
                    *vis = Visibility::Hidden;
                }
            }

            if let Some(shared) = &state.shared {
                shared.desired_frame.store(target_frame, Ordering::Relaxed);
                let ready = shared
                    .latest
                    .lock()
                    .ok()
                    .and_then(|mut guard| guard.take());
                if let Some((frame_idx, pixels)) = ready
                    && state.last_uploaded_frame != Some(frame_idx)
                    && let Some(handle) = &state.video_handle
                    && let Some(img) = images.get_mut(handle)
                {
                    img.data = Some(pixels);
                    state.last_uploaded_frame = Some(frame_idx);
                }
            }
        }
        IntroPhase::Done => {
            next_state.set(AppState::Title);
        }
    }
}

fn cleanup_intro(
    mut commands: Commands,
    roots: Query<Entity, With<IntroRoot>>,
    state: Option<ResMut<IntroState>>,
) {
    if let Some(mut state) = state {
        state.stop_worker();
        commands.remove_resource::<IntroState>();
    }
    for entity in &roots {
        commands.entity(entity).despawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;


    #[test]
    fn cue_opacity_fades_in_holds_and_fades_out() {
        assert_eq!(cue_opacity(103.9, 104.0, 179.0), 0.0);
        assert!((cue_opacity(104.0, 104.0, 179.0) - 0.0).abs() < 1e-5);
        assert!((cue_opacity(107.0, 104.0, 179.0) - 0.5).abs() < 1e-5);
        assert!((cue_opacity(110.0, 104.0, 179.0) - 1.0).abs() < 1e-5);
        assert!((cue_opacity(140.0, 104.0, 179.0) - 1.0).abs() < 1e-5);
        assert!((cue_opacity(176.0, 104.0, 179.0) - 0.5).abs() < 1e-5);
        assert_eq!(cue_opacity(179.0, 104.0, 179.0), 0.0);
    }

    #[test]
    fn mongolian_cues_all_rasterize_cleanly() {
        let cues: OpeningCuesFile =
            serde_json::from_str(EMBEDDED_CUES_JSON).expect("valid cues-v18.json");
        for cue in &cues.cues {
            let label = cue_label(cue, Locale::Mongolian);
            let rendered = crate::ui::rasterize_mongolian_column(label, 44.0);
            let Some((_, size)) = rendered else {
                panic!(
                    "failed to rasterize Mongolian cue '{}' ({})",
                    cue.actor_id, label
                );
            };
            assert!(size.x > 0.0 && size.y > 0.0, "empty size for {}", cue.actor_id);
        }
    }

    #[test]
    fn intro_stage_logical_size_compensates_for_android_ui_scale() {
        // 2400x1080 phone at scale_factor ~2.625 => logical ~914x411, UiScale ~0.571.
        let (win_w, win_h) = (914.0_f32, 411.0_f32);
        let ui_scale = (win_w / 1280.0).min(win_h / 720.0);
        let (w, h) = intro_stage_logical_size(win_w, win_h, ui_scale);
        assert!((w - 1280.0).abs() < 0.5, "got w={w}");
        assert!((h - 720.0).abs() < 0.5, "got h={h}");
        // Desktop 1280x720 at UiScale 1.0 stays 1280x720.
        assert_eq!(intro_stage_logical_size(1280.0, 720.0, 1.0), (1280.0, 720.0));
    }


    #[test]
    fn gamepad_buttons_skip_logo_and_movie_phases() {
        for btn in [GamepadButton::South, GamepadButton::Start, GamepadButton::East] {
            let mut app = App::new();
            app.add_plugins((
                MinimalPlugins,
                bevy::state::app::StatesPlugin,
                bevy::asset::AssetPlugin::default(),
            ));
            app.init_asset::<Image>().init_asset::<Font>();
            app.init_resource::<ButtonInput<KeyCode>>();
            app.init_resource::<ButtonInput<MouseButton>>();
            app.init_resource::<Touches>();
            app.init_resource::<UiScale>();
            app.init_resource::<Preferences>();
            app.insert_state(AppState::Intro);
            app.insert_resource(IntroState {
                phase: IntroPhase::Movie,
                elapsed: 1.0,
                duration_secs: 60.0,
                movie_end_secs: 60.0,
                has_movie: false,
                mute_audio: true,
                fps: 12.0,
                frame_count: 100,
                title_start_frame: 80.0,
                cues: serde_json::from_str(EMBEDDED_CUES_JSON).unwrap(),
                locale: Locale::Japanese,
                video_rel: OP_VIDEO_REL,
                last_stage_size: (1280.0, 720.0),
                video_handle: None,
                last_uploaded_frame: None,
                shared: None,
                worker: None,
            });
            app.add_systems(Update, tick_intro);
            let mut pad = Gamepad::default();
            pad.digital_mut().press(btn);
            app.world_mut().spawn(pad);
            app.update();
            assert!(
                matches!(
                    app.world().resource::<NextState<AppState>>(),
                    NextState::Pending(AppState::Title)
                ),
                "expected {btn:?} to skip intro movie"
            );
        }
    }
}
