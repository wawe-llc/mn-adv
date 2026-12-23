use crate::model::{Locale, Session};
use bevy::prelude::*;
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const CURRENT_LOCALE_DEFAULT_VERSION: u8 = 2;
pub const CURRENT_SOUND_DEFAULT_VERSION: u8 = 1;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SkipMode {
    #[default]
    ReadOnly,
    Everything,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ControllerGlyphStyle {
    #[default]
    Auto,
    Xbox,
    PlayStation,
    Nintendo,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ControllerConfirmMode {
    #[default]
    Auto,
    Standard,
    Swapped,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TvSafeZone {
    #[default]
    Off,
    Compact95,
    Console90,
}

impl TvSafeZone {
    pub const fn factor(self) -> f32 {
        match self {
            Self::Off => 1.0,
            Self::Compact95 => 0.95,
            Self::Console90 => 0.90,
        }
    }
}

fn default_true() -> bool {
    true
}

#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub locale: Locale,
    /// True only after an explicit in-game language selection. Steam defaults
    /// must never overwrite that choice, including either Mongolian script.
    pub locale_selected: bool,
    /// Steam has seeded the language once; later launches keep this setting.
    /// Defaults to false for old saves, allowing untouched Chinese defaults to migrate.
    pub steam_locale_initialized: bool,
    /// Xbox/GDK has seeded the language once; later launches keep this setting.
    pub xbox_locale_initialized: bool,
    /// Versioned first-launch default: Japanese as of version 2. Preserve both
    /// explicit player choices and an already initialized Steam language.
    pub locale_default_version: u8,
    /// Versioned one-time migration that restores audible defaults for saves
    /// created by early web builds that persisted every channel at zero.
    pub sound_default_version: u8,
    pub text_speed: f32,
    pub auto_delay: f32,
    pub master_volume: f32,
    pub bgm_volume: f32,
    pub sfx_volume: f32,
    pub voice_volume: f32,
    pub fullscreen: bool,
    /// Index into the 16:9 resolution list exposed by the Rust settings UI.
    pub resolution_index: usize,
    /// Mirrors the six Unity quality tiers (Very Low through Ultra).
    pub quality_index: usize,
    /// Animated portraits (native mesh/bakes and browser baked playback).
    /// Missing in older preferences: preserve the previous enabled behavior.
    pub live2d_enabled: bool,
    pub skip_mode: SkipMode,
    /// Unity's font-size dropdown has Small, Default, Large and Extra Large.
    pub font_size_index: usize,
    /// Global read-state used by mn-adv's default Read Only skip mode.
    pub read_positions: HashSet<String>,
    /// Global platform-style achievement state. Unlike `Session::unlocked`,
    /// this survives starting a new game and importing another save slot.
    pub unlocked_achievements: HashSet<String>,
    /// Global CG/BGM gallery unlock state (`CG/*` and `BGM/*`). Survives
    /// starting a new game, taking different branches, and returning to Title.
    pub unlocked_gallery: HashSet<String>,
    /// Purchased non-consumable store SKUs (e.g. `full_unlock`, `dlc1`..`dlc4`, `season_pass`).
    pub owned_products: HashSet<String>,
    /// Mirrors mn-adv SaveLoadMenu.GlobalState.LastSaveWasQuick so the
    /// title Continue button opens the same load tab as Unity.
    pub last_save_was_quick: bool,
    /// Controller button glyph family override (`Auto` detects by VID / name).
    pub controller_glyphs: ControllerGlyphStyle,
    /// Confirm/Cancel button order override (`Auto` uses East confirm on Switch).
    pub controller_confirm: ControllerConfirmMode,
    /// Shows contextual bottom button prompt legend while gamepad mode is active.
    #[serde(default = "default_true")]
    pub controller_prompts_enabled: bool,
    /// Optional TV overscan safe zone scaling factor (`1.0`, `0.95`, `0.90`).
    pub tv_safe_zone: TvSafeZone,
}

impl Preferences {
    pub fn owns_product_with_paywall(&self, product_id: &str, paywall_enabled: bool) -> bool {
        if !paywall_enabled {
            return true;
        }
        if self.owned_products.contains(product_id) {
            return true;
        }
        matches!(product_id, "dlc1" | "dlc2" | "dlc3" | "dlc4")
            && self.owned_products.contains("season_pass")
    }

    pub fn owns_product(&self, product_id: &str) -> bool {
        self.owns_product_with_paywall(product_id, crate::build_mode::iap_paywall_enabled())
    }
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            locale: Locale::Japanese,
            locale_selected: false,
            steam_locale_initialized: false,
            xbox_locale_initialized: false,
            locale_default_version: 0,
            sound_default_version: 0,
            text_speed: 50.0,
            auto_delay: 2.2,
            master_volume: 1.0,
            bgm_volume: 1.0,
            sfx_volume: 1.0,
            voice_volume: 1.0,
            fullscreen: false,
            // Matches Unity's current/default desktop display mode.
            resolution_index: 2,
            quality_index: 5,
            live2d_enabled: true,
            skip_mode: SkipMode::ReadOnly,
            // Current Unity Settings.json selects the Large preset.
            font_size_index: 2,
            read_positions: HashSet::new(),
            unlocked_achievements: HashSet::new(),
            unlocked_gallery: HashSet::new(),
            owned_products: HashSet::new(),
            last_save_was_quick: false,
            controller_glyphs: ControllerGlyphStyle::Auto,
            controller_confirm: ControllerConfirmMode::Auto,
            controller_prompts_enabled: true,
            tv_safe_zone: TvSafeZone::Off,
        }
    }
}

#[derive(Resource, Default)]
pub struct SaveStore {
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) root: Option<std::path::PathBuf>,
}

impl SaveStore {
    #[cfg(all(feature = "steam", not(target_arch = "wasm32")))]
    pub fn initialize_steam_locale(&self, language: &str) {
        let mut preferences = self.load_preferences();
        if apply_steam_locale_default(&mut preferences, language) {
            self.save_preferences(&preferences);
        }
    }

    #[cfg(all(any(), not(target_arch = "wasm32")))]
    pub fn initialize_xbox_locale(&self, bcp47_locale: &str) {
        let mut preferences = self.load_preferences();
        if apply_xbox_locale_default(&mut preferences, bcp47_locale) {
            self.save_preferences(&preferences);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn directory(&self) -> std::path::PathBuf {
        self.root.clone().unwrap_or_else(base)
    }

    fn write_value(&self, key: &str, value: &str) -> Result<(), String> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let dir = self.directory();
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            return write_atomic(&dir.join(format!("{key}.json")), value);
        }
        #[cfg(target_arch = "wasm32")]
        write(key, value)
    }

    fn read_value(&self, key: &str) -> Result<String, String> {
        #[cfg(not(target_arch = "wasm32"))]
        return std::fs::read_to_string(self.directory().join(format!("{key}.json"))).map_err(|e| e.to_string());
        #[cfg(target_arch = "wasm32")]
        read(key)
    }

    pub fn save(&self, slot: &str, session: &Session) -> Result<(), String> {
        let mut snapshot = session.clone();
        snapshot.save_date_time = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        #[cfg(not(target_arch = "wasm32"))]
        let data = serde_json::to_string_pretty(&snapshot).map_err(|e| e.to_string())?;
        #[cfg(target_arch = "wasm32")]
        let data = encode_web_slot(snapshot)?;
        self.write_value(slot, &data)
    }
    /// Copies the serialized slot verbatim so rolling quick saves keep the
    /// original save date instead of receiving the rotation time.
    pub fn copy(&self, source: &str, target: &str) -> Result<(), String> {
        let raw = self.read_value(source)?;
        #[cfg(target_arch = "wasm32")]
        let raw = compact_legacy_slot(raw);
        self.write_value(target, &raw)
    }
    pub fn load(&self, slot: &str) -> Result<Session, String> {
        let raw = self.read_value(slot)?;
        #[cfg(target_arch = "wasm32")]
        return decode_web_slot(&raw);
        #[cfg(not(target_arch = "wasm32"))]
        serde_json::from_str(&raw).map_err(|e| e.to_string())
    }
    pub fn exists(&self, slot: &str) -> bool {
        self.read_value(slot).is_ok()
    }
    pub fn delete(&self, slot: &str) -> Result<(), String> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let path = self.directory().join(format!("{slot}.json"));
            return match std::fs::remove_file(path) {
                Ok(()) => Ok(()),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(error) => Err(error.to_string()),
            };
        }
        #[cfg(target_arch = "wasm32")]
        delete(slot)
    }
    pub fn save_preferences(&self, preferences: &Preferences) {
        let _ = self.write_value(
            "preferences",
            &serde_json::to_string_pretty(preferences).unwrap(),
        );
    }
    pub fn load_preferences(&self) -> Preferences {
        let Ok(raw) = self.read_value("preferences") else {
            let mut preferences = Preferences::default();
            apply_current_locale_default(&mut preferences);
            apply_current_sound_default(&mut preferences);
            self.save_preferences(&preferences);
            return preferences;
        };
        let mut preferences = serde_json::from_str(&raw).unwrap_or_else(|_| {
            // Compatibility with early Rust builds, which stored just Locale.
            let locale = serde_json::from_str(&raw).unwrap_or_default();
            Preferences {
                locale,
                ..default()
            }
        });
        let locale_changed = apply_current_locale_default(&mut preferences);
        let sound_changed = apply_current_sound_default(&mut preferences);
        if locale_changed || sound_changed {
            self.save_preferences(&preferences);
        }
        preferences
    }
}

// Preserve the ordinary JSON session at the root (including locale, history,
// progress and timestamp). Only the optional rollback timeline is compressed.
// Old clients can still load the current position without the timeline.
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn encode_web_slot(mut session: Session) -> Result<String, String> {
    use base64::{Engine, engine::general_purpose::STANDARD};
    #[derive(Serialize)]
    struct Slot {
        #[serde(flatten)]
        session: Session,
        rollback_z1: String,
    }
    let mut entries = std::mem::take(&mut session.saved_rollback);
    if entries.is_empty() {
        return serde_json::to_string(&session).map_err(|e| e.to_string());
    }
    // When the 401st line trims the first 100 lines, pre-trim snapshots
    // no longer share the current prefix. Store that former window once.
    let mut previous = Vec::new();
    let mut shared = Vec::new();
    for (i, entry) in entries.iter_mut().enumerate().rev() {
        let lines = &mut entry.state.history;
        if entry.shared_history || lines.is_empty() || lines.len() > 400 || lines.len() != entry.history_len {
            continue;
        }
        if previous.is_empty() {
            previous = std::mem::take(lines);
        } else if lines.len() <= previous.len() && lines.iter().zip(&previous)
            .all(|(a,b)| a.speaker == b.speaker && a.text == b.text) {
            lines.clear();
        } else {
            continue; // a distinct branch keeps its own backlog
        }
        shared.push(i);
    }
    let bytes = serde_json::to_vec(&(entries, previous, shared)).map_err(|e| e.to_string())?;
    if bytes.len() > WEB_TIMELINE_LIMIT { return Err("rollback too large".into()); }
    let rollback_z1 = STANDARD.encode(miniz_oxide::deflate::compress_to_vec_zlib(&bytes, 1));
    serde_json::to_string(&Slot { session, rollback_z1 }).map_err(|e| e.to_string())
}

#[cfg(any(target_arch = "wasm32", test))]
const WEB_TIMELINE_LIMIT: usize = 32 * 1024 * 1024;

#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn decode_web_slot(raw: &str) -> Result<Session, String> {
    use base64::{Engine, engine::general_purpose::STANDARD};
    use crate::model::{SavedRollback, HistoryLine};
    #[derive(Deserialize)]
    struct Extra { rollback_z1: Option<String> }
    let mut session: Session = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    if !raw.contains("\"rollback_z1\"") { return Ok(session); }
    let extra: Extra = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    if let Some(encoded) = extra.rollback_z1 {
        let data = STANDARD.decode(encoded).map_err(|e| e.to_string())?;
        let bytes = miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(&data, WEB_TIMELINE_LIMIT)
            .map_err(|_| "invalid rollback data")?;
        let (mut entries, previous, shared): (Vec<SavedRollback>, Vec<HistoryLine>, Vec<usize>) =
            serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        if shared.len() > 64 || previous.len() > 400 { return Err("invalid history size".into()); }
        for i in shared {
            let entry = entries.get_mut(i).ok_or("invalid rollback index")?;
            entry.state.history = previous.get(..entry.history_len).ok_or("invalid history length")?.to_vec();
        }
        session.saved_rollback = entries;
    }
    Ok(session)
}

#[cfg(any(target_arch = "wasm32", test))]
fn compact_legacy_slot(raw: String) -> String {
    if raw.contains("\"saved_rollback\"") && !raw.contains("\"rollback_z1\"")
        && let Ok(session) = decode_web_slot(&raw)
        && let Ok(packed) = encode_web_slot(session)
        && packed.len() < raw.len()
    {
        return packed;
    }
    raw
}

fn apply_current_locale_default(preferences: &mut Preferences) -> bool {
    if preferences.locale_default_version >= CURRENT_LOCALE_DEFAULT_VERSION {
        return false;
    }
    if !preferences.locale_selected && !preferences.steam_locale_initialized && !preferences.xbox_locale_initialized {
        preferences.locale = Locale::Japanese;
    }
    preferences.locale_default_version = CURRENT_LOCALE_DEFAULT_VERSION;
    true
}

#[cfg(any(test, all(feature = "steam", not(target_arch = "wasm32"))))]
fn apply_steam_locale_default(preferences: &mut Preferences, language: &str) -> bool {
    if preferences.steam_locale_initialized {
        return false;
    }
    if !preferences.locale_selected {
        preferences.locale = match language.trim().to_ascii_lowercase().as_str() {
            "japanese" => Locale::Japanese,
            "tchinese" => Locale::TraditionalChinese,
            "schinese" | "sc_schinese" => Locale::Chinese,
            "english" => Locale::English,
            "russian" => Locale::Russian,
            _ => Locale::Japanese,
        };
    }
    preferences.steam_locale_initialized = true;
    true
}

#[cfg(any(test, all(any(), not(target_arch = "wasm32"))))]
pub(crate) fn apply_xbox_locale_default(preferences: &mut Preferences, bcp47_locale: &str) -> bool {
    if preferences.xbox_locale_initialized {
        return false;
    }
    if !preferences.locale_selected {
        let normalized = bcp47_locale.trim().to_ascii_lowercase().replace('_', "-");
        preferences.locale = if normalized == "ja" || normalized.starts_with("ja-") {
            Locale::Japanese
        } else if normalized.starts_with("zh-hant")
            || normalized.starts_with("zh-tw")
            || normalized.starts_with("zh-hk")
            || normalized.starts_with("zh-mo")
        {
            Locale::TraditionalChinese
        } else if normalized == "zh" || normalized.starts_with("zh-") {
            Locale::Chinese
        } else if normalized == "en" || normalized.starts_with("en-") {
            Locale::English
        } else if normalized == "ru" || normalized.starts_with("ru-") {
            Locale::Russian
        } else {
            // Keep the published Japanese fallback for unsupported OS locales.
            Locale::Japanese
        };
    }
    preferences.xbox_locale_initialized = true;
    true
}

fn apply_current_sound_default(preferences: &mut Preferences) -> bool {
    if preferences.sound_default_version >= CURRENT_SOUND_DEFAULT_VERSION {
        return false;
    }
    preferences.master_volume = 1.0;
    preferences.bgm_volume = 1.0;
    preferences.sfx_volume = 1.0;
    preferences.voice_volume = 1.0;
    preferences.sound_default_version = CURRENT_SOUND_DEFAULT_VERSION;
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_long_save_roundtrips_before_and_after_backlog_trim() {
        use crate::model::{SavedRollback, HistoryLine};
        let mut s = Session::new(Locale::Chinese, "stage3");
        let lines: Vec<_> = (0..401).map(|n| HistoryLine {
            speaker: Some("萨仁".into()), text: format!("第{n}行，{}", "藏书室里的谈话。".repeat(7))
        }).collect();
        s.history = lines[100..].to_vec();
        for n in 337..=400 {
            let mut old = Session::new(Locale::Chinese, "stage3");
            old.ip = n;
            old.history = lines[..n].to_vec();
            s.saved_rollback.push(SavedRollback {
                state: Box::new(old), history_len: n, shared_history: false
            });
        }
        s.saved_rollback[7].state.history[0].text = "另一条路线".into();
        let legacy = serde_json::to_string_pretty(&s).unwrap();
        let old_size = legacy.encode_utf16().count();
        let packed = compact_legacy_slot(legacy);
        println!("web storage UTF16: {old_size} -> {}", packed.encode_utf16().count());
        assert!(packed.encode_utf16().count() * 18 < 2_500_000);
        assert!(packed.contains("rollback_z1"));
        let restored = decode_web_slot(&packed).unwrap();
        assert_eq!(serde_json::to_value(restored).unwrap(), serde_json::to_value(&s).unwrap());
        assert_eq!(serde_json::from_str::<Session>(&packed).unwrap().history.len(), 301);
        assert!(decode_web_slot(&packed.replace("rollback_z1\":\"", "rollback_z1\":\"!")).is_err());
    }


    #[test]
    fn steam_first_launch_maps_supported_languages() {
        for (language, expected) in [
            ("japanese", Locale::Japanese),
            ("schinese", Locale::Chinese),
            ("tchinese", Locale::TraditionalChinese),
            ("sc_schinese", Locale::Chinese),
            ("english", Locale::English),
            ("russian", Locale::Russian),
            (" JAPANESE ", Locale::Japanese),
            (" English ", Locale::English),
        ] {
            let mut prefs = Preferences::default();
            apply_current_locale_default(&mut prefs);
            assert!(apply_steam_locale_default(&mut prefs, language));
            assert_eq!(prefs.locale, expected);
            assert!(!prefs.locale_selected);
            assert!(prefs.steam_locale_initialized);
        }
    }

    #[test]
    fn steam_unsupported_language_uses_japanese_not_a_false_translation() {
        for language in ["koreana", "french", "german", "", "unknown"] {
            let mut prefs = Preferences::default();
            apply_steam_locale_default(&mut prefs, language);
            assert_eq!(prefs.locale, Locale::Japanese);
        }
    }

    #[test]
    fn steam_never_overwrites_manual_language_including_legacy_preferences() {
        for locale in [Locale::Chinese, Locale::TraditionalChinese, Locale::Japanese,
            Locale::Mongolian, Locale::MongolianCyrillic, Locale::English, Locale::Russian] {
            let mut prefs = Preferences { locale, locale_selected: true, ..Default::default() };
            apply_current_locale_default(&mut prefs);
            apply_steam_locale_default(&mut prefs, "japanese");
            assert_eq!(prefs.locale, locale);
            assert!(prefs.locale_selected);
        }
    }

    #[test]
    fn steam_default_is_persisted_and_applied_only_once() {
        let mut prefs = Preferences::default();
        apply_current_locale_default(&mut prefs);
        apply_steam_locale_default(&mut prefs, "japanese");
        let mut restored: Preferences = serde_json::from_str(&serde_json::to_string(&prefs).unwrap()).unwrap();
        assert!(!apply_steam_locale_default(&mut restored, "schinese"));
        assert_eq!(restored.locale, Locale::Japanese);
    }

    #[test]
    fn japanese_default_migration_preserves_steam_and_manual_choices() {
        let mut old_default = Preferences {
            locale: Locale::Chinese, locale_default_version: 1, ..Default::default()
        };
        assert!(apply_current_locale_default(&mut old_default));
        assert_eq!(old_default.locale, Locale::Japanese);
        for manual in [false, true] {
            let mut chosen = Preferences {
                locale: Locale::Chinese, locale_default_version: 1,
                locale_selected: manual, steam_locale_initialized: !manual,
                ..Default::default()
            };
            assert!(apply_current_locale_default(&mut chosen));
            assert_eq!(chosen.locale, Locale::Chinese);
        }
    }

    #[test]
    fn steam_upgrades_old_unselected_default_without_touching_progress() {
        let mut prefs: Preferences = serde_json::from_str(
            r#"{"locale":"Chinese","locale_default_version":1,"locale_selected":false,"text_speed":80.0}"#
        ).unwrap();
        prefs.read_positions.insert("Stage1:42".into());
        apply_steam_locale_default(&mut prefs, "japanese");
        assert_eq!(prefs.locale, Locale::Japanese);
        assert_eq!(prefs.text_speed, 80.0);
        assert!(prefs.read_positions.contains("Stage1:42"));
    }

    #[test]
    fn xbox_first_launch_maps_bcp47_locales_and_respects_manual_choice() {
        for (tag, expected) in [
            ("ja-JP", Locale::Japanese),
            ("ja", Locale::Japanese),
            ("zh-CN", Locale::Chinese),
            ("zh-Hans-CN", Locale::Chinese),
            ("zh_SG", Locale::Chinese),
            ("zh-TW", Locale::TraditionalChinese),
            ("zh-Hant-HK", Locale::TraditionalChinese),
            ("zh-MO", Locale::TraditionalChinese),
            ("en-US", Locale::English),
            ("en", Locale::English),
            ("ru-RU", Locale::Russian),
            ("ko-KR", Locale::Japanese),
            ("", Locale::Japanese),
        ] {
            let mut prefs = Preferences::default();
            apply_current_locale_default(&mut prefs);
            assert!(apply_xbox_locale_default(&mut prefs, tag));
            assert_eq!(prefs.locale, expected);
            assert!(!prefs.locale_selected);
            assert!(prefs.xbox_locale_initialized);
            assert!(!apply_xbox_locale_default(&mut prefs, "zh-TW"));
            assert_eq!(prefs.locale, expected);
        }

        let mut manual = Preferences {
            locale: Locale::Mongolian,
            locale_selected: true,
            ..Default::default()
        };
        apply_current_locale_default(&mut manual);
        assert!(apply_xbox_locale_default(&mut manual, "ja-JP"));
        assert_eq!(manual.locale, Locale::Mongolian);
    }

    #[test]
    fn preferences_have_stable_defaults_and_round_trip() {
        let mut prefs = Preferences::default();
        assert!(prefs.live2d_enabled);
        prefs.live2d_enabled = false;
        assert_eq!(prefs.locale, Locale::Japanese);
        prefs.locale = Locale::Japanese;
        prefs.locale_selected = true;
        prefs.locale_default_version = CURRENT_LOCALE_DEFAULT_VERSION;
        prefs.sound_default_version = CURRENT_SOUND_DEFAULT_VERSION;
        prefs.text_speed = 80.0;
        prefs.voice_volume = 0.7;
        prefs.fullscreen = true;
        prefs.resolution_index = 2;
        prefs.quality_index = 4;
        prefs.skip_mode = SkipMode::Everything;
        prefs.font_size_index = 3;
        prefs.read_positions.insert("Stage1:42".into());
        prefs.unlocked_achievements.insert("ACH_CH1_CLEAR".into());
        prefs.last_save_was_quick = true;
        let restored: Preferences =
            serde_json::from_str(&serde_json::to_string(&prefs).unwrap()).unwrap();
        assert_eq!(restored.locale, Locale::Japanese);
        assert!(restored.locale_selected);
        assert_eq!(
            restored.locale_default_version,
            CURRENT_LOCALE_DEFAULT_VERSION
        );
        assert_eq!(
            restored.sound_default_version,
            CURRENT_SOUND_DEFAULT_VERSION
        );
        assert_eq!(restored.text_speed, 80.0);
        assert_eq!(restored.voice_volume, 0.7);
        assert!(restored.fullscreen);
        assert_eq!(restored.resolution_index, 2);
        assert_eq!(restored.quality_index, 4);
        assert!(!restored.live2d_enabled);
        assert_eq!(restored.skip_mode, SkipMode::Everything);
        assert_eq!(restored.font_size_index, 3);
        assert!(restored.read_positions.contains("Stage1:42"));
        assert!(restored.unlocked_achievements.contains("ACH_CH1_CLEAR"));
        assert!(restored.last_save_was_quick);
    }

    #[test]
    fn preferences_without_live2d_field_keep_animations_enabled() {
        let mut old = serde_json::to_value(Preferences::default()).unwrap();
        old.as_object_mut().unwrap().remove("live2d_enabled");
        let restored: Preferences = serde_json::from_value(old).unwrap();
        assert!(restored.live2d_enabled);
    }

    #[test]
    fn old_locale_only_preference_can_be_upgraded() {
        let raw = serde_json::to_string(&Locale::Mongolian).unwrap();
        let locale: Locale = serde_json::from_str(&raw).unwrap();
        let mut prefs = Preferences {
            locale,
            ..default()
        };
        assert!(apply_current_locale_default(&mut prefs));
        assert_eq!(prefs.locale, Locale::Japanese);
        assert!(!prefs.locale_selected);
        assert_eq!(prefs.locale_default_version, CURRENT_LOCALE_DEFAULT_VERSION);
        assert!(!apply_current_locale_default(&mut prefs));
        prefs.master_volume = 0.0;
        prefs.bgm_volume = 0.0;
        prefs.sfx_volume = 0.0;
        prefs.voice_volume = 0.0;
        assert!(apply_current_sound_default(&mut prefs));
        assert_eq!(prefs.sound_default_version, CURRENT_SOUND_DEFAULT_VERSION);
        assert_eq!(prefs.master_volume, 1.0);
        assert_eq!(prefs.bgm_volume, 1.0);
        assert_eq!(prefs.sfx_volume, 1.0);
        assert_eq!(prefs.voice_volume, 1.0);
        assert!(!apply_current_sound_default(&mut prefs));
        assert_eq!(prefs.auto_delay, 2.2);
        assert_eq!(prefs.voice_volume, 1.0);
        assert_eq!(prefs.quality_index, 5);
        assert_eq!(prefs.skip_mode, SkipMode::ReadOnly);
        assert_eq!(prefs.font_size_index, 2);
        assert!(prefs.read_positions.is_empty());
        assert!(prefs.unlocked_achievements.is_empty());
        assert!(!prefs.last_save_was_quick);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn save_metadata_matches_unity_datetime_and_survives_slot_copy() {
        let store = SaveStore::default();
        let source = "__mn_adv_timestamp_test_source";
        let target = "__mn_adv_timestamp_test_target";
        let _ = store.delete(source);
        let _ = store.delete(target);

        store
            .save(source, &Session::new(Locale::Chinese, "Stage1"))
            .unwrap();
        let saved = store.load(source).unwrap();
        assert_eq!(saved.save_date_time.len(), 19);
        assert_eq!(saved.save_date_time.as_bytes()[4], b'-');
        assert_eq!(saved.save_date_time.as_bytes()[7], b'-');
        assert_eq!(saved.save_date_time.as_bytes()[10], b' ');
        assert_eq!(saved.save_date_time.as_bytes()[13], b':');
        assert_eq!(saved.save_date_time.as_bytes()[16], b':');

        store.copy(source, target).unwrap();
        assert_eq!(
            store.load(target).unwrap().save_date_time,
            saved.save_date_time
        );
        store.delete(source).unwrap();
        store.delete(target).unwrap();
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn base() -> std::path::PathBuf {
    if let Ok(path) = std::env::var("MN_ADV_SAVE_ROOT") {
        return path.into();
    }
    #[cfg(target_os = "android")]
    if let Some(path) = bevy::android::ANDROID_APP
        .get()
        .and_then(|app| app.internal_data_path())
    {
        return path.join("wawe").join(crate::build_mode::save_directory());
    }
    dirs::data_local_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join("wawe")
        .join(crate::build_mode::save_directory())
}
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn write_atomic(path: &std::path::Path, value: &str) -> Result<(), String> {
    use std::io::Write;
    let temporary = path.with_extension("json.tmp");
    let mut file = std::fs::File::create(&temporary).map_err(|e| e.to_string())?;
    file.write_all(value.as_bytes()).map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())?;
    drop(file);
    std::fs::rename(temporary, path).map_err(|e| e.to_string())
}

#[cfg(any(target_arch = "wasm32", test))]
fn web_storage_key(key: &str) -> String {
    let namespace = if cfg!(feature = "demo") { "mn-adv-demo" } else { "mn_adv" };
    format!("{namespace}:{key}")
}

#[cfg(any(all(target_arch = "wasm32", feature = "demo"), test))]
fn demo_preferences_from_legacy(raw: &str) -> Option<Preferences> {
    let mut prefs: Preferences = serde_json::from_str(raw).ok()?;
    // Keep language/audio/display choices, never import full-game progress.
    prefs.read_positions.clear();
    prefs.unlocked_achievements.clear();
    prefs.last_save_was_quick = false;
    Some(prefs)
}

#[cfg(target_arch = "wasm32")]
fn write(key: &str, value: &str) -> Result<(), String> {
    let storage = web_sys::window()
        .ok_or("no window")?
        .local_storage()
        .map_err(|_| "storage")?
        .ok_or("no storage")?;
    let target = web_storage_key(key);
    let Err(error) = storage.set_item(&target, value) else { return Ok(()) };
    use wasm_bindgen::JsCast;
    let kind = error.dyn_ref::<web_sys::DomException>().map(|e| e.name()).unwrap_or_default();
    if kind != "QuotaExceededError" {
        warn!("Web save write failed: {kind}");
        return Err(kind);
    }
    // A legacy quick slot may already consume almost all free space. Only
    // repack game-owned quick saves, never remove a slot or touch manual saves.
    for i in (1..=crate::ui::QUICK_SAVE_SLOT_COUNT).rev() {
        let name = web_storage_key(&crate::ui::quick_save_key(i));
        if name == target { continue; }
        let Ok(Some(old)) = storage.get_item(&name) else { continue };
        if !old.contains("\"saved_rollback\"") { continue; }
        let packed = compact_legacy_slot(old.clone());
        if packed.len() < old.len() && storage.get_item(&name).ok().flatten().as_ref() == Some(&old)
            && storage.set_item(&name, &packed).is_ok()
            && storage.set_item(&target, value).is_ok() {
            return Ok(());
        }
    }
    warn!("Web save quota exceeded");
    Err(kind)
}
#[cfg(target_arch = "wasm32")]
fn read(key: &str) -> Result<String, String> {
    let storage = web_sys::window()
        .ok_or("no window")?
        .local_storage()
        .map_err(|_| "storage")?
        .ok_or("no storage")?;
    let name = web_storage_key(key);
    if let Some(value) = storage.get_item(&name).map_err(|_| "read")? {
        return Ok(value);
    }
    #[cfg(feature = "demo")]
    if key == "preferences" {
        if let Some(raw) = storage.get_item("mn_adv:preferences").map_err(|_| "read")? {
            if let Some(prefs) = demo_preferences_from_legacy(&raw) {
                let value = serde_json::to_string(&prefs).map_err(|_| "preferences")?;
                storage.set_item(&name, &value).map_err(|_| "write")?;
                return Ok(value);
            }
        }
    }
    Err("missing".into())
}
#[cfg(target_arch = "wasm32")]
fn delete(key: &str) -> Result<(), String> {
    web_sys::window()
        .ok_or("no window")?
        .local_storage()
        .map_err(|_| "storage")?
        .ok_or("no storage")?
        .remove_item(&web_storage_key(key))
        .map_err(|_| "delete".into())
}

#[cfg(test)]
mod web_demo_storage_tests {
    use super::*;


    #[test]
    fn demo_migrates_preferences_but_not_full_game_unlocks_or_read_state() {
        let mut legacy = Preferences { locale: Locale::Mongolian, locale_selected: true,
            master_volume: 0.42, last_save_was_quick: true, ..Default::default() };
        legacy.read_positions.insert("stage3:2220".into());
        legacy.unlocked_achievements.insert("ACH_EP1_CLEAR".into());
        let raw = serde_json::to_string(&legacy).unwrap();
        let demo = demo_preferences_from_legacy(&raw).unwrap();
        assert_eq!(demo.locale, Locale::Mongolian);
        assert!(demo.locale_selected);
        assert_eq!(demo.master_volume, 0.42);
        assert!(demo.read_positions.is_empty() && demo.unlocked_achievements.is_empty());
        assert!(!demo.last_save_was_quick);
        assert_eq!(serde_json::to_string(&legacy).unwrap(), raw);
        assert!(demo_preferences_from_legacy("invalid").is_none());
    }

    #[test]
    fn owned_products_roundtrip_and_season_pass_grants_all_dlcs_when_paywall_enabled() {
        let mut prefs = Preferences::default();
        assert!(!prefs.owns_product_with_paywall("full_unlock", true));
        assert!(prefs.owns_product_with_paywall("full_unlock", false));

        prefs.owned_products.insert("full_unlock".into());
        prefs.owned_products.insert("season_pass".into());
        let restored: Preferences =
            serde_json::from_str(&serde_json::to_string(&prefs).unwrap()).unwrap();
        assert!(restored.owns_product_with_paywall("full_unlock", true));
        for dlc in ["dlc1", "dlc2", "dlc3", "dlc4"] {
            assert!(restored.owns_product_with_paywall(dlc, true));
        }
    }

    #[test]
    fn legacy_preferences_json_defaults_new_controller_fields() {
        let legacy_json = r#"{"locale":"Japanese","text_speed":55.0}"#;
        let prefs: Preferences = serde_json::from_str(legacy_json).unwrap();
        assert_eq!(prefs.controller_glyphs, ControllerGlyphStyle::Auto);
        assert_eq!(prefs.controller_confirm, ControllerConfirmMode::Auto);
        assert!(prefs.controller_prompts_enabled);
        assert_eq!(prefs.tv_safe_zone, TvSafeZone::Off);
        assert_eq!(prefs.tv_safe_zone.factor(), 1.0);
        assert_eq!(TvSafeZone::Compact95.factor(), 0.95);
        assert_eq!(TvSafeZone::Console90.factor(), 0.90);
    }
}
