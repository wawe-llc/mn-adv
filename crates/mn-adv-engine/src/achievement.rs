use crate::model::Locale;

/// Mirrors `Assets/Scripts/Platform/AchievementIds.cs`,
/// `sdk/achievements_import.vdf`, and `xbox/achievements_xbox.json`.
/// Steam uses `id`; Xbox Live / Partner Center uses numeric `xbox_id` ("1".."30") totaling 1000G.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AchievementDefinition {
    pub id: &'static str,
    pub xbox_id: &'static str,
    pub gamerscore: u32,
    pub title: &'static str,
    pub description: &'static str,
    pub hidden: bool,
}

macro_rules! achievement {
    ($id:literal, $xbox_id:literal, $gamerscore:literal, $title:literal, $description:literal, $hidden:literal) => {
        AchievementDefinition {
            id: $id,
            xbox_id: $xbox_id,
            gamerscore: $gamerscore,
            title: $title,
            description: $description,
            hidden: $hidden,
        }
    };
}

// 20 standard achievements @ 35G (700G) + 5 milestone/ending/collection @ 60G (300G) = 1000G.
pub const ACHIEVEMENTS: [AchievementDefinition; 25] = [
    achievement!("ACH_CH1_CLEAR", "1", 35, "话起东风", "话起东风", false),
    achievement!("ACH_CH3_CLEAR", "2", 35, "学堂二三事", "学堂二三事", false),
    achievement!("ACH_CH4_CLEAR", "3", 35, "希突猛进", "希突猛进", false),
    achievement!("ACH_CH5_CLEAR", "4", 35, "园游会", "园游会", false),
    achievement!("ACH_CH6_CLEAR", "5", 35, "马背上的疾风", "马背上的疾风", false),
    achievement!("ACH_EP1_CLEAR", "6", 60, "第一篇·完", "通关 Ep1", false),
    achievement!("ACH_TRUE_ENDING", "7", 60, "猎鹰再展翅", "达成 Ep1 真结局", false),
    achievement!("ACH_NORMAL_ENDING", "8", 60, "草原的风", "达成 Ep1 普通结局", false),
    achievement!("ACH_BAD_DIMSUM", "9", 35, "今日休业", "点心摊大爆炸", true),
    achievement!("ACH_BROOCH_FOUND", "10", 35, "萨仁", "第一次仔细端详胸针", true),
    achievement!("ACH_BROOCH_GEM", "11", 35, "血化瑰宝", "发现胸针与红宝石的关联", true),
    achievement!(
        "ACH_BROOCH_LANTERN",
        "12",
        35,
        "嚴寒亦不可棄",
        "胸针对旧灯笼产生了反应",
        true
    ),
    achievement!("ACH_BROOCH_ALL", "13", 60, "身世之谜", "触发所有胸针相关事件", true),
    achievement!(
        "ACH_ROUTE_XIZHONGHE",
        "14",
        35,
        "兄弟义气",
        "《希突猛进》选择追随希中和",
        false
    ),
    achievement!(
        "ACH_ROUTE_LIBRARY",
        "15",
        35,
        "独自求索",
        "《希突猛进》选择去图书馆调查",
        false
    ),
    achievement!(
        "ACH_ROUTE_DUODUOBO",
        "16",
        35,
        "劝说笃多博",
        "《希突猛进》选择留下劝说",
        false
    ),
    achievement!("ACH_SAVE_STAGE", "17", 35, "救场英雄", "园游会上冲去救舞台", false),
    achievement!("ACH_RIDDLE_MASTER", "18", 35, "灯谜达人", "猜对全部灯谜", false),
    achievement!("ACH_JAPANESE_ACE", "19", 35, "日本語上手", "正确完成日语会话演示", false),
    achievement!("ACH_RACE_SECOND", "20", 35, "疾风亚军", "赛马获得第二名", false),
    achievement!("ACH_POISON_STOP", "21", 35, "正义之手", "阻止了下毒", false),
    achievement!("ACH_CG_HALF", "22", 35, "初见端倪", "收集 50% CG", false),
    achievement!("ACH_CG_ALL", "23", 60, "草原画卷", "收集全部 CG", false),
    achievement!("ACH_POEM_FOUND", "24", 35, "凤凰绝地云中战", "发现密室中的古诗", true),
    achievement!("ACH_BULLET_FOUND", "25", 35, "南部造兵厂", "发现子弹与纸条", true),
];

pub fn definition(id: &str) -> Option<&'static AchievementDefinition> {
    ACHIEVEMENTS.iter().find(|achievement| achievement.id == id)
}

/// Evaluates the 2 CG collection milestone achievements (`ACH_CG_HALF`, `ACH_CG_ALL`).
pub fn cg_collection_achievements(unlocked_cgs: usize, total_cgs: usize) -> Vec<&'static str> {
    if total_cgs == 0 {
        return Vec::new();
    }
    let mut unlocked = Vec::new();
    if unlocked_cgs.saturating_mul(2) >= total_cgs {
        unlocked.push("ACH_CG_HALF");
    }
    if unlocked_cgs >= total_cgs {
        unlocked.push("ACH_CG_ALL");
    }
    unlocked
}

#[cfg(test)]
const RUNTIME_EVALUATED_ACHIEVEMENTS: [&str; 2] = ["ACH_CG_HALF", "ACH_CG_ALL"];

#[cfg(any(test, any()))]
pub fn xbox_id_for(id: &str) -> Option<&'static str> {
    definition(id).map(|achievement| achievement.xbox_id)
}

fn localized_title(locale: Locale, id: &str) -> Option<&'static str> {
    match locale {
        Locale::Japanese => Some(match id {
            "ACH_CH1_CLEAR" => "東風に乗せて",
            "ACH_CH3_CLEAR" => "学堂での出来事",
            "ACH_CH4_CLEAR" => "希中和、猛進す",
            "ACH_CH5_CLEAR" => "園遊会",
            "ACH_CH6_CLEAR" => "馬上の疾風",
            "ACH_EP1_CLEAR" => "第一篇・完",
            "ACH_TRUE_ENDING" => "再び翼を広げる隼",
            "ACH_NORMAL_ENDING" => "草原の風",
            "ACH_BAD_DIMSUM" => "本日休業",
            "ACH_BROOCH_FOUND" => "サラ",
            "ACH_BROOCH_GEM" => "血が宝玉と化す",
            "ACH_BROOCH_LANTERN" => "厳寒にも捨つべからず",
            "ACH_BROOCH_ALL" => "出生の謎",
            "ACH_ROUTE_XIZHONGHE" => "義理の絆",
            "ACH_ROUTE_LIBRARY" => "独りの探求",
            "ACH_ROUTE_DUODUOBO" => "篤多博への説得",
            "ACH_SAVE_STAGE" => "舞台の救世主",
            "ACH_RIDDLE_MASTER" => "灯籠なぞかけの達人",
            "ACH_JAPANESE_ACE" => "日本語上手",
            "ACH_RACE_SECOND" => "疾風の準優勝",
            "ACH_POISON_STOP" => "正義の手",
            "ACH_CG_HALF" => "端緒を掴む",
            "ACH_CG_ALL" => "草原の絵巻",
            "ACH_POEM_FOUND" => "鳳凰絶地雲中戦",
            "ACH_BULLET_FOUND" => "南部造兵廠",
            _ => return None,
        }),
        Locale::Mongolian => Some(match id {
            "ACH_CH1_CLEAR" => "ᠳᠣᠷᠣᠨ᠎ᠠ\u{202F}ᠶᠢᠨ ᠰᠠᠯᠬᠢ",
            "ACH_CH3_CLEAR" => "ᠲᠠᠩᠬᠢᠮ\u{202F}ᠤᠨ ᠶᠠᠪᠤᠳᠠᠯ",
            "ACH_CH4_CLEAR" => "ᠰᠢ ᠵᠦᠩ ᠾᠧ\u{202F}ᠶᠢᠨ ᠳᠠᠪᠰᠢᠯᠲᠠ",
            "ACH_CH5_CLEAR" => "ᠴᠡᠩᠭᠦᠨ\u{202F}ᠦ ᠡᠳᠦᠷ",
            "ACH_CH6_CLEAR" => "ᠮᠣᠷᠢᠨ ᠳᠡᠯ ᠳᠡᠭᠡᠷᠡᠬᠢ ᠰᠠᠯᠬᠢ",
            "ACH_EP1_CLEAR" => "ᠨᠢᠭᠡᠳᠦᠭᠡᠷ ᠪᠦᠯᠦᠭ",
            "ACH_TRUE_ENDING" => "ᠰᠢᠩᠬᠣᠷ ᠳᠠᠬᠢᠨ ᠨᠢᠰᠦᠨ᠎ᠡ",
            "ACH_NORMAL_ENDING" => "ᠲᠠᠯ᠎ᠠ\u{202F}ᠶᠢᠨ ᠰᠠᠯᠬᠢ",
            "ACH_BAD_DIMSUM" => "ᠥᠨᠥᠳᠥᠷ ᠠᠮᠠᠷᠠᠨ᠎ᠠ",
            "ACH_BROOCH_FOUND" => "ᠰᠠᠷᠠᠨ",
            "ACH_BROOCH_GEM" => "ᠴᠢᠰᠤ ᠡᠷᠳᠡᠨᠢ",
            "ACH_BROOCH_LANTERN" => "ᠬᠦᠢᠲᠡᠨ\u{202F}ᠳᠦ ᠴᠤ ᠣᠷᠬᠢᠬᠤ ᠦᠭᠡᠢ",
            "ACH_BROOCH_ALL" => "ᠭᠠᠷᠤᠯ ᠤᠭᠰᠠᠭᠠᠨ\u{202F}ᠤ ᠨᠢᠭᠤᠴᠠ",
            "ACH_ROUTE_XIZHONGHE" => "ᠠᠨᠳᠠ\u{202F}ᠶᠢᠨ ᠵᠢᠷᠤᠮ",
            "ACH_ROUTE_LIBRARY" => "ᠭᠠᠭᠴᠠᠭᠠᠷ ᠡᠷᠢᠯᠬᠢᠯᠡᠬᠦ",
            "ACH_ROUTE_DUODUOBO" => "ᠳᠦᠳᠦᠣᠪᠣ\u{202F}ᠶᠢ ᠢᠲᠡᠭᠡᠭᠦᠯᠬᠦ",
            "ACH_SAVE_STAGE" => "ᠲᠠᠶᠢᠵᠠ ᠠᠪᠤᠷᠠᠭᠰᠠᠨ ᠪᠠᠭᠠᠲᠤᠷ",
            "ACH_RIDDLE_MASTER" => "ᠳᠡᠩᠯᠦᠦ\u{202F}ᠶᠢᠨ ᠲᠠᠭᠠᠪᠤᠷᠢ",
            "ACH_JAPANESE_ACE" => "ᠶᠠᠫᠣᠨ ᠬᠡᠯᠡᠨ\u{202F}ᠳᠦ ᠰᠠᠶᠢᠨ",
            "ACH_RACE_SECOND" => "ᠬᠤᠷᠳᠤᠨ ᠰᠠᠯᠬᠢ ᠬᠣᠶᠠᠳᠤᠭᠠᠷ",
            "ACH_POISON_STOP" => "ᠰᠢᠳᠤᠷᠭᠤ\u{202F}ᠶᠢᠨ ᠭᠠᠷ",
            "ACH_CG_HALF" => "ᠠᠩᠬᠠᠨ\u{202F}ᠤ ᠰᠡᠵᠦᠭᠦᠷ",
            "ACH_CG_ALL" => "ᠲᠠᠯ᠎ᠠ\u{202F}ᠶᠢᠨ ᠵᠢᠷᠤᠭ",
            "ACH_POEM_FOUND" => "ᠡᠭᠦᠯᠡᠨ ᠳᠤᠮᠳᠠᠬᠢ ᠭᠠᠯᠲᠤ ᠰᠢᠪᠠᠭᠤ",
            "ACH_BULLET_FOUND" => "ᠨᠠᠮᠪᠦ ᠵᠡᠪᠰᠡᠭ\u{202F}ᠦᠨ ᠦᠶᠢᠯᠡᠳᠪᠦᠷᠢ",
            _ => return None,
        }),
        Locale::MongolianCyrillic => Some(match id {
            "ACH_CH1_CLEAR" => "Дорнын салхиар эхэлсэн түүх",
            "ACH_CH3_CLEAR" => "Танхимын элдэв явдал",
            "ACH_CH4_CLEAR" => "Ши Чжунхэгийн давшлалт",
            "ACH_CH5_CLEAR" => "Цэнгүүний өдөр",
            "ACH_CH6_CLEAR" => "Морин дэл дээрх хуй салхи",
            "ACH_EP1_CLEAR" => "Нэгдүгээр бүлэг · Төгсгөл",
            "ACH_TRUE_ENDING" => "Шонхор дахин жигүүрээ дэлгэнэ",
            "ACH_NORMAL_ENDING" => "Талын салхи",
            "ACH_BAD_DIMSUM" => "Өнөөдөр амарна",
            "ACH_BROOCH_FOUND" => "Сараа",
            "ACH_BROOCH_GEM" => "Цус эрдэнэ болсон нь",
            "ACH_BROOCH_LANTERN" => "Идэр есөд ч орхихгүй",
            "ACH_BROOCH_ALL" => "Гарал үүслийн нууц",
            "ACH_ROUTE_XIZHONGHE" => "Андын журам",
            "ACH_ROUTE_LIBRARY" => "Ганцаараа эрэлхийлэх",
            "ACH_ROUTE_DUODUOBO" => "Дүдүобог ятгах",
            "ACH_SAVE_STAGE" => "Тайз аварсан баатар",
            "ACH_RIDDLE_MASTER" => "Дэнлүүний тааврын мастер",
            "ACH_JAPANESE_ACE" => "Япон хэлд гарамгай",
            "ACH_RACE_SECOND" => "Хурдан салхины дэд байр",
            "ACH_POISON_STOP" => "Шударга ёсны гар",
            "ACH_CG_HALF" => "Анхны сэжүүр",
            "ACH_CG_ALL" => "Талын зурагт хуудас",
            "ACH_POEM_FOUND" => "Үүлэн дундах галт шувуу",
            "ACH_BULLET_FOUND" => "Намбу зэвсгийн үйлдвэр",
            _ => return None,
        }),
        _ => None,
    }
}

pub fn unlocked_message(locale: Locale, id: &str) -> String {
    let fallback = definition(id)
        .map(|achievement| achievement.title)
        .unwrap_or(id);
    let title = localized_title(locale, id).unwrap_or(fallback);
    match locale {
        Locale::Chinese => format!("成就已解锁：{title}"),
        Locale::TraditionalChinese => format!("成就已解鎖：{}", crate::traditional::convert(title)),
        Locale::Japanese => format!("実績解除：{title}"),
        Locale::Mongolian => format!("ᠠᠮᠵᠢᠯᠲᠠ ᠨᠡᠭᠡᠭᠡᠭᠳᠡᠪᠡ {title}"),
        Locale::MongolianCyrillic => format!("Амжилт нээгдлээ: {title}"),
        Locale::English => crate::english::achievement_unlocked(id),
        Locale::Russian => crate::russian::achievement_unlocked(id),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn catalog_matches_the_twenty_five_steam_and_xbox_achievements() {
        assert_eq!(ACHIEVEMENTS.len(), 25);
        let unique = ACHIEVEMENTS
            .iter()
            .map(|achievement| achievement.id)
            .collect::<HashSet<_>>();
        assert_eq!(unique.len(), ACHIEVEMENTS.len());
        assert!(ACHIEVEMENTS.iter().all(|achievement| {
            achievement.id.starts_with("ACH_")
                && !achievement.title.is_empty()
                && !achievement.description.is_empty()
        }));
        assert_eq!(definition("ACH_CH1_CLEAR").unwrap().title, "话起东风");
        assert!(definition("ACH_BROOCH_FOUND").unwrap().hidden);
        assert!(definition("UNKNOWN").is_none());
    }

    #[test]
    fn chapter_clear_and_route_descriptions_match_five_chapter_story_order() {
        let expected_clears = [
            ("ACH_CH1_CLEAR", "话起东风"),
            ("ACH_CH3_CLEAR", "学堂二三事"),
            ("ACH_CH4_CLEAR", "希突猛进"),
            ("ACH_CH5_CLEAR", "园游会"),
            ("ACH_CH6_CLEAR", "马背上的疾风"),
        ];
        for (id, title) in expected_clears {
            let def = definition(id).unwrap();
            assert_eq!(def.title, title, "title mismatch for {id}");
            assert_eq!(def.description, def.title, "description mismatch for {id}");
        }
        for route_id in ["ACH_ROUTE_XIZHONGHE", "ACH_ROUTE_LIBRARY", "ACH_ROUTE_DUODUOBO"] {
            assert!(
                definition(route_id).unwrap().description.starts_with("《希突猛进》"),
                "{route_id} should reference 《希突猛进》"
            );
        }
    }



    #[test]
    fn unlock_message_uses_localized_system_copy_and_official_title() {
        assert_eq!(
            unlocked_message(Locale::Chinese, "ACH_CH1_CLEAR"),
            "成就已解锁：话起东风"
        );
        assert_eq!(
            unlocked_message(Locale::Japanese, "ACH_CH1_CLEAR"),
            "実績解除：東風に乗せて"
        );
        assert_eq!(
            unlocked_message(Locale::Chinese, "ACH_CUSTOM"),
            "成就已解锁：ACH_CUSTOM"
        );
        for achievement in ACHIEVEMENTS {
            for locale in [
                Locale::Japanese,
                Locale::Mongolian,
                Locale::MongolianCyrillic,
                Locale::English,
                Locale::Russian,
            ] {
                let message = unlocked_message(locale, achievement.id);
                assert!(
                    !message.contains(achievement.id),
                    "missing localized title for {:?} / {}",
                    locale,
                    achievement.id
                );
                if matches!(
                    locale,
                    Locale::Mongolian | Locale::MongolianCyrillic | Locale::English | Locale::Russian
                ) {
                    assert!(
                        !message.chars().any(|c| ('\u{4E00}'..='\u{9FFF}').contains(&c)),
                        "CJK leaked into {:?} achievement toast: {}",
                        locale,
                        message
                    );
                }
            }
        }
    }


    #[test]
    fn runtime_cg_collection_achievements_trigger_at_expected_thresholds() {
        assert!(cg_collection_achievements(0, 95).is_empty());
        assert!(cg_collection_achievements(47, 95).is_empty());
        assert_eq!(cg_collection_achievements(48, 95), vec!["ACH_CG_HALF"]);
        assert_eq!(cg_collection_achievements(94, 95), vec!["ACH_CG_HALF"]);
        assert_eq!(
            cg_collection_achievements(95, 95),
            vec!["ACH_CG_HALF", "ACH_CG_ALL"]
        );
    }
}
