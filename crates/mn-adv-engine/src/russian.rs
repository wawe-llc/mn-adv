//! Reviewed Chinese-to-Russian first-chapter copy. Never localize script IDs.
use std::{collections::HashMap, sync::LazyLock};

pub const PRIMARY_FONT: &str = "assets/fonts/LiberationSans.ttf";
pub const MIXED_FONT: &str = "assets/fonts/NotoSansSC-Regular.otf";
pub fn MIXED_FONT_BYTES() -> &'static [u8] { game_asset_bytes!("assets/fonts/NotoSansSC-Regular.otf", "../../../examples/mongolian-wind-demo/assets/fonts/NotoSansSC-Regular.otf") }

static UI: LazyLock<HashMap<String, String>> = LazyLock::new(||
    serde_json::from_str(game_asset_text!("localization/ru/UIStrings.json", "../../../examples/mongolian-wind-demo/localization/ru/UIStrings.json"))
        .expect("reviewed Russian UI catalog"));
static SETTINGS: LazyLock<HashMap<String, String>> = LazyLock::new(||
    serde_json::from_str(game_asset_text!("localization/ru/SettingsValues.json", "../../../examples/mongolian-wind-demo/localization/ru/SettingsValues.json"))
        .expect("reviewed Russian dropdown values"));
static ACHIEVEMENTS: LazyLock<serde_json::Value> = LazyLock::new(||
    serde_json::from_str(game_asset_text!("localization/ru/Achievements.json", "../../../examples/mongolian-wind-demo/localization/ru/Achievements.json"))
        .expect("reviewed Russian achievement catalog"));
static MESSAGES: LazyLock<HashMap<String, String>> = LazyLock::new(||
    serde_json::from_str(game_asset_text!("localization/ru/AchievementMessages.json", "../../../examples/mongolian-wind-demo/localization/ru/AchievementMessages.json"))
        .expect("reviewed Russian achievement messages"));

pub fn ui(source: &str) -> &str { UI.get(source).map(String::as_str).unwrap_or(source) }
pub fn setting_value(source: &str) -> &str {
    SETTINGS.get(source).map(String::as_str).unwrap_or(source)
}
pub fn achievement_title(id: &str) -> &str {
    ACHIEVEMENTS.get(id).and_then(|a| a.get("title"))
        .and_then(serde_json::Value::as_str).unwrap_or(id)
}
pub fn achievement_unlocked(id: &str) -> String {
    MESSAGES["unlocked"].replace("{title}", achievement_title(id))
}
pub fn display_font(text: &str) -> &'static str {
    let primary = ttf_parser::Face::parse(game_asset_bytes!("assets/fonts/LiberationSans.ttf", "../../../examples/mongolian-wind-demo/assets/fonts/LiberationSans.ttf"), 0).expect("Cyrillic font");
    if text.chars().any(|c| !c.is_whitespace() && primary.glyph_index(c).is_none()) {
        MIXED_FONT
    } else { PRIMARY_FONT }
}
pub fn dialogue_pages(source: &str, font_size: f32, width: f32, height: f32) -> Vec<String> {
    crate::english::dialogue_pages_with_fallback(source, font_size, width, height, MIXED_FONT_BYTES())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reviewed_catalogues_and_placeholders_are_complete() {
        assert_eq!(UI.len(), 93); assert_eq!(SETTINGS.len(), 14);
        assert_eq!(ACHIEVEMENTS.as_object().unwrap().len(), crate::achievement::ACHIEVEMENTS.len());
        assert_eq!(ui("新游戏"), "Новая игра");
        assert_eq!(setting_value("Read Only"), "Только прочитанное");
        let quality = ["Very Low", "Low", "Medium", "High", "Very High", "Ultra"]
            .map(setting_value).into_iter().collect::<std::collections::HashSet<_>>();
        assert_eq!(quality.len(), 6);
        assert_eq!(achievement_unlocked("ACH_CH1_CLEAR"),
            "Достижение разблокировано: Рассказ начинается с восточного ветра");
        assert_eq!(achievement_unlocked("ACH_UNKNOWN"), "Достижение разблокировано: ACH_UNKNOWN");
    }

    #[test]
    fn all_reviewed_runtime_strings_use_a_font_with_every_display_glyph() {
        use crate::model::{GameLibrary, Locale};
        let library = GameLibrary::default();
        let primary = ttf_parser::Face::parse(game_asset_bytes!("assets/fonts/LiberationSans.ttf", "../../../examples/mongolian-wind-demo/assets/fonts/LiberationSans.ttf"), 0).unwrap();
        let mixed = ttf_parser::Face::parse(MIXED_FONT_BYTES(), 0).unwrap();
        let check = |text: &str| {
            let face = if display_font(text) == MIXED_FONT { &mixed } else { &primary };
            for ch in text.chars().filter(|ch| !ch.is_whitespace()) {
                assert!(face.glyph_index(ch).is_some(), "Russian missing glyph {ch:?}: {text}");
            }
        };
        for name in ["Stage1", "stage3"] {
            for line in &library.script(Locale::Russian, name).unwrap().lines {
                match line {
                    mn_adv_script::Line::Text { text, .. } => check(text),
                    mn_adv_script::Line::Command(c) if matches!(c.name.to_ascii_lowercase().as_str(), "print" | "choice") => check(c.positional().unwrap_or("")),
                    _ => {}
                }
            }
        }
        for ((locale, _), name) in &library.character_names { if *locale == Locale::Russian { check(name); } }
        for ((locale, _), name) in &library.bgm_names { if *locale == Locale::Russian { check(name); } }
        for tip in library.tips(Locale::Russian) { for text in [&tip.title, &tip.category, &tip.body] { check(text); } }
        for text in UI.values().chain(SETTINGS.values()).chain(MESSAGES.values()) { check(text); }
        for achievement in ACHIEVEMENTS.as_object().unwrap().values() {
            for field in ["title", "description"] { check(achievement[field].as_str().unwrap()); }
        }
    }
}
