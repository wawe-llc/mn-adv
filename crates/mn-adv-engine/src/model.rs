use bevy::prelude::*;
use mn_adv_script::{
    Line, Script, Variables, eval_condition, interpolate, parse_assignment, parse_script,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};

#[path="model/generated.rs"]
mod generated;

pub const fn project_title() -> &'static str { generated::raw::PROJECT_TITLE }
pub const fn project_save_dir() -> &'static str { generated::raw::SAVE_DIR }
pub const fn project_start_script() -> &'static str { generated::raw::START_SCRIPT }
pub const fn project_demo_mode() -> bool { generated::raw::PROJECT_DEMO_MODE }
pub const fn project_iap_product_id() -> &'static str { generated::raw::IAP_PRODUCT_ID }
pub const fn project_store_url() -> &'static str { generated::raw::PROJECT_STORE_URL }
pub const fn project_root_dev() -> &'static str { generated::raw::PROJECT_ROOT_DEV }
pub fn default_project_locale() -> Locale { Locale::from_tag(generated::raw::DEFAULT_LOCALE_TAG) }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Locale {
    #[default]
    Chinese,
    TraditionalChinese,
    Japanese,
    Mongolian,
    MongolianCyrillic,
    English,
    Russian,
}
impl Locale {
    fn from_tag(tag: &str) -> Self {
        match tag {
            "zh-Hant" | "zh-TW" | "zh-Hant-TW" => Self::TraditionalChinese,
            "ja" => Self::Japanese,
            "mn-Mong" => Self::Mongolian,
            "mn" | "mn-Cyrl" => Self::MongolianCyrillic,
            "en" | "en-US" | "en-GB" => Self::English,
            "ru" | "ru-RU" => Self::Russian,
            _ => Self::Chinese,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Chinese => "简体中文",
            Self::TraditionalChinese => "繁體中文",
            Self::Japanese => "日本語",
            Self::Mongolian => "ᠮᠣᠩᠭᠣᠯ",
            Self::MongolianCyrillic => "Монгол (Кирилл)",
            Self::English => "English",
            Self::Russian => "Русский",
        }
    }
    pub fn next(self) -> Self {
        match self {
            Self::Chinese => Self::TraditionalChinese,
            Self::TraditionalChinese => Self::Japanese,
            Self::Japanese => Self::English,
            Self::English => Self::Russian,
            Self::Russian => Self::Mongolian,
            Self::Mongolian => Self::MongolianCyrillic,
            Self::MongolianCyrillic => Self::Chinese,
        }
    }
}

impl Locale {
    /// Reviewed complete, line-aligned first-chapter scripts, not hash overlays.
    pub fn uses_reviewed_chapter(self) -> bool {
        matches!(self, Self::English | Self::Russian)
    }
}

#[derive(Resource)]
pub struct GameLibrary {
    pub scripts: HashMap<(Locale, String), Script>,
    pub backgrounds: HashMap<String, String>,
    cg_asset_paths: HashSet<String>,
    first_chapter_cg_paths: HashSet<String>,
    first_chapter_bgm_ids: HashSet<String>,
    pub characters: HashMap<String, String>,
    pub audio: HashMap<String, String>,
    pub audio_tracks: Vec<(String, String)>,
    pub sfx: HashMap<String, String>,
    pub character_names: HashMap<(Locale, String), String>,
    pub bgm_names: HashMap<(Locale, String), String>,
    pub character_baked_right: HashMap<String, bool>,
    pub tips: HashMap<(Locale, String), TipEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TipEntry {
    pub id: String,
    pub title: String,
    pub category: String,
    pub body: String,
}

impl TipEntry {
    pub fn from_content(id: &str, content: &str) -> Self {
        let mut fields = content.splitn(3, '|');
        Self {
            id: id.to_string(),
            title: normalize_tip_title(fields.next().unwrap_or(id)),
            category: fields.next().unwrap_or("").trim().to_string(),
            body: normalize_tip_body(id, fields.next().unwrap_or("")),
        }
    }
}

fn normalize_tip_title(source: &str) -> String {
    let title = source.trim();
    title
        .strip_suffix("（全文）")
        .or_else(|| title.strip_suffix("(全文)"))
        .unwrap_or(title)
        .trim()
        .to_string()
}

/// mn-adv's keyed-text format stores one glossary record per physical line.
/// The source documents therefore use ideographic spaces (U+3000) as explicit
/// paragraph separators.  Preserve that authoring convention in the data file,
/// but turn it into real line breaks before Bevy lays out the detail text.
fn normalize_tip_body(id: &str, source: &str) -> String {
    let authored = source
        .trim()
        .split('\u{3000}')
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n");

    match id {
        // Historical lists: put the heading, every named member and the
        // concluding explanation on separate lines.
        "033" | "034" => authored
            .replace('：', "：\n")
            .replace('；', "；\n")
            .replace('。', "。\n")
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join("\n"),
        // The poem is eight verses followed by commentary; punctuation in
        // this entry is an authored verse boundary rather than prose flow.
        "048" => authored
            .replace("——\"", "——\n\"")
            .replace('，', "，\n")
            .replace('。', "。\n")
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join("\n"),
        // Long prose entries still need readable paragraphs. Keep short
        // glossary definitions untouched and only group complete sentences;
        // never insert a break in the middle of a sentence or quoted name.
        _ if authored.chars().count() >= 140 && !authored.contains('\n') => {
            paragraphize_long_tip_body(&authored, 90)
        }
        _ => authored,
    }
}

fn paragraphize_long_tip_body(source: &str, max_chars: usize) -> String {
    let mut paragraphs = Vec::new();
    let mut current = String::new();

    for sentence in source.split_inclusive(|character| matches!(character, '。' | '！' | '？')) {
        let sentence = sentence.trim();
        if sentence.is_empty() {
            continue;
        }
        if !current.is_empty() && current.chars().count() + sentence.chars().count() > max_chars {
            paragraphs.push(std::mem::take(&mut current));
        }
        current.push_str(sentence);
    }
    if !current.is_empty() {
        paragraphs.push(current);
    }

    paragraphs.join("\n")
}

impl Default for GameLibrary {
    fn default() -> Self {
        let mut raw = HashMap::new();
        for &(locale, name, text) in generated::SCRIPTS() {
            let locale = Locale::from_tag(locale);
            raw.insert((locale, name.to_ascii_lowercase()), text);
        }
        let mut scripts = HashMap::new();
        for (&(locale, ref name), &text) in &raw {
            // English is a reviewed, line-aligned full script; other locales
            // use the existing mn-adv hash-overlay format.
            let source = if locale == Locale::Chinese || locale.uses_reviewed_chapter() {
                text.to_string()
            } else {
                let base = raw
                    .get(&(Locale::Chinese, name.clone()))
                    .copied()
                    .unwrap_or(text);
                merge_localization(base, text)
            };
            if let Ok(script) = parse_script(&source) {
                scripts.insert((locale, name.clone()), script);
            }
        }
        let audio_tracks = generated::AUDIO()
            .iter()
            .map(|(id, path)| {
                (
                    id.replace('\\', "/")
                        .rsplit('/')
                        .next()
                        .unwrap_or(id)
                        .to_string(),
                    (*path).to_string(),
                )
            })
            .collect();
        let mut character_names = generated::CHARACTER_META()
            .iter()
            .filter(|(_, name, _)| !name.is_empty())
            .map(|(id, name, _)| {
                (
                    (Locale::Chinese, id.to_ascii_lowercase()),
                    (*name).to_string(),
                )
            })
            .collect::<HashMap<_, _>>();
        character_names.extend(generated::CHARACTER_NAMES().iter().map(|(locale, id, name)| {
            (
                (Locale::from_tag(locale), id.to_ascii_lowercase()),
                (*name).to_string(),
            )
        }));
        let tips = generated::TIPS()
            .iter()
            .map(|(locale, id, content)| {
                let locale = Locale::from_tag(locale);
                (
                    (locale, (*id).to_string()),
                    TipEntry::from_content(id, content),
                )
            })
            .collect::<HashMap<_, _>>();
        let mut library = Self {
            scripts,
            backgrounds: alias_map(generated::BACKGROUNDS()),
            cg_asset_paths: generated::BACKGROUNDS().iter().filter(|(id, _)| is_cg_reference(id))
                .map(|(_, path)| normalized_asset_path(path)).collect(),
            first_chapter_cg_paths: HashSet::new(),
            first_chapter_bgm_ids: HashSet::new(),
            characters: alias_map(generated::CHARACTERS()),
            audio: alias_map(generated::AUDIO()),
            audio_tracks,
            sfx: alias_map(generated::SFX()),
            character_names,
            bgm_names: generated::BGM_NAMES()
                .iter()
                .map(|(locale, id, name)| {
                    (
                        (Locale::from_tag(locale), id.to_ascii_lowercase()),
                        (*name).to_string(),
                    )
                })
                .collect(),
            character_baked_right: generated::CHARACTER_META()
                .iter()
                .map(|(id, _, right)| (id.to_ascii_lowercase(), *right))
                .collect(),
            tips,
        };
        // Derive the fifth locale from the canonical executable script. Do not
        // convert command tokens: Chinese actor IDs and goto labels are code.
        let traditional_scripts = library.scripts.iter()
            .filter(|((locale, _), _)| *locale == Locale::Chinese)
            .map(|((_, name), script)| ((Locale::TraditionalChinese, name.clone()), script.clone()))
            .collect::<Vec<_>>();
        library.scripts.extend(traditional_scripts);
        for names in [&mut library.character_names, &mut library.bgm_names] {
            let converted = names.iter()
                .filter(|((locale, _), _)| *locale == Locale::Chinese)
                .map(|((_, id), name)| ((Locale::TraditionalChinese, id.clone()), crate::traditional::convert(name)))
                .collect::<Vec<_>>();
            names.extend(converted);
        }
        let traditional_tips = library.tips.iter()
            .filter(|((locale, _), _)| *locale == Locale::Chinese)
            .map(|((_, id), tip)| {
                let mut tip = tip.clone();
                tip.title = crate::traditional::convert(&tip.title);
                tip.category = crate::traditional::convert(&tip.category);
                tip.body = crate::traditional::convert(&tip.body);
                ((Locale::TraditionalChinese, id.clone()), tip)
            }).collect::<Vec<_>>();
        library.tips.extend(traditional_tips);
        // Full Ep1, including every branch and both endings. Inspect the actual
        // canonical parsed commands, not asset folders or previously saved
        // unlock flags. Use the raw resolver while deriving the allowlist.
        library.first_chapter_bgm_ids = FIRST_CHAPTER_SCRIPTS.iter()
            .filter_map(|name| library.script(Locale::Chinese, name))
            .flat_map(|script| &script.lines)
            .filter_map(script_bgm).map(normalized_bgm_id).collect();
        library.first_chapter_bgm_ids.insert(normalized_bgm_id("崇正学堂校歌"));
        library.first_chapter_cg_paths = FIRST_CHAPTER_SCRIPTS.iter()
            .filter_map(|name| library.script(Locale::Chinese, name))
            .flat_map(|script| &script.lines)
            .filter_map(|line| match line {
                Line::Command(c) if c.name.eq_ignore_ascii_case("back") => c.positional(),
                _ => None,
            })
            .filter_map(|id| lookup(&library.backgrounds, background_spec(id).0))
            .map(normalized_asset_path)
            .filter(|path| library.cg_asset_paths.contains(path))
            .collect();
        #[cfg(all(feature="packed-assets",not(target_arch="wasm32")))]
        generated::restore_gallery_scope(&mut library);
        library
    }
}

/// mn-adv localization documents are overlays, not independently
/// executable scripts: each `# deadbeef` block contains the source line as
/// a comment followed by its translation.  Reapply those lines to the
/// canonical Chinese script so labels, non-localizable commands and branch
/// structure remain byte-for-byte aligned with the Unity runtime.
fn merge_localization(base: &str, overlay: &str) -> String {
    let lines: Vec<_> = overlay.lines().collect();
    let mut translations: HashMap<String, VecDeque<String>> = HashMap::new();
    for i in 0..lines.len().saturating_sub(2) {
        let hash = lines[i].trim().strip_prefix("# ");
        // Unity sometimes serializes leading-zero hashes without the zeroes.
        // The hash only delimits a localization block here; matching is done
        // against the canonical source text below.
        if !hash.is_some_and(|v| {
            !v.is_empty() && v.len() <= 8 && v.chars().all(|c| c.is_ascii_hexdigit())
        }) {
            continue;
        }
        let Some(original) = lines[i + 1].trim().strip_prefix("; ") else {
            continue;
        };
        let translated = lines[i + 2].trim();
        if translated.is_empty() || translated.starts_with(';') {
            continue;
        }
        translations
            .entry(original.to_string())
            .or_default()
            .push_back(translated.to_string());
    }
    // mn-adv stores one translation per source hash, and the manuscript
    // importer deliberately deduplicates repeated identical source lines.
    // A single unambiguous translation therefore applies to EVERY occurrence;
    // consuming it once silently reverted later dialogue to Chinese. Keep the
    // existing occurrence order for genuinely different supplied variants.
    let reusable: HashMap<_, _> = translations
        .iter()
        .filter_map(|(source, values)| {
            let first = values.front()?;
            values.iter().all(|value| value == first)
                .then(|| (source.clone(), first.clone()))
        })
        .collect();
    base.lines()
        .map(|line| {
            let key = line.trim();
            reusable.get(key).cloned()
                .or_else(|| translations.get_mut(key).and_then(VecDeque::pop_front))
                .unwrap_or_else(|| line.to_string())
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn alias_map(entries: &[(&str, &str)]) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for &(key, path) in entries {
        let normalized = key.replace('\\', "/");
        map.insert(normalized.to_ascii_lowercase(), path.into());
        if let Some(last) = normalized.rsplit('/').next() {
            map.entry(last.to_ascii_lowercase())
                .or_insert_with(|| path.into());
        }
        let parts: Vec<_> = normalized.split('/').collect();
        if parts.len() >= 2 {
            map.entry(parts[parts.len() - 2..].join("/").to_ascii_lowercase())
                .or_insert_with(|| path.into());
        }
    }
    map
}

const FIRST_CHAPTER_SCRIPTS: [&str; 2] = ["Stage1", "stage3"];

/// Map a chapter script name to its dynamic chapter-title background key.
pub fn chapter_title_background_for_script(script_name: &str) -> Option<&'static str> {
    match script_name.to_ascii_lowercase().as_str() {
        "stage1" => Some("chapter-title:1"),
        "stage3" => Some("chapter-title:2"),
        _ => None,
    }
}

/// Map legacy/placeholder `@back CG/ch*_title` IDs to the dynamic chapter-title key.
pub fn chapter_title_background_for_id(id: &str) -> Option<&'static str> {
    let normalized = id.trim_matches('"').replace('\\', "/");
    let leaf = normalized.rsplit('/').next()?.to_ascii_lowercase();
    match leaf.as_str() {
        "ch1_title" => Some("chapter-title:1"),
        "ch2_title" => Some("chapter-title:2"),
        "ch3_title" => Some("chapter-title:3"),
        "ch4_title" | "ch6_title" => Some("chapter-title:4"),
        "ch5_title" => Some("chapter-title:5"),
        _ => None,
    }
}

/// Extract the zero-based Ep1 chapter index (`0..5`) from a `chapter-title:N` key.
pub fn chapter_title_index(background: Option<&str>) -> Option<usize> {
    let raw = background?.strip_prefix("chapter-title:")?;
    let n: usize = raw.parse().ok()?;
    (1..=5).contains(&n).then_some(n - 1)
}

fn normalized_asset_path(path: &str) -> String {
    path.replace('\\', "/").to_ascii_lowercase()
}

fn is_cg_reference(id: &str) -> bool {
    let key = id.trim_matches('"').replace('\\', "/").replace('.', "/");
    let parts: Vec<_> = key.split('/').collect();
    parts.first().is_some_and(|part| part.eq_ignore_ascii_case("cg"))
        || parts.get(1).is_some_and(|part| part.eq_ignore_ascii_case("cg"))
}

fn script_bgm(line: &Line) -> Option<&str> {
    let Line::Command(c) = line else { return None; };
    if c.name.eq_ignore_ascii_case("bgm") { c.positional() }
    else if c.name.eq_ignore_ascii_case("char") || c.name.eq_ignore_ascii_case("back") { c.get("bgm") }
    else { None }
}

fn normalized_bgm_id(id: &str) -> String {
    let key = id.trim_matches('"').replace('\\', "/").to_ascii_lowercase();
    key.strip_prefix("bgm/").unwrap_or(&key).to_string()
}

fn background_spec(id: &str) -> (&str, &str) {
    id.rsplit_once('.').filter(|(_, effect)| effect.eq_ignore_ascii_case("CircleReveal")
        || effect.eq_ignore_ascii_case("Pixelate")).unwrap_or((id, "Fade"))
}

impl GameLibrary {
    pub fn script(&self, locale: Locale, name: &str) -> Option<&Script> {
        self.scripts.get(&(locale, name.to_ascii_lowercase()))
    }

    /// Returns every dialogue position used by mn-adv's global read-state.
    /// `Session::ip` points one item past the currently displayed line, so the
    /// persisted position is the zero-based line index plus one.
    pub fn all_read_positions(&self, locale: Locale) -> HashSet<String> {
        self.scripts
            .iter()
            .filter(|((script_locale, _), _)| *script_locale == locale)
            .flat_map(|((_, name), script)| {
                script
                    .lines
                    .iter()
                    .enumerate()
                    .filter(|(_, line)| matches!(line, Line::Text { .. }))
                    .map(move |(index, _)| format!("{}:{}", name.to_ascii_lowercase(), index + 1))
            })
            .collect()
    }
    pub fn background(&self, id: &str) -> Option<&str> {
        lookup(&self.backgrounds, id).filter(|path| self.background_path_is_enabled(path))
    }
    pub fn cg_is_enabled(&self, id: &str) -> bool {
        lookup(&self.backgrounds, id).is_some_and(|path|
            self.first_chapter_cg_paths.contains(&normalized_asset_path(path)))
    }
    pub fn background_path_is_enabled(&self, path: &str) -> bool {
        let key = normalized_asset_path(path);
        !self.cg_asset_paths.contains(&key) || self.first_chapter_cg_paths.contains(&key)
    }
    pub fn unlock_is_enabled(&self, id: &str) -> bool {
        let key = id.trim_matches('"').replace('\\', "/").to_ascii_lowercase();
        if key.starts_with("bgm/") { return self.bgm_is_enabled(id); }
        !is_cg_reference(id) || self.cg_is_enabled(id)
    }
    pub fn bgm_is_enabled(&self, id: &str) -> bool {
        self.first_chapter_bgm_ids.contains(&normalized_bgm_id(id))
    }
    /// Dedicated story/music-gallery resolver. Do not restrict the raw audio
    /// resolver: sound effects and the separate title theme remain unchanged.
    pub fn bgm_audio(&self, id: &str) -> Option<&str> {
        if self.bgm_is_enabled(id) { return self.audio(&normalized_bgm_id(id)); }
        let key = normalized_asset_path(id);
        // Older saves may store the resolved clip path rather than its ID.
        self.audio_tracks.iter().find(|(track, path)| self.bgm_is_enabled(track)
            && normalized_asset_path(path) == key).map(|(_, path)| path.as_str())
    }
    pub fn character(&self, id: &str) -> Option<&str> {
        lookup(&self.characters, id)
    }
    pub fn character_pose(&self, id: &str, appearance: &str) -> Option<&str> {
        self.character(&format!("{id}/{appearance}")).or_else(|| {
            appearance
                .eq_ignore_ascii_case("normal")
                .then(|| self.character(id))
                .flatten()
        })
    }
    pub fn audio(&self, id: &str) -> Option<&str> {
        lookup(&self.audio, id)
    }
    pub fn sfx(&self, id: &str) -> Option<&str> {
        lookup(&self.sfx, id).or_else(|| self.audio(id))
    }
    pub fn speaker_name(&self, locale: Locale, id: &str) -> String {
        let base = id.split('.').next().unwrap_or(id).to_ascii_lowercase();
        // Older scenes also use Chinese display names as speaker IDs. Keep
        // those tokens save/localization-compatible, but show the reviewed name.
        if matches!(locale, Locale::Chinese | Locale::TraditionalChinese)
            && matches!(base.as_str(), "塔纳" | "塔娜" | "娜仁")
        {
            return "娜仁".to_string();
        }
        self.character_names
            .get(&(locale, base.clone()))
            .or_else(|| self.character_names.get(&(Locale::Chinese, base)))
            .cloned()
            .unwrap_or_else(|| id.to_string())
    }
    /// Resolve speaker tokens before interpolating dynamic player names.
    pub fn speaker_name_with_variables(&self, locale: Locale, id: &str, variables: &Variables) -> String {
        let name = self.speaker_name(locale, id);
        if name != id {
            interpolate(&name, variables)
        } else {
            self.speaker_name(locale, &interpolate(id, variables))
        }
    }

    pub fn bgm_name(&self, locale: Locale, id: &str) -> String {
        let key = id.to_ascii_lowercase();
        self.bgm_names
            .get(&(locale, key.clone()))
            .or_else(|| self.bgm_names.get(&(Locale::Chinese, key)))
            .cloned()
            .unwrap_or_else(|| id.to_string())
    }
    pub fn baked_look_right(&self, id: &str) -> bool {
        self.character_baked_right
            .get(&id.to_ascii_lowercase())
            .copied()
            .unwrap_or(false)
    }
    pub fn tip(&self, locale: Locale, id: &str) -> Option<&TipEntry> {
        self.tips
            .get(&(locale, id.to_string()))
            .or_else(|| self.tips.get(&(Locale::Chinese, id.to_string())))
    }
    pub fn tips(&self, locale: Locale) -> Vec<&TipEntry> {
        let mut ids = self
            .tips
            .keys()
            .filter(|(entry_locale, _)| *entry_locale == Locale::Chinese)
            .map(|(_, id)| id.as_str())
            .collect::<Vec<_>>();
        ids.sort_unstable();
        ids.into_iter()
            .filter_map(|id| self.tip(locale, id))
            .collect()
    }
}
fn lookup<'a>(map: &'a HashMap<String, String>, id: &str) -> Option<&'a str> {
    let key = id
        .trim_matches('"')
        .replace('.', "/")
        .replace('\\', "/")
        .to_ascii_lowercase();
    map.get(&key)
        .or_else(|| {
            map.iter()
                .find(|(k, _)| k.ends_with(&format!("/{key}")))
                .map(|(_, v)| v)
        })
        .map(String::as_str)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActorState {
    pub id: String,
    pub appearance: String,
    pub tint_grey: bool,
    #[serde(default)]
    pub tint_rgba: Option<[f32; 4]>,
    #[serde(default)]
    pub position: Option<[f32; 2]>,
    #[serde(default = "default_actor_scale")]
    pub scale: f32,
    #[serde(default)]
    pub look_right: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryLine {
    pub speaker: Option<String>,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChoiceState {
    pub text: String,
    pub target: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_line: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CameraState {
    pub offset_x: f32,
    pub offset_y: f32,
    pub zoom: f32,
}

impl Default for CameraState {
    fn default() -> Self {
        Self {
            offset_x: 0.0,
            offset_y: 0.0,
            zoom: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ShakeTarget {
    Camera,
    Background,
    Character(String),
    Printer,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShakeState {
    pub target: ShakeTarget,
    pub strength: f32,
    pub duration: f32,
    pub serial: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PendingSfxEvent {
    pub path: String,
    pub volume: f32,
    pub delay: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IfFrame {
    parent_active: bool,
    branch_taken: bool,
    active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedRollback {
    pub state: Box<Session>,
    pub history_len: usize,
    pub shared_history: bool,
}

#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    /// Compact, non-recursive snapshots stored only at the save boundary.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub saved_rollback: Vec<SavedRollback>,
    pub locale: Locale,
    /// Unity's GameStateMap.SaveDateTime equivalent, stored using the same
    /// `yyyy-MM-dd HH:mm:ss` presentation used by SaveLoadSlot.prefab.
    #[serde(default)]
    pub save_date_time: String,
    pub script_name: String,
    pub ip: usize,
    pub variables: Variables,
    pub background: Option<String>,
    #[serde(default)]
    pub background_transition: String,
    #[serde(default = "default_transition_duration")]
    pub background_duration: f32,
    pub actors: Vec<ActorState>,
    pub speaker: Option<String>,
    pub text: String,
    pub choices: Vec<ChoiceState>,
    pub history: Vec<HistoryLine>,
    pub unlocked: HashSet<String>,
    /// Runtime-only unlock events. Loading a save must not replay old notices.
    #[serde(skip)]
    pub pending_tip_notifications: Vec<String>,
    pub if_stack: Vec<IfFrame>,
    pub printer: String,
    #[serde(default = "default_true")]
    pub printer_visible: bool,
    #[serde(default)]
    pub wait_remaining: f32,
    #[serde(default)]
    pub camera: CameraState,
    #[serde(default = "default_camera_duration")]
    pub camera_duration: f32,
    #[serde(default)]
    pub camera_revision: u64,
    #[serde(default)]
    pub shake: Option<ShakeState>,
    #[serde(default)]
    pub pending_save: bool,
    #[serde(skip)]
    pub pending_iap_gate: Option<String>,
    pub auto: bool,
    pub skip: bool,
    pub paused: bool,
    pub bgm: Option<String>,
    pub pending_bgm: Option<String>,
    #[serde(default)]
    pub pending_bgm_fade: f32,
    // Kept for compatibility with saves written by earlier Rust builds.
    #[serde(default)]
    pub pending_sfx: Option<String>,
    #[serde(default)]
    pub pending_sfx_events: Vec<PendingSfxEvent>,
    pub visual_revision: u64,
    pub finished: bool,
}

impl Default for Session {
    fn default() -> Self {
        Self::new(Locale::Chinese, "Stage1")
    }
}

impl Session {
    pub fn new(locale: Locale, script: &str) -> Self {
        Self {
            locale,
            save_date_time: String::new(),
            saved_rollback: vec![],
            script_name: script.into(),
            ip: 0,
            variables: Variables::new(),
            background: None,
            background_transition: "Fade".into(),
            background_duration: default_transition_duration(),
            actors: vec![],
            speaker: None,
            text: String::new(),
            choices: vec![],
            history: vec![],
            unlocked: HashSet::new(),
            pending_tip_notifications: vec![],
            if_stack: vec![],
            printer: "Dialogue".into(),
            printer_visible: true,
            wait_remaining: 0.0,
            camera: CameraState::default(),
            camera_duration: default_camera_duration(),
            camera_revision: 0,
            shake: None,
            pending_save: false,
            pending_iap_gate: None,
            auto: false,
            skip: false,
            paused: false,
            bgm: None,
            pending_bgm: None,
            pending_bgm_fade: 0.0,
            pending_sfx: None,
            pending_sfx_events: vec![],
            visual_revision: 0,
            finished: false,
        }
    }
    pub fn lake_pig_visible(&self, _library: &GameLibrary) -> bool {
        false
    }

    pub fn lantern_inscription_visible(&self, _library: &GameLibrary) -> bool {
        false
    }

    pub fn reset_text(&mut self) {
        self.speaker = None;
        self.text.clear();
        self.choices.clear();
    }

    /// Change presentation only. Never replay commands or reset the script
    /// pointer, branch stack, timers, unlocks, audio, or pending effects.
    pub fn switch_locale(&mut self, locale: Locale, library: &GameLibrary) -> bool {
        if locale == self.locale { return true; }
        let Some(script) = library.script(locale, &self.script_name) else { return false; };
        let Some(previous) = library.script(self.locale, &self.script_name) else { return false; };
        // Localizations overlay one canonical script. Refuse a structurally
        // incompatible overlay rather than silently moving to another line.
        if script.lines.len() != previous.lines.len() || script.labels != previous.labels {
            return false;
        }
        let display = |text: &str| {
            let text = clean_markup(&interpolate(text, &self.variables));
            if locale == Locale::TraditionalChinese { crate::traditional::convert(&text) } else { text }
        };
        let old_text = self.text.clone();
        let old_speaker = self.speaker.clone();
        if !self.finished && !self.text.is_empty() && self.choices.is_empty() {
            let presentation = self.ip.checked_sub(1).and_then(|index| script.lines.get(index))
                .and_then(|line| match line {
                    Line::Text { speaker, text } => Some((speaker.as_deref(), text.as_str())),
                    Line::Command(command) if command.name.eq_ignore_ascii_case("print") =>
                        Some((command.get("author"), command.positional().unwrap_or(""))),
                    _ => None,
                });
            if let Some((speaker, text)) = presentation {
                self.text = display(text);
                self.speaker = speaker.map(|id| {
                    let name = library.speaker_name_with_variables(locale, id, &self.variables);
                    if locale == Locale::TraditionalChinese { crate::traditional::convert(&name) } else { name }
                });
                if let Some(last) = self.history.last_mut()
                    && last.text == old_text && last.speaker == old_speaker {
                    last.text = self.text.clone();
                    last.speaker = self.speaker.clone();
                }
            }
        }
        for choice in &mut self.choices {
            // Older saves have no source_line; locate their displayed choice
            // in the old locale without executing or re-evaluating any branch.
            let position = choice.source_line.or_else(|| {
                previous.lines.iter().enumerate().take(self.ip).rev().find_map(|(index, line)| {
                    let Line::Command(command) = line else { return None; };
                    let mut text = clean_markup(&interpolate(command.positional().unwrap_or("…"), &self.variables));
                    if self.locale == Locale::TraditionalChinese { text = crate::traditional::convert(&text); }
                    (command.name.eq_ignore_ascii_case("choice")
                        && command.get("goto").unwrap_or("") == choice.target
                        && text == choice.text).then_some(index)
                })
            });
            if let Some(index) = position
                && let Some(Line::Command(command)) = script.lines.get(index)
                && command.name.eq_ignore_ascii_case("choice")
                && command.get("goto").unwrap_or("") == choice.target {
                choice.text = display(command.positional().unwrap_or("…"));
                choice.source_line = Some(index);
            }
        }
        self.locale = locale;
        self.visual_revision += 1;
        true
    }
    fn active(&self) -> bool {
        self.if_stack.last().map(|f| f.active).unwrap_or(true)
    }
    pub fn choose(&mut self, index: usize, library: &GameLibrary) {
        if let Some(choice) = self.choices.get(index).cloned() {
            self.choices.clear();
            self.jump(&choice.target, library);
            self.advance(library);
        }
    }
    pub fn jump(&mut self, target: &str, library: &GameLibrary) {
        let target = target.trim_matches('"');
        if target.starts_with('.') {
            if let Some(script) = library.script(self.locale, &self.script_name) {
                if let Some(&p) = script.labels.get(target.trim_start_matches('.')) {
                    self.ip = p + 1;
                }
            }
        } else {
            self.script_name = target.into();
            self.ip = 0;
            self.if_stack.clear();
        }
    }

    /// Check the image too: returnTo keeps the same instruction pointer during its fade.
    fn hidden_cg_command<'a>(&self, library: &'a GameLibrary) -> Option<&'a mn_adv_script::Command> {
        if self.wait_remaining <= 0.0 || self.printer_visible { return None; }
        let script = library.script(self.locale, &self.script_name)?;
        let Line::Command(c) = script.lines.get(self.ip.checked_sub(1)?)? else { return None; };
        if !c.name.eq_ignore_ascii_case("back") { return None; }
        let path = library.background(background_spec(c.positional()?).0)?;
        (self.background.as_deref() == Some(path)).then_some(c)
    }

    pub fn inspecting_cg(&self, library: &GameLibrary) -> bool {
        self.hidden_cg_command(library).is_some_and(|c| c.get("inspect") == Some("true"))
    }

    /// A scripted clean cut isn't a player-hidden dialogue box. Don't reveal
    /// the preceding scene's text if the player clicks during the hold.
    pub fn holding_clean_cg(&self, library: &GameLibrary) -> bool {
        self.hidden_cg_command(library).is_some_and(|c| c.get("clear") == Some("true"))
    }

    pub fn advance(&mut self, library: &GameLibrary) {
        if self.finished { return; }
        self.advance_source(library);
        if self.locale == Locale::TraditionalChinese {
            self.text = crate::traditional::convert(&self.text);
            if let Some(speaker) = &mut self.speaker {
                *speaker = crate::traditional::convert(speaker);
            }
            for choice in &mut self.choices {
                choice.text = crate::traditional::convert(&choice.text);
            }
            if let Some(last) = self.history.last_mut() {
                last.text = crate::traditional::convert(&last.text);
                if let Some(speaker) = &mut last.speaker {
                    *speaker = crate::traditional::convert(speaker);
                }
            }
        }
    }

    fn current_back(script: &Script, ip: usize) -> Option<&mn_adv_script::Command> {
        for line in script.lines[..ip.min(script.lines.len())].iter().rev() {
            if let Line::Command(c) = line {
                if c.name.eq_ignore_ascii_case("hideAll") { break; }
                if c.name == "back" { return Some(c); }
            }
        }
        None
    }

    fn unlock(&mut self, library: &GameLibrary, id: &str) {
        if library.unlock_is_enabled(id) && self.unlocked.insert(id.into())
            && let Some(tip) = id.strip_prefix("Tips/")
        {
            self.pending_tip_notifications.push(tip.to_string());
        }
    }

    /// Repair only known stale scenes; never replay commands or cross a hideAll.
    pub fn repair_missing_background(&mut self, library: &GameLibrary) {
        // Old saves and rollback snapshots may contain a now-disabled raw CG
        // path. Mask its presentation without erasing historical unlock data.
        if self.background.as_deref().is_some_and(|path| !library.background_path_is_enabled(path)) {
            self.background = None;
            self.visual_revision += 1;
        }
    }

    pub fn restore_audio_after_load(&mut self, library: &GameLibrary) {
        // The event queue is transient; the saved track is the source of truth.
        // An explicit stop is essential when loading a silent scene over music.
        if self.bgm.as_deref().is_some_and(|id| !library.bgm_is_enabled(id) && library.bgm_audio(id).is_none()) {
            self.bgm = None;
        }
        let path = self.bgm.as_deref().and_then(|id| library.bgm_audio(id));
        self.pending_bgm = Some(path.unwrap_or("").to_string());
        self.pending_bgm_fade = 0.35;
        self.pending_sfx = None;
        self.pending_sfx_events.clear();
    }

    pub fn resume_past_iap_gate(&mut self, library: &GameLibrary) {
        if self.pending_iap_gate.take().is_some() {
            self.ip += 1;
            self.paused = false;
            self.advance(library);
        }
    }

    fn stop_bgm(&mut self, fade: f32) {
        self.bgm = None;
        self.pending_bgm = Some(String::new());
        self.pending_bgm_fade = fade;
    }

    fn play_bgm(&mut self, id: &str, fade: f32, library: &GameLibrary) {
        if !library.bgm_is_enabled(id) {
            self.stop_bgm(fade);
            return;
        }
        let next_path = library.bgm_audio(id);
        self.unlocked.insert(format!("BGM/{id}"));
        let Some(next_path) = next_path else {
            // Unbundled placeholder BGM cues (e.g. 顽童恶作剧, 暮色诗意) leave
            // the current audio playing; keep `self.bgm` on that active track
            // so a later `@bgm` for the same track does not fade out and
            // restart it, and saving/loading preserves the active music.
            return;
        };
        let same_music = self.bgm.as_deref().is_some_and(|current| {
            current.eq_ignore_ascii_case(id)
                || current.eq_ignore_ascii_case(next_path)
                || library
                    .bgm_audio(current)
                    .is_some_and(|path| path.eq_ignore_ascii_case(next_path))
        });
        self.bgm = Some(id.into());
        if !same_music {
            self.pending_bgm = Some(next_path.to_string());
            self.pending_bgm_fade = fade;
        }
    }

    fn advance_source(&mut self, library: &GameLibrary) {
        if self.wait_remaining > 0.0 {
            return;
        }
        self.reset_text();
        let mut pending_choices: Vec<ChoiceState> = Vec::new();
        for _ in 0..20_000 {
            let Some(script) = library.script(self.locale, &self.script_name) else {
                self.text = format!("[Missing script: {}]", self.script_name);
                return;
            };
            // Chapter-entry cue: runs for both title-menu entry and @goto.
            if self.ip == 0 && self.script_name.eq_ignore_ascii_case("stage3") {
                self.play_bgm("友情羁绊", 1.5, library);
            }
            let Some(line) = script.lines.get(self.ip).cloned() else {
                self.finished = true;
                self.text = if self.locale == Locale::Russian { "— КОНЕЦ —" } else { "— END —" }.into();
                return;
            };
            self.ip += 1;
            match line {
                Line::Label(_) => continue,
                Line::Text { speaker, text } if self.active() => {
                    let is_opening_line = script.lines[..self.ip.saturating_sub(1)]
                        .iter()
                        .all(|l| !matches!(l, Line::Text { .. }));
                    if is_opening_line
                        && self.background.is_none()
                        && speaker.is_none()
                        && self.actors.is_empty()
                        && let Some(title_bg) = chapter_title_background_for_script(&self.script_name)
                    {
                        self.background = Some(title_bg.to_string());
                        self.background_transition = "Fade".into();
                        self.background_duration = default_transition_duration();
                    }
                    let text = clean_markup(&interpolate(&text, &self.variables));
                    self.speaker = speaker.map(|v| {
                        library.speaker_name_with_variables(self.locale, &v, &self.variables)
                    });
                    self.text = text.clone();
                    self.printer_visible = true;
                    self.history.push(HistoryLine {
                        speaker: self.speaker.clone(),
                        text,
                    });
                    if self.history.len() > 400 {
                        self.history.drain(..100);
                    }
                    self.visual_revision += 1;
                    return;
                }
                Line::Text { .. } => continue,
                Line::Command(c) => {
                    let name = c.name.to_ascii_lowercase();
                    // Inline cues follow the visual cut without moving old save indices.
                    // Re-entering the same choice background keeps its music playing.
                    if matches!(name.as_str(), "back" | "char") && self.active() {
                        let fade = c.get("bgmFade").and_then(|v| v.parse().ok()).unwrap_or(0.0);
                        if c.get("stopBgm") == Some("true") {
                            self.stop_bgm(fade);
                        } else if let Some(id) = c.get("bgm") {
                            self.play_bgm(id, fade, library);
                        }
                    }
                    match name.as_str() {
                        "if" => {
                            let parent = self.active();
                            let yes = parent
                                && eval_condition(c.positional().unwrap_or(""), &self.variables);
                            self.if_stack.push(IfFrame {
                                parent_active: parent,
                                branch_taken: yes,
                                active: yes,
                            });
                            continue;
                        }
                        "elseif" => {
                            if let Some(old) = self.if_stack.pop() {
                                let yes = old.parent_active
                                    && !old.branch_taken
                                    && eval_condition(
                                        c.positional().unwrap_or(""),
                                        &self.variables,
                                    );
                                self.if_stack.push(IfFrame {
                                    parent_active: old.parent_active,
                                    branch_taken: old.branch_taken || yes,
                                    active: yes,
                                });
                            }
                            continue;
                        }
                        "else" => {
                            if let Some(old) = self.if_stack.pop() {
                                let yes = old.parent_active && !old.branch_taken;
                                self.if_stack.push(IfFrame {
                                    parent_active: old.parent_active,
                                    branch_taken: true,
                                    active: yes,
                                });
                            }
                            continue;
                        }
                        "endif" => {
                            self.if_stack.pop();
                            continue;
                        }
                        _ if !self.active() => continue,
                        "set" => {
                            parse_assignment(c.positional().unwrap_or(""), &mut self.variables);
                        }
                        "goto" => {
                            let target = c.positional().unwrap_or("").trim_matches('"');
                            // End cleanly at unavailable English episodes
                            // without a Chinese fallback or missing-script loop;
                            // keep the original goto and source indices intact.
                            if self.locale.uses_reviewed_chapter() && !target.starts_with('.')
                                && library.script(self.locale, target).is_none() {
                                self.finished = true;
                                self.auto = false;
                                self.skip = false;
                                self.text = if self.locale == Locale::Russian { "— КОНЕЦ —" } else { "— END —" }.into();
                                self.visual_revision += 1;
                                return;
                            }
                            self.jump(target, library);
                        },
                        "choice" => pending_choices.push(ChoiceState {
                            text: clean_markup(&interpolate(
                                c.positional().unwrap_or("…"),
                                &self.variables,
                            )),
                            target: c.get("goto").unwrap_or("").into(),
                            source_line: Some(self.ip - 1),
                        }),
                        "stop" => {
                            if !pending_choices.is_empty() {
                                self.choices = std::mem::take(&mut pending_choices);
                                self.visual_revision += 1;
                                return;
                            }
                            // mn-adv stops the script when there is no
                            // pending choice. Never fall through an ending's
                            // @stop into the next ending label or its rewards.
                            self.finished = true;
                            self.auto = false;
                            self.skip = false;
                            self.text = if self.locale == Locale::Russian { "— КОНЕЦ —" } else { "— END —" }.into();
                            self.visual_revision += 1;
                            return;
                        }
                        "back" => {
                            if let Some(id) = c.positional() {
                                // A cut can share the old camera or assignment slot. Do not
                                // insert instructions and shift saved positions in later scenes.
                                if let Some(assignment) = c.get("set") {
                                    parse_assignment(assignment, &mut self.variables);
                                }
                                if let Some(zoom) = c.get("zoom").and_then(|v| v.parse().ok()) {
                                    self.camera.zoom = zoom;
                                    self.camera_duration = 0.01;
                                    self.camera_revision = self.camera_revision.wrapping_add(1);
                                }
                                // A clean cut keeps the previous backdrop for the fade, but
                                // not its portraits or text box. The next line restores text.
                                if c.get("clear") == Some("true") {
                                    self.actors.clear();
                                    self.printer_visible = false;
                                }
                                // Start the cue on the same tick as the fade, without
                                // inserting an extra instruction into existing saves.
                                if let Some(cue) = c.get("sfx") {
                                    self.queue_sfx(cue, &c, library);
                                }
                                let (base, transition) = background_spec(id);
                                let resolved_cg = library.background(base);
                                let resolved = resolved_cg.or_else(|| chapter_title_background_for_id(base));
                                self.background = resolved.map(str::to_string);
                                if resolved_cg.is_some()
                                    && is_cg_reference(base)
                                    && library.cg_is_enabled(base)
                                {
                                    let normalized = base.trim_matches('"').replace('\\', "/");
                                    if let Some(name) = normalized.rsplit('/').next()
                                        && !name.is_empty()
                                    {
                                        self.unlocked.insert(format!("CG/{name}"));
                                    }
                                }
                                self.background_transition = transition.to_string();
                                self.background_duration = c
                                    .get("time")
                                    .and_then(|v| v.parse().ok())
                                    .unwrap_or(default_transition_duration())
                                    .max(0.01);
                                self.visual_revision += 1;
                                let should_wait = !c
                                    .get("wait")
                                    .is_some_and(|value| value.eq_ignore_ascii_case("false"));
                                if should_wait {
                                    // A hold extends the viewing time, not the fade itself.
                                    let hold = c.get("hold")
                                        .and_then(|v| v.parse::<f32>().ok())
                                        .filter(|v| v.is_finite() && *v > 0.0)
                                        .unwrap_or(0.0);
                                    self.wait_remaining = self.background_duration + hold;
                                    return;
                                }
                            }
                        }
                        "char" => {
                            if let Some(spec) = c.positional() {
                                // Some CGs already contain the speaking cast. Preserve the
                                // script's pose slots for save indices but skip their fades.
                                if Self::current_back(script, self.ip).is_some_and(|back|
                                    back.get("portraits") == Some("false")
                                    && self.background.is_some()
                                    && self.background.as_deref() == back.positional().and_then(|id| library.background(id)))
                                {
                                    continue;
                                }
                                if let Some(id) = c.get("unlock") {
                                    self.unlock(library, id);
                                }
                                // Finish returning from a cut-in before spawning the portrait.
                                // Resume this same command after the fade, preserving save indices.
                                if let Some(room) = c.get("returnTo").and_then(|id| library.background(id))
                                    && self.background.as_deref() != Some(room)
                                {
                                    self.background = Some(room.to_owned());
                                    self.background_transition = "Fade".into();
                                    self.background_duration = default_transition_duration();
                                    self.printer_visible = false;
                                    self.visual_revision += 1;
                                    self.wait_remaining = self.background_duration;
                                    self.ip -= 1;
                                    return;
                                }
                                if self.show_actor(spec, &c, library) {
                                    self.wait_remaining = default_transition_duration();
                                    return;
                                }
                            }
                        }
                        "hide" => {
                            if let Some(id) = c.positional() {
                                let old_len = self.actors.len();
                                self.actors.retain(|a| !a.id.eq_ignore_ascii_case(id));
                                if self.actors.len() != old_len {
                                    self.visual_revision += 1;
                                    self.wait_remaining = default_transition_duration();
                                    return;
                                }
                            }
                        }
                        "hidechars" => {
                            let had_actors = !self.actors.is_empty();
                            self.actors.clear();
                            self.visual_revision += 1;
                            if had_actors {
                                self.wait_remaining = default_transition_duration();
                                return;
                            }
                        }
                        "hideall" => {
                            let had_visuals = !self.actors.is_empty() || self.background.is_some();
                            self.actors.clear();
                            self.background = None;
                            self.background_transition = "Fade".into();
                            self.background_duration = default_transition_duration();
                            self.visual_revision += 1;
                            if had_visuals {
                                self.wait_remaining = default_transition_duration();
                                return;
                            }
                        }
                        "bgm" => {
                            if let Some(id) = c.positional() {
                                self.play_bgm(id, c.get("fade").and_then(|v| v.parse().ok()).unwrap_or(0.0), library);
                            }
                        }
                        "stopbgm" => self.stop_bgm(c.get("fade").and_then(|v| v.parse().ok()).unwrap_or(0.0)),
                        "sfx" | "playsfx" => {
                            if let Some(id) = c.positional() {
                                self.queue_sfx(id, &c, library);
                            }
                        }
                        "printer" => {
                            self.printer = c.positional().unwrap_or("Dialogue").into();
                            self.printer_visible = true;
                        }
                        "hideprinter" => self.printer_visible = false,
                        "resettext" => self.reset_text(),
                        "print" => {
                            let text = clean_markup(&interpolate(
                                c.positional().unwrap_or(""),
                                &self.variables,
                            ));
                            self.speaker = c
                                .get("author")
                                .map(|id| library.speaker_name_with_variables(self.locale, id, &self.variables));
                            self.text = text.clone();
                            self.printer_visible = true;
                            self.history.push(HistoryLine {
                                speaker: self.speaker.clone(),
                                text,
                            });
                            self.visual_revision += 1;
                            return;
                        }
                        "unlock" => {
                            if let Some(id) = c.positional() {
                                self.unlock(library, id);
                            }
                        }
                        // Legacy script command kept as a no-op to preserve script line indices (`ip`).
                        "tipupdate" => {}
                        "lockalltips" => {
                            self.unlocked.retain(|id| !id.starts_with("Tips/"));
                            self.pending_tip_notifications.clear();
                        }
                        "ach" => {
                            if let Some(id) = c.positional() {
                                self.unlocked.insert(format!("Achievement/{id}"));
                                // Both endings grant the song before credits or a return to title.
                                if id == "ACH_EP1_CLEAR" {
                                    self.unlock(library, "BGM/崇正学堂校歌");
                                }
                            }
                        }
                        "save" => self.pending_save = true,
                        "iap_gate" => {
                            if crate::build_mode::iap_paywall_enabled() {
                                let product = c
                                    .get("product")
                                    .or_else(|| c.positional())
                                    .unwrap_or("full_unlock");
                                // Keep ip positioned AT `@iap_gate` so reloading cannot bypass the paywall.
                                self.ip = self.ip.saturating_sub(1);
                                self.pending_iap_gate = Some(product.to_string());
                                self.auto = false;
                                self.skip = false;
                                return;
                            }
                        }
                        "camera" => {
                            if let Some(offset) = c.get("offset") {
                                let mut values = offset.split(',');
                                self.camera.offset_x =
                                    values.next().and_then(|v| v.parse().ok()).unwrap_or(0.0);
                                self.camera.offset_y =
                                    values.next().and_then(|v| v.parse().ok()).unwrap_or(0.0);
                            }
                            self.camera.zoom = c
                                .get("zoom")
                                .and_then(|v| v.parse().ok())
                                .unwrap_or(self.camera.zoom);
                            self.camera_duration = c
                                .get("time")
                                .and_then(|v| v.parse().ok())
                                .unwrap_or(default_camera_duration())
                                .max(0.01);
                            self.camera_revision = self.camera_revision.wrapping_add(1);
                        }
                        "spawn" => self.spawn_effect(&c),
                        "despawn" => {
                            // The shipped scripts only explicitly despawn the Unity
                            // SunShafts prefab. It has no persistent Rust equivalent.
                        }
                        "title" => {
                            self.finished = true;
                            self.text = if self.locale == Locale::Russian { "— КОНЕЦ —" } else { "— END —" }.into();
                            return;
                        }
                        "wait" => {
                            self.wait_remaining = c
                                .positional()
                                .and_then(|v| v.parse::<f32>().ok())
                                .unwrap_or(0.0)
                                .max(0.0);
                            if self.wait_remaining > 0.0 {
                                return;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        self.text = "[Runtime guard: too many immediate commands]".into();
    }

    fn queue_sfx(&mut self, id: &str, c: &mn_adv_script::Command, library: &GameLibrary) {
        let Some(path) = library.sfx(id) else { return };
        self.pending_sfx_events.push(PendingSfxEvent {
            path: path.to_string(),
            volume: c.get("volume").and_then(|v| v.parse().ok()).unwrap_or(1.0_f32).clamp(0.0, 1.0),
            delay: c.get("delay").and_then(|v| v.parse().ok()).unwrap_or(0.0_f32).max(0.0),
        });
    }

    fn spawn_effect(&mut self, command: &mn_adv_script::Command) {
        let Some(name) = command.positional() else {
            return;
        };
        let values: Vec<_> = command.get("params").unwrap_or("").split(',').collect();
        let number = |index: usize, fallback: f32| {
            values
                .get(index)
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(fallback)
        };
        let target = match name.to_ascii_lowercase().as_str() {
            "shakecamera" => ShakeTarget::Camera,
            "shakebackground" => ShakeTarget::Background,
            "shakecharacter" => {
                let Some(id) = values.first().filter(|v| !v.is_empty()) else {
                    return;
                };
                ShakeTarget::Character((*id).to_string())
            }
            "shakeprinter" => ShakeTarget::Printer,
            _ => return,
        };
        // The project's Unity effect prefabs encode strength as the second
        // argument; their own duration flags vary, so cap a readable pulse.
        let strength = number(1, number(0, 1.0)).abs().clamp(0.5, 8.0);
        let duration = number(2, 0.45).abs().clamp(0.15, 1.5);
        let serial = self.shake.as_ref().map_or(1, |s| s.serial.wrapping_add(1));
        self.shake = Some(ShakeState {
            target,
            strength,
            duration,
            serial,
        });
    }

    fn show_actor(
        &mut self,
        spec: &str,
        command: &mn_adv_script::Command,
        library: &GameLibrary,
    ) -> bool {
        let (id, requested_appearance) = spec
            .split_once('.')
            .map_or((spec, None), |(id, appearance)| (id, Some(appearance)));
        let tint_rgba = command.get("tint").and_then(parse_tint);
        let tint_grey = tint_rgba.map(|rgba| rgba == [0.5, 0.5, 0.5, 1.0]);
        let position = command.get("pos").and_then(parse_pair).or_else(|| {
            command
                .get("position")
                .and_then(parse_pair)
                .map(|[x, y]| [50.0 + x * 10.0, y * 5.0])
        });
        let scale = command.get("scale").and_then(|v| v.parse::<f32>().ok());
        let look_right = command.get("look").and_then(|value| {
            if value.eq_ignore_ascii_case("right") {
                Some(true)
            } else if value.eq_ignore_ascii_case("left") {
                Some(false)
            } else {
                None
            }
        });
        if let Some(actor) = self
            .actors
            .iter_mut()
            .find(|actor| actor.id.eq_ignore_ascii_case(id))
        {
            // In mn-adv, `@char id tint:...` updates the visible actor
            // without replacing its current appearance. Only an explicit
            // `id.appearance` is allowed to switch portraits.
            let appearance = requested_appearance
                .map(str::to_owned)
                .unwrap_or_else(|| actor.appearance.clone());
            if library.character_pose(id, &appearance).is_none() {
                return false;
            }
            actor.appearance = appearance;
            if let Some(grey) = tint_grey {
                actor.tint_grey = grey;
                actor.tint_rgba = tint_rgba;
            }
            if position.is_some() {
                actor.position = position;
            }
            if let Some(scale) = scale {
                actor.scale = scale.max(0.05);
            }
            if look_right.is_some() {
                actor.look_right = look_right;
            }
            self.visual_revision += 1;
            return true;
        }
        let appearance = requested_appearance.unwrap_or("normal");
        if library.character_pose(id, appearance).is_none() {
            return false;
        }
        if self.actors.len() >= 3 {
            self.actors.remove(0);
        }
        self.actors.push(ActorState {
            id: id.into(),
            appearance: appearance.into(),
            tint_grey: tint_grey.unwrap_or(false),
            tint_rgba,
            position,
            scale: scale.unwrap_or_else(default_actor_scale),
            look_right,
        });
        self.visual_revision += 1;
        true
    }
}

fn parse_tint(value: &str) -> Option<[f32; 4]> {
    let named = match value.to_ascii_lowercase().as_str() {
        "white" => Some([1.0, 1.0, 1.0, 1.0]),
        "grey" | "gray" => Some([0.5, 0.5, 0.5, 1.0]),
        "black" => Some([0.0, 0.0, 0.0, 1.0]),
        "red" => Some([1.0, 0.0, 0.0, 1.0]),
        "green" => Some([0.0, 0.5, 0.0, 1.0]),
        "blue" => Some([0.0, 0.0, 1.0, 1.0]),
        _ => None,
    };
    if named.is_some() {
        return named;
    }
    let hex = value.strip_prefix('#')?;
    let expanded = match hex.len() {
        3 | 4 => hex.chars().flat_map(|ch| [ch, ch]).collect::<String>(),
        6 | 8 => hex.to_string(),
        _ => return None,
    };
    let byte = |start: usize| u8::from_str_radix(&expanded[start..start + 2], 16).ok();
    Some([
        byte(0)? as f32 / 255.0,
        byte(2)? as f32 / 255.0,
        byte(4)? as f32 / 255.0,
        if expanded.len() == 8 {
            byte(6)? as f32 / 255.0
        } else {
            1.0
        },
    ])
}

fn parse_pair(value: &str) -> Option<[f32; 2]> {
    let mut parts = value.split(',');
    Some([
        parts.next()?.parse().ok()?,
        parts.next().unwrap_or("0").parse().ok()?,
    ])
}

fn default_true() -> bool {
    true
}

fn default_camera_duration() -> f32 {
    0.35
}

fn default_actor_scale() -> f32 {
    1.0
}

fn default_transition_duration() -> f32 {
    0.35
}

fn clean_markup(text: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in text.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    out.replace("\\n", "\n")
}

#[cfg(test)]
mod tests {
    use super::*;








    #[test]
    fn export_first_chapter_music_scope_when_requested() {
        let Ok(path) = std::env::var("MN_ADV_BGM_SCOPE_QA_DIR") else { return; };
        let library = GameLibrary::default();
        let mut references = Vec::new();
        for name in FIRST_CHAPTER_SCRIPTS {
            for (index,line) in library.script(Locale::Chinese,name).unwrap().lines.iter().enumerate() {
                if let Some(id) = script_bgm(line) {
                    references.push(serde_json::json!({"script":name,"runtime_index":index,"id":id,
                        "path":library.bgm_audio(id),"enabled":library.bgm_is_enabled(id)}));
                }
            }
        }
        std::fs::write(std::path::Path::new(&path).join("bgm-scope.json"),
            serde_json::to_vec_pretty(&serde_json::json!({"scripts":FIRST_CHAPTER_SCRIPTS,"references":references})).unwrap()).unwrap();
    }




    #[test]
    fn export_first_chapter_cg_scope_when_requested() {
        let Ok(path) = std::env::var("MN_ADV_CG_SCOPE_QA_DIR") else { return; };
        let library = GameLibrary::default();
        let mut references = Vec::new();
        for name in FIRST_CHAPTER_SCRIPTS {
            for (index, line) in library.script(Locale::Chinese, name).unwrap().lines.iter().enumerate() {
                let Line::Command(c) = line else { continue; };
                if !c.name.eq_ignore_ascii_case("back") { continue; }
                let Some(spec) = c.positional() else { continue; };
                let id = background_spec(spec).0;
                references.push(serde_json::json!({"script":name,"runtime_index":index,"reference":spec,
                    "resolved_path":lookup(&library.backgrounds,id),"cg":is_cg_reference(id)}));
            }
        }
        let assets = generated::BACKGROUNDS().iter().filter(|(id,_)| is_cg_reference(id))
            .map(|(id,path)| serde_json::json!({"id":id,"path":path,"enabled":library.cg_is_enabled(id)})).collect::<Vec<_>>();
        std::fs::write(std::path::Path::new(&path).join("cg-scope.json"),
            serde_json::to_vec_pretty(&serde_json::json!({"scripts":FIRST_CHAPTER_SCRIPTS,"assets":assets,"references":references})).unwrap()).unwrap();
    }


    #[test]
    fn localization_reuses_one_translation_for_repeated_source() {
        let base = "# start\na: 你好。\n@wait 1\na: 你好。\n@goto .end";
        let overlay = "# 1\n; a: 你好。\na: Сайн байна уу.\n";
        assert_eq!(merge_localization(base, overlay),
            "# start\na: Сайн байна уу.\n@wait 1\na: Сайн байна уу.\n@goto .end");
    }

    #[test]
    fn localization_identical_duplicate_entries_remain_reusable() {
        let overlay = "# 1\n; 好\nСайн\n\n# 1\n; 好\nСайн\n";
        assert_eq!(merge_localization("好\n好\n好", overlay), "Сайн\nСайн\nСайн");
    }

    #[test]
    fn localization_distinct_variants_keep_occurrence_order_and_fallback() {
        let overlay = "# 1\n; 好\nA\n\n# 1\n; 好\nB\n";
        assert_eq!(merge_localization("好\n好\n好", overlay), "A\nB\n好");
    }

    #[test]
    fn localization_reuse_requires_exact_source_and_preserves_missing_text() {
        let overlay = "# 1\n; a: 好\na: A\n\n# 2\n; 缺译\n\n";
        assert_eq!(merge_localization("a: 好\nb: 好\na: 好！\n缺译", overlay),
            "a: A\nb: 好\na: 好！\n缺译");
    }

    #[test]
    fn localization_reuses_complete_print_payload_without_changing_commands() {
        let base = "@print \"原文\" author:a\n@set flag=1\n@print \"原文\" author:a";
        let overlay = "# a\n; @print \"原文\" author:a\n@print \"Сайн\" author:a\n";
        assert_eq!(merge_localization(base, overlay),
            "@print \"Сайн\" author:a\n@set flag=1\n@print \"Сайн\" author:a");
    }


    #[test]
    fn all_packaged_music_and_effects_decode_to_end() {
        use bevy::audio::{AudioSource, Decodable};
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/mongolian-wind-demo");
        let mut paths = std::collections::BTreeSet::new();
        paths.extend(generated::AUDIO().iter().chain(generated::SFX().iter()).map(|(_, path)| *path));
        paths.insert("assets/audio/title-theme.mp3");
        for path in paths {
            let audio = AudioSource { bytes: std::fs::read(root.join(path)).expect(path).into() };
            let samples = std::panic::catch_unwind(|| audio.decoder().count());
            assert!(matches!(samples, Ok(n) if n > 0), "audio failed to decode: {path}");
        }
    }

    #[test]
    fn all_script_sfx_cues_resolve_to_assets() {
        let lib = GameLibrary::default();
        let mut missing = Vec::new();
        for ((locale, script_name), script) in &lib.scripts {
            for (index, line) in script.lines.iter().enumerate() {
                if let Line::Command(c) = line {
                    let cue = match c.name.as_str() {
                        "sfx" | "playsfx" => c.positional(),
                        "back" => c.get("sfx"),
                        _ => None,
                    };
                    if let Some(cue) = cue {
                        if lib.sfx(cue).is_none() {
                            missing.push(format!("{locale:?}/{script_name}#{} -> {cue}", index + 1));
                        }
                    }
                }
            }
        }
        assert!(missing.is_empty(), "unresolved SFX cues:\n{}", missing.join("\n"));
    }

    #[test]
    fn school_rules_unlocks_and_followup_continue_in_all_languages() {
        let library = GameLibrary::default();
        for locale in [Locale::Chinese, Locale::TraditionalChinese, Locale::Japanese, Locale::Mongolian, Locale::MongolianCyrillic] {
            let script = library.script(locale, "Stage1").unwrap();
            let ip = script.lines.iter().position(|line| matches!(line,
                Line::Command(c) if c.name == "unlock" && c.positional() == Some("Tips/037"))).unwrap();
            let mut session = Session::new(locale, "Stage1");
            session.ip = ip;
            // Background transitions yield until their timer finishes in the UI.
            for _ in 0..8 {
                session.wait_remaining = 0.0;
                session.advance(&library);
                if !session.text.is_empty() { break; }
            }
            assert!(session.unlocked.contains("Tips/037"));
            assert!(session.unlocked.contains("Tips/043"));
            assert!(!session.text.is_empty());
            for _ in 0..8 {
                session.wait_remaining = 0.0;
                session.advance(&library);
                if !session.text.is_empty() { break; }
            }
            assert_eq!(session.pending_bgm.as_deref(), library.audio("替换满洲娘"));
            assert!(!session.finished);
            assert!(!session.text.is_empty());
        }
    }


    fn export_demo_checkpoint(session: &Session, name: &str) {
        // Opt-in fixtures for testing the packaged player through its actual Load UI.
        // Never write checkpoints into a player's default save directory.
        if let Some(root) = std::env::var_os("MN_ADV_DEMO_QA_CHECKPOINTS") {
            let store = crate::save::SaveStore {
                root: Some(std::path::PathBuf::from(root).join(format!("{:?}-{name}", session.locale))),
            };
            store.save("slot1", session).unwrap();
            let prefs = crate::save::Preferences { locale: session.locale, locale_selected: true,
                ..Default::default() };
            store.save_preferences(&prefs);
        }
    }

    fn execution_state(session: &Session) -> serde_json::Value {
        let mut state = serde_json::to_value(session).unwrap();
        for key in ["locale", "text", "speaker", "history", "visual_revision", "choices"] {
            state.as_object_mut().unwrap().remove(key);
        }
        state
    }

    #[test]
    fn loading_restores_saved_bgm_without_replaying_script_or_sound_effects() {
        let library = GameLibrary::default();
        let path = library.audio("荒城の月").unwrap();
        for saved in [Some("荒城の月"), Some(path), None] {
            let mut session = Session::new(Locale::Japanese,"stage3");
            session.ip = 45;
            session.text = "途中の台詞".into();
            session.bgm = saved.map(str::to_string);
            session.pending_bgm = None;
            let json = serde_json::to_string(&session).unwrap();
            let mut loaded: Session = serde_json::from_str(&json).unwrap();
            loaded.pending_sfx = Some("old.wav".into());
            loaded.restore_audio_after_load(&library);
            assert_eq!(loaded.ip,45);
            assert_eq!(loaded.text,"途中の台詞");
            assert_eq!(loaded.bgm,session.bgm);
            assert_eq!(loaded.pending_bgm.as_deref(),Some(if saved.is_some() {path} else {""}));
            assert!(loaded.pending_sfx.is_none());
        }
    }


    #[test]
    fn second_chapter_switches_music_before_title_without_restarting_same_track() {
        let mut library = GameLibrary::default();
        let path = library.audio("友情羁绊").unwrap().to_string();
        for locale in [Locale::Chinese, Locale::TraditionalChinese, Locale::Japanese, Locale::Mongolian, Locale::MongolianCyrillic] {
            let mut session = Session::new(locale, "stage3");
            session.bgm = Some("草原之心".into());
            session.advance(&library);
            assert_eq!(session.ip, 2, "existing chapter-title save position stays stable");
            assert!(!session.text.is_empty());
            assert_eq!(session.bgm.as_deref(), Some("友情羁绊"));
            assert_eq!(session.pending_bgm.as_deref(), Some(path.as_str()));
            assert_eq!(session.pending_bgm_fade, 1.5);
            session.pending_bgm = None;
            session.advance(&library);
            assert!(session.pending_bgm.is_none());
        }
        library.scripts.insert((Locale::Chinese,"music-transition-test".into()), parse_script("@goto stage3").unwrap());
        let mut session = Session::new(Locale::Chinese,"music-transition-test");
        session.advance(&library);
        assert_eq!(session.bgm.as_deref(),Some("友情羁绊"));
        let mut same = Session::new(Locale::Chinese,"stage3");
        same.bgm = Some(path);
        same.advance(&library);
        assert!(same.pending_bgm.is_none(), "same underlying audio must not restart");
    }


    #[test]
    fn school_hymn_has_no_premature_senior_portrait_and_tip_numbers_are_consistent() {
        let library = GameLibrary::default();
        let original = library.script(Locale::Chinese, "Stage1").unwrap();
        let first = original.lines.iter().position(|line| matches!(line,
            Line::Text {text, ..} if text.starts_with("唯我学校，创自有清"))).unwrap();
        for locale in [Locale::Chinese, Locale::TraditionalChinese, Locale::Japanese, Locale::Mongolian, Locale::MongolianCyrillic] {
            let mut session = Session::new(locale, "Stage1");
            session.ip = first - 1;
            session.actors.push(ActorState {id:"yujieqing".into(),appearance:"yhappy2".into(),tint_grey:true,tint_rgba:None,position:None,scale:1.0,look_right:None});
            for _ in 0..4 {
                session.wait_remaining = 0.0;
                session.advance(&library);
                assert!(session.actors.iter().all(|a| a.id != "yujieqing"));
                if session.ip >= first + 2 { break; }
            }
            assert_eq!(session.ip, first + 2);
            assert!(library.script(locale,"Stage1").unwrap().lines.iter().skip(first+2).any(|line|
                matches!(line,Line::Command(c) if c.name == "char" && c.positional() == Some("yujieqing.yhappy2"))));
        }
        let tip = library.tip(Locale::Japanese, "043").unwrap();
        assert_eq!(tip.title, "崇正学堂学則の内容");
        assert!(tip.body.contains("第13節"));
        assert!(!tip.body.contains("第十三節"));
        assert_eq!(library.tip(Locale::Chinese,"043").unwrap().title,"崇正学堂学则内容");
    }

    #[test]
    fn all_locales_keep_canonical_script_positions_for_language_switching() {
        let library = GameLibrary::default();
        for ((locale, name), script) in &library.scripts {
            let original = library.script(Locale::Chinese, name).unwrap();
            assert_eq!(script.lines.len(), original.lines.len(), "{locale:?}/{name}");
            assert_eq!(script.labels, original.labels, "{locale:?}/{name}");
        }
    }

    #[test]
    fn switching_language_preserves_branch_progress_events_and_next_line() {
        let mut library = GameLibrary::default();
        for locale in [Locale::Chinese, Locale::TraditionalChinese, Locale::Japanese,
            Locale::Mongolian, Locale::MongolianCyrillic] {
            library.scripts.insert((locale, "switch-test".into()), parse_script(&format!(
                "@set n=7\n@if n == 7\n@if n > 0\n@unlock Tips/001\nFirst {locale:?}\nNext {locale:?}\n@endif\n@endif\nEnd")).unwrap());
        }
        let mut session = Session::new(Locale::Chinese, "switch-test");
        session.advance(&library);
        assert_eq!(session.text, "First Chinese");
        assert_eq!(session.if_stack.len(), 2);
        session.bgm = Some("unchanged.ogg".into());
        session.pending_bgm = Some("pending.ogg".into());
        session.pending_sfx_events.push(PendingSfxEvent {path:"effect.ogg".into(),volume:0.5,delay:1.0});
        session.paused = true;
        let before = execution_state(&session);
        let events = session.pending_tip_notifications.clone();
        for locale in [Locale::Japanese, Locale::MongolianCyrillic, Locale::TraditionalChinese,
            Locale::Mongolian, Locale::Chinese] {
            assert!(session.switch_locale(locale, &library));
            assert_eq!(session.text, format!("First {locale:?}"));
            assert_eq!(execution_state(&session), before);
            assert_eq!(session.pending_tip_notifications, events);
            assert_eq!(session.history.len(), 1);
            assert_eq!(session.history[0].text, session.text);
        }
        session.switch_locale(Locale::Japanese, &library);
        session.advance(&library);
        assert_eq!(session.text, "Next Japanese");
        assert_eq!(session.history.len(), 2);
    }

    #[test]
    fn switching_language_keeps_choices_including_legacy_saves() {
        let mut library = GameLibrary::default();
        for locale in [Locale::Chinese, Locale::Japanese] {
            library.scripts.insert((locale, "choices-test".into()), parse_script(&format!(
                "@choice \"Left {locale:?}\" goto:.left\n@choice \"Right {locale:?}\" goto:.right\n@stop\n# left\nLeft end {locale:?}\n@stop\n# right\nRight end {locale:?}")).unwrap());
        }
        let mut session = Session::new(Locale::Chinese, "choices-test");
        session.advance(&library);
        assert_eq!(session.choices.len(), 2);
        let before = execution_state(&session);
        for legacy in [false, true] {
            let mut trial = session.clone();
            if legacy { for choice in &mut trial.choices { choice.source_line = None; } }
            assert!(trial.switch_locale(Locale::Japanese, &library));
            assert_eq!(execution_state(&trial), before);
            assert_eq!(trial.choices[0].text, "Left Japanese");
            assert_eq!(trial.choices[1].text, "Right Japanese");
            assert_eq!(trial.choices[1].target, ".right");
            trial.choose(1, &library);
            assert_eq!(trial.text, "Right end Japanese");
        }
    }

    #[test]
    fn language_switch_during_wait_never_executes_commands() {
        let mut library = GameLibrary::default();
        for locale in [Locale::Chinese, Locale::Japanese] {
            library.scripts.insert((locale, "wait-test".into()), parse_script(
                "@wait 5\n@unlock Tips/001\nAfter wait").unwrap());
        }
        let mut session = Session::new(Locale::Chinese, "wait-test");
        session.advance(&library);
        let before = execution_state(&session);
        assert!(session.wait_remaining > 0.0);
        assert!(session.switch_locale(Locale::Japanese, &library));
        assert_eq!(execution_state(&session), before);
        assert!(session.pending_tip_notifications.is_empty());
        assert!(session.unlocked.is_empty());
    }

    #[test]
    fn tip_unlock_events_are_new_only_and_not_serialized() {
        let mut library = GameLibrary::default();
        library.scripts.insert((Locale::Chinese, "tip-notice-test".into()),
            parse_script("@unlock Tips/001\n@unlock Tips/001\n@unlock BGM/test\n@tipUpdate 002 content:\"名称|人物|内容\"\n第一句\n@unlock Tips/001\n第二句\n").unwrap());
        let mut session = Session::new(Locale::Chinese, "tip-notice-test");
        session.advance(&library);
        assert_eq!(session.pending_tip_notifications, ["001"]);
        assert!(!session.unlocked.contains("Tips/002"));
        let json = serde_json::to_string(&session).unwrap();
        assert!(!json.contains("pending_tip_notifications"));
        assert!(!json.contains("tip_updates"));
        let restored: Session = serde_json::from_str(&json).unwrap();
        assert!(restored.pending_tip_notifications.is_empty());
        assert!(restored.unlocked.contains("Tips/001"));
        session.pending_tip_notifications.clear();
        session.advance(&library);
        assert!(session.pending_tip_notifications.is_empty());
    }

}

#[cfg(test)]
mod english_integration_tests {
    use super::*;

    fn has_han(text: &str) -> bool {
        text.chars().any(|ch| ('\u{3400}'..='\u{9fff}').contains(&ch))
    }



    #[test]
    fn first_chapter_switch_to_english_preserves_story_effects() {
        let library = GameLibrary::default();
        let mut session = Session::new(Locale::Japanese, "Stage1");
        for _ in 0..2000 {
            session.wait_remaining = 0.0;
            session.advance(&library);
            if !session.choices.is_empty() { break; }
        }
        let ip = session.ip;
        let variables = session.variables.clone();
        let unlocked = session.unlocked.clone();
        let targets: Vec<_> = session.choices.iter().map(|c| c.target.clone()).collect();
        let audio = session.pending_sfx_events.clone();
        assert!(session.switch_locale(Locale::English, &library));
        assert_eq!(session.ip, ip);
        assert_eq!(session.variables, variables);
        assert_eq!(session.unlocked, unlocked);
        assert_eq!(session.choices.iter().map(|c| c.target.clone()).collect::<Vec<_>>(), targets);
        assert_eq!(session.pending_sfx_events.len(), audio.len());
        assert!(session.choices[0].text.starts_with("Be honest"));
        assert!(session.choices[1].text.starts_with("Keep it vague"));
        for locale in [Locale::Chinese, Locale::TraditionalChinese, Locale::Japanese,
            Locale::Mongolian, Locale::MongolianCyrillic, Locale::English] {
            assert!(session.switch_locale(locale, &library));
            assert_eq!(session.ip, ip);
            assert_eq!(session.unlocked, unlocked);
        }
    }

    #[test]
    fn later_chapters_cannot_silently_switch_to_missing_english() {
        let library = GameLibrary::default();
        let mut session = Session::new(Locale::Japanese, "stage_ep2");
        session.advance(&library);
        let before = serde_json::to_string(&session).unwrap();
        assert!(!session.switch_locale(Locale::English, &library));
        assert_eq!(serde_json::to_string(&session).unwrap(), before);
    }




}


#[cfg(test)]
mod english_browser_fixtures {
    use super::*;





    #[test]
    fn demo_glossary_tips_exist_for_chapters_1_and_2() {
        let library = GameLibrary::default();
        let zh_tips = library.tips(Locale::Chinese);
        assert!(!zh_tips.is_empty(), "demo should ship glossary entries");
        assert!(zh_tips.len() >= 20, "expected >= 20 demo tips, got {}", zh_tips.len());
        let expected: std::collections::BTreeSet<String> =
            zh_tips.iter().map(|t| t.id.clone()).collect();
        for locale in [Locale::Chinese, Locale::English, Locale::Russian] {
            let mut unlocked = std::collections::BTreeSet::new();
            for name in FIRST_CHAPTER_SCRIPTS {
                let script = library.script(locale, name).unwrap();
                for line in &script.lines {
                    if let Line::Command(cmd) = line {
                        if cmd.name == "unlock" || cmd.name == "char" {
                            let id = if cmd.name == "char" { cmd.get("unlock") } else { cmd.positional() };
                            if let Some(tip) = id.and_then(|id| id.strip_prefix("Tips/")) {
                                assert!(expected.contains(tip), "{locale:?}/{name}: unknown tip {tip}");
                                unlocked.insert(tip.to_string());
                            }
                        }
                    }
                }
            }
            assert!(!unlocked.is_empty(), "{locale:?} demo scripts must unlock tips");
        }
    }
}
