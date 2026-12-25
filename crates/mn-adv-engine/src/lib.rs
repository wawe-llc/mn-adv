#![allow(clippy::too_many_arguments, clippy::type_complexity)]

use bevy::{
    asset::{AssetMetaCheck, AssetPlugin},
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    window::WindowResolution,
};

// In packed releases these assets exist only inside the authenticated container.
// In ordinary/web builds keep the existing compile-time resources unchanged.
#[macro_use]
mod resource_macros;

#[cfg(all(feature = "packed-assets", not(target_arch = "wasm32")))]
mod packed_assets;

mod achievement;
mod iap;
#[cfg(not(target_arch = "wasm32"))]
pub mod console_atlas;
#[cfg(not(target_arch = "wasm32"))]
pub mod console_export;
#[cfg(not(target_arch = "wasm32"))]
pub use console_export::export_console_bundle_to_path;
mod english;
mod russian;
#[cfg(not(any(
    target_arch = "wasm32",
    target_os = "android",
    target_os = "ios",
    feature = "mac-app-store"
)))]
mod mesh_avatar;
#[cfg(not(any(
    target_arch = "wasm32",
    target_os = "android",
    target_os = "ios",
    feature = "mac-app-store"
)))]
mod baked_actors;
#[cfg(any(target_arch = "wasm32", test))]
mod baked_actors_web;
mod build_mode;
mod model;
mod save;
#[cfg(all(feature = "mac-app-store", any(feature = "steam", feature = "demo")))]
compile_error!("Feature `mac-app-store` is mutually exclusive with `steam` and `demo`.");

#[cfg(all(feature = "steam", not(target_arch = "wasm32")))]
mod cloud_sync;
#[cfg(all(feature = "steam", not(target_arch = "wasm32")))]
mod steam;
#[cfg(all(feature = "steam", not(target_arch = "wasm32")))]
mod steam_cloud;
#[cfg(not(target_arch = "wasm32"))]
mod intro;
#[cfg(not(target_arch = "wasm32"))]
mod mobile_gamepad;
mod traditional;
mod ui;
#[cfg(target_os = "windows")]
mod window_compat;
#[cfg(target_os = "windows")]
mod proton_compat;
use model::GameLibrary;
use save::{Preferences, SaveStore};
use ui::GameUiPlugin;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    Intro,
    #[default]
    Title,
    Playing,
    Credits,
}

#[cfg(target_os = "ios")]
#[unsafe(no_mangle)]
pub extern "C" fn mn_adv_ios_main() {
    main();
}

#[cfg(all(target_os = "macos", feature = "mac-app-store"))]
#[unsafe(no_mangle)]
pub extern "C" fn mn_adv_macos_main() {
    main();
}

#[bevy::prelude::bevy_main]
pub fn main() {
    #[cfg(all(feature = "steam", not(target_arch = "wasm32")))]
    if steam::restart_app_if_necessary() {
        std::process::exit(0);
    }
    #[cfg(all(feature = "packed-assets", not(target_arch = "wasm32")))]
    packed_assets::initialize();
    #[allow(unused_mut)]
    let mut store = SaveStore::default();
    #[cfg(all(feature = "steam", not(target_arch = "wasm32")))]
    let steam = steam::SteamIntegration::initialize(&mut store);
    let mut app = App::new();
    #[cfg(all(feature = "packed-assets", not(target_arch = "wasm32")))]
    packed_assets::register(&mut app);
    let plugins = DefaultPlugins.build();
    #[cfg(target_os = "windows")]
    let wine = proton_compat::is_wine();
    #[cfg(target_os = "windows")]
    let plugins = proton_compat::configure_plugins(plugins, wine);
    #[cfg(any(
        target_os = "android",
        target_os = "ios",
        all(target_os = "macos", feature = "mac-app-store")
    ))]
    let plugins = plugins.disable::<bevy::gilrs::GilrsPlugin>();
    app
        .add_plugins(
            plugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: build_mode::window_title().into(),
                        mode: if cfg!(target_os = "ios") {
                            bevy::window::WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
                        } else {
                            bevy::window::WindowMode::Windowed
                        },
                        resolution: initial_window_resolution(),
                        resizable: true,
                        prefers_home_indicator_hidden: cfg!(target_os = "ios"),
                        prefers_status_bar_hidden: cfg!(target_os = "ios"),
                        preferred_screen_edges_deferring_system_gestures: if cfg!(target_os = "ios") {
                            bevy::window::ScreenEdge::Bottom
                        } else {
                            bevy::window::ScreenEdge::None
                        },
                        canvas: Some("#bevy".into()),
                        fit_canvas_to_parent: true,
                        prevent_default_event_handling: false,
                        ..default()
                    }),
                    ..default()
                })
                .set(AssetPlugin {
                    file_path: asset_root(),
                    meta_check: AssetMetaCheck::Never,
                    ..default()
                }),
        )
        .insert_state({
            #[cfg(not(target_arch = "wasm32"))]
            {
                if intro::should_play_on_launch() {
                    AppState::Intro
                } else {
                    AppState::Title
                }
            }
            #[cfg(target_arch = "wasm32")]
            {
                AppState::Title
            }
        })
        .init_resource::<GameLibrary>()
        .insert_resource(model::Session::new(
            model::default_project_locale(),
            model::project_start_script(),
        ))
        .insert_resource(store)
        .init_resource::<Preferences>()
        .add_plugins(GameUiPlugin)
        .add_systems(
            Startup,
            (
                |mut commands: Commands| {
                    #[cfg(any(target_os = "android", target_os = "ios"))]
                    commands.spawn((Camera2d, IsDefaultUiCamera, Msaa::Off));
                    #[cfg(not(any(target_os = "android", target_os = "ios")))]
                    commands.spawn((Camera2d, IsDefaultUiCamera));
                },
                smoke_start_game,
            ),
        )
        .add_systems(Update, capture_smoke_screenshot);
    #[cfg(target_os = "windows")]
    app.add_plugins(window_compat::WindowSurfaceCompatPlugin);
    #[cfg(target_os = "windows")]
    if wine {
        app.add_plugins(proton_compat::ProtonInputPlugin);
    }
    #[cfg(any(
        target_os = "android",
        target_os = "ios",
        all(target_os = "macos", feature = "mac-app-store")
    ))]
    app.add_plugins(mobile_gamepad::MobileGamepadPlugin);
    #[cfg(not(target_arch = "wasm32"))]
    app.add_plugins(intro::IntroPlugin);
    #[cfg(not(any(
        target_arch = "wasm32",
        target_os = "android",
        target_os = "ios",
        feature = "mac-app-store"
    )))]
    app.add_plugins(mesh_avatar::GameMeshAvatarPlugin);
    #[cfg(target_arch = "wasm32")]
    app.add_plugins(baked_actors_web::WebBakedActorsPlugin);
    #[cfg(all(feature = "steam", not(target_arch = "wasm32")))]
    app.insert_resource(steam.ui_status())
        .insert_non_send_resource(steam)
        .add_systems(Update, steam::tick)
        .add_systems(Last, steam::flush_on_exit);
    app.run();
}

fn parse_window_size(raw: &str) -> Option<(u32, u32)> {
    let (w, h) = raw.trim().split_once(['x', 'X'])?;
    let width = w.trim().parse::<u32>().ok()?;
    let height = h.trim().parse::<u32>().ok()?;
    if (640..=3840).contains(&width) && (360..=2160).contains(&height) {
        Some((width, height))
    } else {
        None
    }
}

pub(crate) fn initial_window_size_override() -> Option<(u32, u32)> {
    if let Ok(raw) = std::env::var("MN_ADV_WINDOW_SIZE")
        && let Some(size) = parse_window_size(&raw)
    {
        return Some(size);
    }
    build_mode::is_steam_deck().then_some((1280, 800))
}

fn initial_window_resolution() -> WindowResolution {
    let (w, h) = initial_window_size_override().unwrap_or((1280, 720));
    WindowResolution::new(w, h)
}

fn smoke_start_game(mut next: ResMut<NextState<AppState>>) {
    if std::env::var_os("MN_ADV_START_GAME").is_some() {
        next.set(AppState::Playing)
    }
}

fn capture_smoke_screenshot(
    mut commands: Commands,
    time: Res<Time>,
    mut elapsed: Local<f32>,
    mut done: Local<bool>,
) {
    if *done {
        if std::env::var_os("MN_ADV_EXIT_AFTER_SCREENSHOT").is_some() {
            *elapsed += time.delta_secs();
            let delay = std::env::var("MN_ADV_SCREENSHOT_DELAY")
                .ok()
                .and_then(|value| value.parse::<f32>().ok())
                .unwrap_or(4.0);
            if *elapsed > delay + 1.0 {
                commands.write_message(AppExit::Success);
            }
        }
        return;
    }
    let Ok(path) = std::env::var("MN_ADV_SCREENSHOT") else {
        return;
    };
    *elapsed += time.delta_secs();
    let delay = std::env::var("MN_ADV_SCREENSHOT_DELAY")
        .ok()
        .and_then(|value| value.parse::<f32>().ok())
        .unwrap_or(4.0);
    if *elapsed > delay {
        *done = true;
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
    }
}

#[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
fn asset_root() -> String {
    ".".into()
}

#[cfg(any(
    test,
    all(not(target_arch = "wasm32"), not(target_os = "android"), not(target_os = "ios"))
))]
fn resolve_asset_root_from_exe_dir(dir: &std::path::Path) -> Option<std::path::PathBuf> {
    if dir.join("game.toml").is_file() || dir.join("assets").is_dir() {
        return Some(dir.to_path_buf());
    }
    // `.app/Contents/MacOS/` -> `.app/Contents/Resources/`
    if let Some(resources) = dir.parent().map(|p| p.join("Resources"))
        && (resources.join("game.toml").is_file() || resources.join("assets").is_dir())
    {
        return Some(resources);
    }
    // Sibling bundle layout: `root/assets` beside `root/App.app/Contents/MacOS/`
    if let Some(root) = dir.parent().and_then(|p| p.parent()).and_then(|p| p.parent())
        && (root.join("game.toml").is_file() || root.join("assets").is_dir())
    {
        return Some(root.to_path_buf());
    }
    None
}

#[cfg(all(not(target_arch = "wasm32"), not(target_os = "android"), not(target_os = "ios")))]
fn asset_root() -> String {
    #[cfg(feature = "packed-assets")]
    {
        std::env::current_exe()
            .unwrap()
            .parent()
            .unwrap()
            .to_string_lossy()
            .into_owned()
    }
    #[cfg(not(feature = "packed-assets"))]
    {
        if let Ok(path) = std::env::var("MN_ADV_ASSET_ROOT") {
            return path;
        }
        if let Ok(exe) = std::env::current_exe() {
            if let Some(resolved) = exe.parent().and_then(resolve_asset_root_from_exe_dir) {
                return resolved.to_string_lossy().into_owned();
            }
            if let Ok(real_exe) = exe.canonicalize()
                && let Some(resolved) = real_exe.parent().and_then(resolve_asset_root_from_exe_dir)
            {
                return resolved.to_string_lossy().into_owned();
            }
        }
        let dev = std::path::Path::new(model::project_root_dev());
        if dev.is_dir() {
            return dev
                .canonicalize()
                .unwrap_or_else(|_| dev.to_path_buf())
                .to_string_lossy()
                .into_owned();
        }
        let fallback = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples/mongolian-wind-demo");
        fallback
            .canonicalize()
            .unwrap_or(fallback)
            .to_string_lossy()
            .into_owned()
    }
}

#[cfg(test)]
mod window_size_tests {
    use super::{parse_window_size, resolve_asset_root_from_exe_dir};

    #[test]
    fn parses_valid_window_sizes_and_rejects_invalid() {
        assert_eq!(parse_window_size("1280x800"), Some((1280, 800)));
        assert_eq!(parse_window_size(" 1920X1080 "), Some((1920, 1080)));
        assert_eq!(parse_window_size("320x200"), None);
        assert_eq!(parse_window_size("bad"), None);
        assert_eq!(parse_window_size("1280x"), None);
    }

    #[test]
    fn resolves_asset_root_for_flat_bundle_and_sibling_layouts() {
        let base = std::env::temp_dir().join(format!("mn-adv-asset-root-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);

        let flat = base.join("flat");
        std::fs::create_dir_all(flat.join("assets")).unwrap();
        assert_eq!(resolve_asset_root_from_exe_dir(&flat), Some(flat.clone()));

        let bundle_root = base.join("app");
        let bundle_exe = bundle_root.join("mn-adv.app/Contents/MacOS");
        let bundle_res = bundle_root.join("mn-adv.app/Contents/Resources");
        std::fs::create_dir_all(&bundle_exe).unwrap();
        std::fs::create_dir_all(bundle_res.join("assets")).unwrap();
        assert_eq!(
            resolve_asset_root_from_exe_dir(&bundle_exe),
            Some(bundle_res)
        );

        let sibling_root = base.join("sibling");
        let sibling_exe = sibling_root.join("Game.app/Contents/MacOS");
        std::fs::create_dir_all(&sibling_exe).unwrap();
        std::fs::create_dir_all(sibling_root.join("assets")).unwrap();
        assert_eq!(
            resolve_asset_root_from_exe_dir(&sibling_exe),
            Some(sibling_root)
        );

        let _ = std::fs::remove_dir_all(&base);
    }
}
