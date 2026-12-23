//! Reviewed TranFlow display copy. Never translate executable script tokens.
use std::{collections::HashMap, sync::LazyLock};

static UI: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    serde_json::from_str(game_asset_text!("localization/en/UIStrings.json", "../../../examples/mongolian-wind-demo/localization/en/UIStrings.json"))
        .expect("reviewed English UI catalog")
});

pub fn ui(source: &str) -> &str {
    UI.get(source).map(String::as_str).unwrap_or(source)
}

static ACHIEVEMENTS: LazyLock<serde_json::Value> = LazyLock::new(|| {
    serde_json::from_str(game_asset_text!("localization/en/Achievements.json", "../../../examples/mongolian-wind-demo/localization/en/Achievements.json"))
        .expect("reviewed English achievement catalog")
});

pub fn achievement_title(id: &str) -> &str {
    ACHIEVEMENTS.get(id).and_then(|entry| entry.get("title"))
        .and_then(serde_json::Value::as_str).unwrap_or(id)
}

pub fn achievement_unlocked(id: &str) -> String {
    let messages: HashMap<String, String> = serde_json::from_str(game_asset_text!("localization/en/AchievementMessages.json", "../../../examples/mongolian-wind-demo/localization/en/AchievementMessages.json")).expect("reviewed English achievement messages");
    messages["unlocked"].replace("{title}", achievement_title(id))
}

/// Word-boundary pagination using the actual bundled Latin font. Preserve every
/// source byte: pages concatenate to the original reviewed line exactly.
pub fn dialogue_pages(source: &str, font_size: f32, width: f32, height: f32) -> Vec<String> {
    dialogue_pages_with_fallback(source, font_size, width, height, game_asset_bytes!("assets/fonts/NotoSansSC-Regular.otf", "../../../examples/mongolian-wind-demo/assets/fonts/NotoSansSC-Regular.otf"))
}

/// Shared word-boundary algorithm; each locale supplies its own mixed-script face.
pub(crate) fn dialogue_pages_with_fallback(source: &str, font_size: f32, width: f32, height: f32,
                                          fallback_bytes: &[u8]) -> Vec<String> {
    let latin = ttf_parser::Face::parse(game_asset_bytes!("assets/fonts/LiberationSans.ttf", "../../../examples/mongolian-wind-demo/assets/fonts/LiberationSans.ttf"), 0).expect("English font");
    // Use the same fallback face as the dialogue widget when reviewed copy
    // retains full-width punctuation. Latin-only paragraphs stay in Sans.
    let face = if source.chars().any(|ch| !ch.is_whitespace() && latin.glyph_index(ch).is_none()) {
        ttf_parser::Face::parse(fallback_bytes, 0).expect("CJK fallback font")
    } else { latin };
    // Reserve antialias/kerning and line-box space rather than letting the final
    // row disappear under the ornamental frame on the largest font preset.
    let width = width * 0.92;
    let max_rows = (height / (font_size * 1.3)).floor().max(1.0) as usize;
    let advance = |ch: char| face.glyph_index(ch).and_then(|id| face.glyph_hor_advance(id))
        .map(|n| n as f32 / face.units_per_em() as f32 * font_size).unwrap_or(font_size);
    let mut pages = Vec::new();
    let mut page = String::new();
    let mut row = 1;
    let mut row_width = 0.0;
    for token in source.split_inclusive(char::is_whitespace) {
        let token_width: f32 = token.chars().filter(|c| *c != '\n').map(advance).sum();
        if row_width > 0.0 && row_width + token_width > width { row += 1; row_width = 0.0; }
        if row > max_rows && !page.is_empty() {
            pages.push(std::mem::take(&mut page)); row = 1;
        }
        // Oversized words (URLs or user-chosen names) still need bounded rows.
        for ch in token.chars() {
            let size = if ch == '\n' { 0.0 } else { advance(ch) };
            if row_width + size > width && row_width > 0.0 { row += 1; row_width = 0.0; }
            if row > max_rows && !page.is_empty() {
                pages.push(std::mem::take(&mut page)); row = 1;
            }
            page.push(ch);
            row_width += size;
            if ch == '\n' { row += 1; row_width = 0.0; }
        }
    }
    if !page.is_empty() || pages.is_empty() { pages.push(page); }
    pages
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn display_copy_is_the_reviewed_catalog() {
        assert_eq!(ui("新游戏"), "New Game");
        assert_eq!(ui("词条已解锁："), "Glossary Entry Unlocked: ");
        assert_eq!(UI.len(), 93);
        assert_eq!(achievement_unlocked("ACH_CH1_CLEAR"),
            "Achievement unlocked: A Tale Begins with the East Wind");
    }

    #[test]
    fn long_lines_paginate_without_losing_words_or_spaces() {
        let text = "Wind carries stories across the grassland. ".repeat(50);
        for size in [16.7, 20.0, 30.0, 33.4] {
            let pages = dialogue_pages(&text, size, 1084.0, 160.0);
            assert!(pages.len() > 1);
            assert_eq!(pages.concat(), text);
        }
        let text = "First paragraph.\n\nSecond paragraph. ";
        assert_eq!(dialogue_pages(text, 30.0, 1084.0, 160.0).concat(), text);
    }
}
