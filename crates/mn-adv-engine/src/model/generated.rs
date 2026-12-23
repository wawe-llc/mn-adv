//! Catalogue is embedded in development builds and authenticated/encrypted in packaged builds.
#![allow(non_snake_case)]
#[cfg(not(all(feature="packed-assets",not(target_arch="wasm32"))))]
pub mod raw { include!(concat!(env!("OUT_DIR"),"/project_assets.rs")); }
#[cfg(all(feature="packed-assets",not(target_arch="wasm32")))]
static DATA: std::sync::LazyLock<serde_json::Value> = std::sync::LazyLock::new(|| serde_json::from_slice(&mn_adv_asset_pack::read(std::path::Path::new("catalogue.mnadata")).expect("encrypted catalogue")).expect("catalogue format"));
// Keep the reviewed Ep1 gallery policy without shipping post-demo story scripts.
#[cfg(all(feature="packed-assets",not(target_arch="wasm32")))]
pub fn restore_gallery_scope(library:&mut super::GameLibrary) {
    library.first_chapter_cg_paths=DATA["DEMO_GALLERY_CG"].as_array().expect("CG scope").iter().map(|v|v.as_str().unwrap().to_owned()).collect();
    library.first_chapter_bgm_ids=DATA["DEMO_GALLERY_BGM"].as_array().expect("music scope").iter().map(|v|v.as_str().unwrap().to_owned()).collect();
    library.first_chapter_bgm_ids.insert("崇正学堂校歌".into());
}
#[cfg(all(feature="packed-assets",not(target_arch="wasm32")))]
static BACKGROUNDS_DATA: std::sync::LazyLock<Vec<(&'static str,&'static str)>> = std::sync::LazyLock::new(|| DATA["BACKGROUNDS"].as_array().unwrap().iter().map(|a| (a[0].as_str().unwrap(),a[1].as_str().unwrap())).collect());
pub fn BACKGROUNDS() -> &'static [(&'static str,&'static str)] {
 #[cfg(not(all(feature="packed-assets",not(target_arch="wasm32"))))]
 { raw::BACKGROUNDS }
 #[cfg(all(feature="packed-assets",not(target_arch="wasm32")))]
 { &BACKGROUNDS_DATA }
}
#[cfg(all(feature="packed-assets",not(target_arch="wasm32")))]
static CHARACTERS_DATA: std::sync::LazyLock<Vec<(&'static str,&'static str)>> = std::sync::LazyLock::new(|| DATA["CHARACTERS"].as_array().unwrap().iter().map(|a| (a[0].as_str().unwrap(),a[1].as_str().unwrap())).collect());
pub fn CHARACTERS() -> &'static [(&'static str,&'static str)] {
 #[cfg(not(all(feature="packed-assets",not(target_arch="wasm32"))))]
 { raw::CHARACTERS }
 #[cfg(all(feature="packed-assets",not(target_arch="wasm32")))]
 { &CHARACTERS_DATA }
}
#[cfg(all(feature="packed-assets",not(target_arch="wasm32")))]
static AUDIO_DATA: std::sync::LazyLock<Vec<(&'static str,&'static str)>> = std::sync::LazyLock::new(|| DATA["AUDIO"].as_array().unwrap().iter().map(|a| (a[0].as_str().unwrap(),a[1].as_str().unwrap())).collect());
pub fn AUDIO() -> &'static [(&'static str,&'static str)] {
 #[cfg(not(all(feature="packed-assets",not(target_arch="wasm32"))))]
 { raw::AUDIO }
 #[cfg(all(feature="packed-assets",not(target_arch="wasm32")))]
 { &AUDIO_DATA }
}
#[cfg(all(feature="packed-assets",not(target_arch="wasm32")))]
static SFX_DATA: std::sync::LazyLock<Vec<(&'static str,&'static str)>> = std::sync::LazyLock::new(|| DATA["SFX"].as_array().unwrap().iter().map(|a| (a[0].as_str().unwrap(),a[1].as_str().unwrap())).collect());
pub fn SFX() -> &'static [(&'static str,&'static str)] {
 #[cfg(not(all(feature="packed-assets",not(target_arch="wasm32"))))]
 { raw::SFX }
 #[cfg(all(feature="packed-assets",not(target_arch="wasm32")))]
 { &SFX_DATA }
}
#[cfg(all(feature="packed-assets",not(target_arch="wasm32")))]
static CHARACTER_META_DATA: std::sync::LazyLock<Vec<(&'static str,&'static str,bool)>> = std::sync::LazyLock::new(|| DATA["CHARACTER_META"].as_array().unwrap().iter().map(|a| (a[0].as_str().unwrap(),a[1].as_str().unwrap(),a[2].as_bool().unwrap())).collect());
pub fn CHARACTER_META() -> &'static [(&'static str,&'static str,bool)] {
 #[cfg(not(all(feature="packed-assets",not(target_arch="wasm32"))))]
 { raw::CHARACTER_META }
 #[cfg(all(feature="packed-assets",not(target_arch="wasm32")))]
 { &CHARACTER_META_DATA }
}
#[cfg(all(feature="packed-assets",not(target_arch="wasm32")))]
static CHARACTER_NAMES_DATA: std::sync::LazyLock<Vec<(&'static str,&'static str,&'static str)>> = std::sync::LazyLock::new(|| DATA["CHARACTER_NAMES"].as_array().unwrap().iter().map(|a| (a[0].as_str().unwrap(),a[1].as_str().unwrap(),a[2].as_str().unwrap())).collect());
pub fn CHARACTER_NAMES() -> &'static [(&'static str,&'static str,&'static str)] {
 #[cfg(not(all(feature="packed-assets",not(target_arch="wasm32"))))]
 { raw::CHARACTER_NAMES }
 #[cfg(all(feature="packed-assets",not(target_arch="wasm32")))]
 { &CHARACTER_NAMES_DATA }
}
#[cfg(all(feature="packed-assets",not(target_arch="wasm32")))]
static BGM_NAMES_DATA: std::sync::LazyLock<Vec<(&'static str,&'static str,&'static str)>> = std::sync::LazyLock::new(|| DATA["BGM_NAMES"].as_array().unwrap().iter().map(|a| (a[0].as_str().unwrap(),a[1].as_str().unwrap(),a[2].as_str().unwrap())).collect());
pub fn BGM_NAMES() -> &'static [(&'static str,&'static str,&'static str)] {
 #[cfg(not(all(feature="packed-assets",not(target_arch="wasm32"))))]
 { raw::BGM_NAMES }
 #[cfg(all(feature="packed-assets",not(target_arch="wasm32")))]
 { &BGM_NAMES_DATA }
}
#[cfg(all(feature="packed-assets",not(target_arch="wasm32")))]
static TIPS_DATA: std::sync::LazyLock<Vec<(&'static str,&'static str,&'static str)>> = std::sync::LazyLock::new(|| DATA["TIPS"].as_array().unwrap().iter().map(|a| (a[0].as_str().unwrap(),a[1].as_str().unwrap(),a[2].as_str().unwrap())).collect());
pub fn TIPS() -> &'static [(&'static str,&'static str,&'static str)] {
 #[cfg(not(all(feature="packed-assets",not(target_arch="wasm32"))))]
 { raw::TIPS }
 #[cfg(all(feature="packed-assets",not(target_arch="wasm32")))]
 { &TIPS_DATA }
}
#[cfg(all(feature="packed-assets",not(target_arch="wasm32")))]
static SCRIPTS_DATA: std::sync::LazyLock<Vec<(&'static str,&'static str,&'static str)>> = std::sync::LazyLock::new(|| DATA["SCRIPTS"].as_array().unwrap().iter().map(|a| (a[0].as_str().unwrap(),a[1].as_str().unwrap(),a[2].as_str().unwrap())).collect());
pub fn SCRIPTS() -> &'static [(&'static str,&'static str,&'static str)] {
 #[cfg(not(all(feature="packed-assets",not(target_arch="wasm32"))))]
 { raw::SCRIPTS }
 #[cfg(all(feature="packed-assets",not(target_arch="wasm32")))]
 { &SCRIPTS_DATA }
}
