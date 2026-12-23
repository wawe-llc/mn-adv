//! Platform-neutral offline exporter for modern console ports (PS5 / Xbox / Switch).
//!
//! Compiles the validated `GameLibrary` (scripts, 7-language overlays, Tips,
//! character/BGM display names, asset index, and achievement/trophy catalog)
//! into a single deterministic JSON bundle consumed by the C++20 console runtime
//! in `ports/console-core/`.

use crate::{
    achievement::ACHIEVEMENTS,
    console_atlas::{FontAtlasManifest, build_font_atlas},
    model::{GameLibrary, Locale},
};
use mn_adv_script::{Line, Script};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

const ALL_LOCALES: [Locale; 7] = [
    Locale::Chinese,
    Locale::TraditionalChinese,
    Locale::Japanese,
    Locale::English,
    Locale::Russian,
    Locale::Mongolian,
    Locale::MongolianCyrillic,
];

fn locale_code(locale: Locale) -> &'static str {
    match locale {
        Locale::Chinese => "zh-Hans",
        Locale::TraditionalChinese => "zh-Hant",
        Locale::Japanese => "ja",
        Locale::English => "en",
        Locale::Russian => "ru",
        Locale::Mongolian => "mn-Mong",
        Locale::MongolianCyrillic => "mn-Cyrl",
    }
}

#[derive(Serialize)]
pub struct ConsoleBundle {
    pub schema_version: u32,
    pub locales: Vec<LocaleInfo>,
    pub scripts: BTreeMap<String, BTreeMap<String, ExportScript>>,
    pub assets: ExportAssets,
    pub character_names: BTreeMap<String, BTreeMap<String, String>>,
    pub bgm_names: BTreeMap<String, BTreeMap<String, String>>,
    pub tips: BTreeMap<String, Vec<ExportTip>>,
    pub trophies: Vec<ExportTrophy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_atlas: Option<FontAtlasManifest>,
}

#[derive(Serialize)]
pub struct LocaleInfo {
    pub code: &'static str,
    pub label: &'static str,
    pub vertical: bool,
}

#[derive(Serialize)]
pub struct ExportScript {
    pub labels: BTreeMap<String, usize>,
    pub lines: Vec<ExportLine>,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ExportLine {
    Label {
        name: String,
    },
    Text {
        speaker: Option<String>,
        text: String,
    },
    Cmd {
        name: String,
        pos: Vec<String>,
        named: Vec<(String, String)>,
    },
}

#[derive(Serialize)]
pub struct ExportAssets {
    pub backgrounds: BTreeMap<String, String>,
    pub characters: BTreeMap<String, String>,
    pub character_baked_right: BTreeMap<String, bool>,
    pub audio: BTreeMap<String, String>,
    pub audio_tracks: Vec<(String, String)>,
    pub sfx: BTreeMap<String, String>,
}

#[derive(Serialize)]
pub struct ExportTip {
    pub id: String,
    pub title: String,
    pub category: String,
    pub body: String,
}

#[derive(Serialize)]
pub struct ExportTrophy {
    pub trophy_id: u32,
    pub id: &'static str,
    pub xbox_id: &'static str,
    pub gamerscore: u32,
    pub trophy_grade: &'static str,
    pub trophy_points: u32,
    pub title: &'static str,
    pub description: &'static str,
    pub hidden: bool,
}

fn export_script(script: &Script) -> ExportScript {
    let labels = script
        .labels
        .iter()
        .map(|(k, v)| (k.clone(), *v))
        .collect();
    let lines = script
        .lines
        .iter()
        .map(|line| match line {
            Line::Label(name) => ExportLine::Label { name: name.clone() },
            Line::Text { speaker, text } => ExportLine::Text {
                speaker: speaker.clone(),
                text: text.clone(),
            },
            Line::Command(cmd) => ExportLine::Cmd {
                name: cmd.name.clone(),
                pos: cmd.positional.clone(),
                named: cmd.named.clone(),
            },
        })
        .collect();
    ExportScript { labels, lines }
}

pub fn build_console_bundle() -> ConsoleBundle {
    let lib = GameLibrary::default();

    let locales = ALL_LOCALES
        .iter()
        .map(|&loc| LocaleInfo {
            code: locale_code(loc),
            label: loc.label(),
            vertical: loc == Locale::Mongolian,
        })
        .collect();

    let mut scripts: BTreeMap<String, BTreeMap<String, ExportScript>> = BTreeMap::new();
    for ((loc, name), script) in &lib.scripts {
        scripts
            .entry(locale_code(*loc).to_string())
            .or_default()
            .insert(name.clone(), export_script(script));
    }

    let assets = ExportAssets {
        backgrounds: lib
            .backgrounds
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect(),
        characters: lib
            .characters
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect(),
        character_baked_right: lib
            .character_baked_right
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect(),
        audio: lib
            .audio
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect(),
        audio_tracks: lib.audio_tracks.clone(),
        sfx: lib
            .sfx
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect(),
    };

    let mut character_names: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    for ((loc, id), display) in &lib.character_names {
        character_names
            .entry(locale_code(*loc).to_string())
            .or_default()
            .insert(id.clone(), display.clone());
    }

    let mut bgm_names: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    for ((loc, id), display) in &lib.bgm_names {
        bgm_names
            .entry(locale_code(*loc).to_string())
            .or_default()
            .insert(id.clone(), display.clone());
    }

    let mut tips_map: BTreeMap<String, BTreeMap<String, ExportTip>> = BTreeMap::new();
    for ((loc, id), entry) in &lib.tips {
        tips_map
            .entry(locale_code(*loc).to_string())
            .or_default()
            .insert(
                id.clone(),
                ExportTip {
                    id: entry.id.clone(),
                    title: entry.title.clone(),
                    category: entry.category.clone(),
                    body: entry.body.clone(),
                },
            );
    }
    let tips = tips_map
        .into_iter()
        .map(|(loc, entries)| (loc, entries.into_values().collect()))
        .collect();

    // Trophy 0 is Platinum (300 pts); 1..=30 map 1-to-1 with ACHIEVEMENTS.
    // First 5 high-tier (40G) milestones are Gold (90 pts each = 450),
    // remaining 5 high-tier (40G) milestones are Silver (30 pts each = 150),
    // and 20 standard (30G) achievements are Bronze (15 pts each = 300).
    // Non-platinum total = 900 pts (1200 pts with Platinum), valid for PS5 Trophy2.
    let mut trophies = Vec::with_capacity(ACHIEVEMENTS.len() + 1);
    trophies.push(ExportTrophy {
        trophy_id: 0,
        id: "ACH_PLATINUM",
        xbox_id: "",
        gamerscore: 0,
        trophy_grade: "platinum",
        trophy_points: 300,
        title: "蒙古之风 崇正学堂篇",
        description: "获得全部奖杯",
        hidden: false,
    });
    let mut gold_count = 0usize;
    for (idx, ach) in ACHIEVEMENTS.iter().enumerate() {
        let (trophy_grade, trophy_points) = if ach.gamerscore >= 40 {
            if gold_count < 5 {
                gold_count += 1;
                ("gold", 90)
            } else {
                ("silver", 30)
            }
        } else {
            ("bronze", 15)
        };
        trophies.push(ExportTrophy {
            trophy_id: (idx as u32) + 1,
            id: ach.id,
            xbox_id: ach.xbox_id,
            gamerscore: ach.gamerscore,
            trophy_grade,
            trophy_points,
            title: ach.title,
            description: ach.description,
            hidden: ach.hidden,
        });
    }

    ConsoleBundle {
        schema_version: 1,
        locales,
        scripts,
        assets,
        character_names,
        bgm_names,
        tips,
        trophies,
        font_atlas: None,
    }
}

pub fn export_console_bundle_to_path(path: &std::path::Path) -> Result<ConsoleBundle, String> {
    let mut bundle = build_console_bundle();
    let out_dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| std::path::Path::new("."));
    std::fs::create_dir_all(out_dir)
        .map_err(|err| format!("create output dir failed: {err}"))?;

    let mut horizontal_chars: BTreeSet<char> = (' '..='~').collect();
    let mut mongolian_strings: BTreeSet<String> = BTreeSet::new();
    for info in &bundle.locales {
        if info.vertical {
            mongolian_strings.insert(info.label.to_string());
        } else {
            horizontal_chars.extend(info.label.chars());
        }
    }
    for (loc, loc_scripts) in &bundle.scripts {
        let is_mn = loc == "mn-Mong";
        for script in loc_scripts.values() {
            for line in &script.lines {
                if let ExportLine::Text { text, .. } = line {
                    if is_mn {
                        mongolian_strings.insert(text.clone());
                    } else {
                        horizontal_chars.extend(text.chars());
                    }
                } else if let ExportLine::Cmd { name, pos, .. } = line {
                    if name.eq_ignore_ascii_case("choice") {
                        if let Some(summary) = pos.first() {
                            if is_mn {
                                mongolian_strings.insert(summary.clone());
                            } else {
                                horizontal_chars.extend(summary.chars());
                            }
                        }
                    }
                }
            }
        }
    }
    for (loc, names) in &bundle.character_names {
        let is_mn = loc == "mn-Mong";
        for display in names.values() {
            if is_mn {
                mongolian_strings.insert(display.clone());
            } else {
                horizontal_chars.extend(display.chars());
            }
        }
    }
    for (loc, tips) in &bundle.tips {
        let is_mn = loc == "mn-Mong";
        for tip in tips {
            if is_mn {
                mongolian_strings.insert(tip.title.clone());
            } else {
                horizontal_chars.extend(tip.title.chars());
                horizontal_chars.extend(tip.body.chars());
            }
        }
    }
    for trophy in &bundle.trophies {
        horizontal_chars.extend(trophy.title.chars());
        horizontal_chars.extend(trophy.description.chars());
    }

    let atlas = build_font_atlas(out_dir, &horizontal_chars, &mongolian_strings)?;
    bundle.font_atlas = Some(atlas);

    let json = serde_json::to_string_pretty(&bundle)
        .map_err(|err| format!("serialize bundle failed: {err}"))?;
    std::fs::write(path, json).map_err(|err| format!("write bundle failed: {err}"))?;
    Ok(bundle)
}
