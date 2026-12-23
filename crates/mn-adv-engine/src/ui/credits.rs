//! Scheme A (白底水墨回忆卷) Ending Credits synchronized to the Ep1 ending BGM.
use super::*;

pub(super) const CREDITS_BGM: &str = "assets/audio/title-theme.mp3";
pub(super) const CREDITS_DURATION: f32 = 104.8;
const SCROLL_START_TIME: f32 = 4.70;
const SCROLL_END_TIME: f32 = 96.20;
const GALLERY_START_TIME: f32 = 5.1;
const INK_RETURN_TIME: f32 = 95.2;
const SLIDE_CROSSFADE_SECS: f32 = 2.00;
const CREDITS_MOTE_COUNT: usize = 22;

/// 1-second normalized RMS energy curve extracted from the demo credits track (`0..=105s`).
pub(super) const CREDITS_MUSIC_ENERGY: [f32; 106] = [
    0.4913, 0.6705, 0.8194, 0.7533, 0.4319, 0.5919, 0.6979, 0.7099, 0.8330, 0.4516,
    0.4954, 0.8338, 0.8743, 0.6401, 0.9297, 0.6866, 0.6735, 0.5873, 0.7135, 0.6526,
    0.7411, 0.7454, 0.8266, 0.7820, 0.8342, 0.8148, 0.7933, 0.8902, 0.6347, 0.7677,
    0.6817, 0.6944, 0.8324, 0.6493, 0.7150, 0.5615, 0.6073, 0.7331, 0.5893, 0.5550,
    0.4842, 0.4026, 0.6583, 0.6507, 0.7478, 0.4807, 0.4912, 0.4735, 0.5815, 0.5164,
    0.3670, 0.5214, 0.7165, 0.8015, 1.0000, 0.7084, 0.5509, 0.5858, 0.6627, 0.5033,
    0.4109, 0.7201, 0.7249, 0.7485, 0.7392, 0.7157, 0.7470, 0.6541, 0.6382, 0.6170,
    0.6216, 0.6561, 0.6775, 0.6770, 0.7289, 0.6612, 0.7006, 0.7180, 0.7050, 0.6754,
    0.5320, 0.5808, 0.5155, 0.3065, 0.2651, 0.2751, 0.1836, 0.2179, 0.1789, 0.3281,
    0.1828, 0.1888, 0.3490, 0.2353, 0.1987, 0.1449, 0.1330, 0.1545, 0.1468, 0.1287,
    0.1600, 0.2300, 0.0888, 0.0334, 0.0191, 0.0000,
];

#[derive(Clone, Copy)]
pub(super) struct CreditsSlide {
    pub(super) start: f32,
    pub(super) end: f32,
    pub(super) aspect: f32,
    pub(super) asset: &'static str,
}

/// Chronological demo memory slides (Chapters 1-2 only).
pub(super) const CREDITS_SLIDES: [CreditsSlide; 3] = [
    CreditsSlide {
        start: 4.70,
        end: 35.0,
        aspect: 1.5,
        asset: "assets/ui/title-psd/background.jpg",
    },
    CreditsSlide {
        start: 35.0,
        end: 65.0,
        aspect: 1.5,
        asset: "assets/ui/title-psd/academy-op-background.jpg",
    },
    CreditsSlide {
        start: 65.0,
        end: 96.40,
        aspect: 16.0 / 9.0,
        asset: "assets/ui/title-psd/background.jpg",
    },
];

#[derive(Clone, Copy)]
pub(super) struct CreditsEntry {
    pub(super) zh_role: &'static str,
    pub(super) ja_role: &'static str,
    pub(super) en_role: &'static str,
    pub(super) ru_role: &'static str,
    pub(super) mn_cyrl_role: &'static str,
    pub(super) mn_mong_role: &'static str,
    pub(super) credit_zh: &'static str,
    pub(super) credit_ja: &'static str,
    pub(super) credit_en: &'static str,
    pub(super) credit_mn_cyrl: &'static str,
    pub(super) credit_mn_mong: &'static str,
}

#[derive(Clone, Copy)]
pub(super) struct CreditsSection {
    pub(super) title_zh: &'static str,
    pub(super) title_ja: &'static str,
    pub(super) title_en: &'static str,
    pub(super) title_ru: &'static str,
    pub(super) title_mn_cyrl: &'static str,
    pub(super) title_mn_mong: &'static str,
    pub(super) bibliography: bool,
    pub(super) entries: &'static [CreditsEntry],
}

pub(super) const CREDITS_SECTIONS: [CreditsSection; 10] = [
    CreditsSection {
        title_zh: "企画 · 监督",
        title_ja: "企画・監督",
        title_en: "DIRECTION & CONCEPT",
        title_ru: "РЕЖИССУРА И КОНЦЕПЦИЯ",
        title_mn_cyrl: "НАЙРУУЛГА БА САНАА",
        title_mn_mong: "ᠲᠥᠯᠦᠪᠯᠡᠯᠭᠡ᠂ ᠬᠢᠨᠠᠭᠴᠢ",
        bibliography: false,
        entries: &[
            CreditsEntry {
                zh_role: "企画 · 原作 · 监督",
                ja_role: "企画・原作・監督",
                en_role: "Director & Original Concept",
                ru_role: "Режиссура и идея",
                mn_cyrl_role: "Найруулга ба үндсэн санаа",
                mn_mong_role: "ᠲᠥᠯᠦᠪᠯᠡᠯᠭᠡ · ᠤᠭ ᠵᠤᠬᠢᠶᠠᠯ · ᠬᠢᠨᠠᠭᠴᠢ",
                credit_zh: "川島　竜希",
                credit_ja: "川島　竜希",
                credit_en: "Ryuki Kawashima",
                credit_mn_cyrl: "Кавашима Рюүки",
                credit_mn_mong: "ᠺᠠᠸᠠᠰᠢᠮᠠ ᠷᠢᠦ᠋ᠺᠢ",
            },
        ],
    },
    CreditsSection {
        title_zh: "剧本与历史考据",
        title_ja: "シナリオ・歴史考証",
        title_en: "SCENARIO & HISTORICAL RESEARCH",
        title_ru: "СЦЕНАРИЙ И ИСТОРИЯ",
        title_mn_cyrl: "ЗОХИОЛ БА ТҮҮХИЙН СУДАЛГАА",
        title_mn_mong: "ᠵᠦᠴᠦᠭᠡ\u{202F}ᠶᠢᠨ ᠵᠤᠬᠢᠶᠠᠯ ᠪᠠ ᠲᠡᠦᠬᠡ\u{202F}ᠶᠢᠨ ᠪᠠᠷᠢᠮᠲᠠ",
        bibliography: false,
        entries: &[
            CreditsEntry {
                zh_role: "剧本",
                ja_role: "シナリオ",
                en_role: "Scenario",
                ru_role: "Сценарий",
                mn_cyrl_role: "Зохиол",
                mn_mong_role: "ᠵᠦᠴᠦᠭᠡ\u{202F}ᠶᠢᠨ ᠵᠣᠬᠢᠶᠠᠯ",
                credit_zh: "風間　逸",
                credit_ja: "風間　逸",
                credit_en: "Itsu Kazama",
                credit_mn_cyrl: "Казама Ицү",
                credit_mn_mong: "ᠺᠠᠽᠠᠮᠠ ᠶᠢᠽ",
            },
            CreditsEntry {
                zh_role: "词条",
                ja_role: "用語集",
                en_role: "Glossary",
                ru_role: "Глоссарий",
                mn_cyrl_role: "Тайлбар толь",
                mn_mong_role: "ᠶᠠᠷᠢᠯᠴᠠᠭ᠎ᠠ",
                credit_zh: "風間　逸 / 永井カエル",
                credit_ja: "風間　逸 / 永井カエル",
                credit_en: "Itsu Kazama / Kaeru Nagai",
                credit_mn_cyrl: "Казама Ицү / Нагай Каэрү",
                credit_mn_mong: "ᠺᠠᠽᠠᠮᠠ ᠶᠢᠽ / ᠨᠠᠭᠠᠶ᠋ᠢ ᠺᠠᠶ᠋ᠢᠷᠦ",
            },
            CreditsEntry {
                zh_role: "史料监修 · 考据",
                ja_role: "史料監修・考証",
                en_role: "Historical Supervision",
                ru_role: "Историческая консультация",
                mn_cyrl_role: "Түүхийн хяналт, судалгаа",
                mn_mong_role: "ᠲᠡᠦᠬᠡ\u{202F}ᠶᠢᠨ ᠮᠠᠲ᠋ᠧᠷᠢᠶᠠᠯ\u{202F}ᠤᠨ ᠬᠢᠨᠠᠯᠲᠠ᠂ ᠪᠠᠷᠢᠮᠲᠠ",
                credit_zh: "スキタイ騎士 / ミンガド·ボラグ",
                credit_ja: "スキタイ騎士 / ミンガド・ボラグ",
                credit_en: "Scythian Knight / Minggad Borag",
                credit_mn_cyrl: "Сэкитай Баатар / Мянгад Булаг",
                credit_mn_mong: "ᠰᠡᠺᠢᠲᠠᠢ ᠪᠠᠭᠠᠲᠤᠷ / ᠮᠢᠩᠭᠠᠳ ᠪᠤᠯᠠᠭ",
            },
        ],
    },
    CreditsSection {
        title_zh: "剧情演出与动效",
        title_ja: "シナリオ演出・モーション",
        title_en: "SCRIPT DIRECTION & MOTION",
        title_ru: "ПОСТАНОВКА И АНИМАЦИЯ",
        title_mn_cyrl: "НАЙРУУЛГА БА ХӨДӨЛГӨӨН",
        title_mn_mong: "ᠵᠦᠴᠦᠭᠡ\u{202F}ᠶᠢᠨ ᠦᠢᠯᠡ ᠬᠦᠳᠡᠯᠦᠯ\u{202F}ᠦᠨ ᠵᠢᠷᠤᠭᠯᠠᠯ",
        bibliography: false,
        entries: &[
            CreditsEntry {
                zh_role: "剧情编辑 · 演出 · 动效",
                ja_role: "シナリオ編集・演出・モーション",
                en_role: "Script Editing, Direction & Motion",
                ru_role: "Редактура сценария, постановка и анимация",
                mn_cyrl_role: "Зохиол найруулга, хөдөлгөөн",
                mn_mong_role: "ᠵᠦᠴᠦᠭᠡ\u{202F}ᠶᠢᠨ ᠨᠠᠢᠷᠠᠭᠤᠯᠤᠭ᠎ᠠ · ᠦᠢᠯᠡ ᠬᠦᠳᠡᠯᠦᠯ\u{202F}ᠦᠨ ᠵᠢᠷᠤᠭᠯᠠᠯ",
                credit_zh: "天利　俊福",
                credit_ja: "天利　俊福",
                credit_en: "Toshifuku Amari",
                credit_mn_cyrl: "Амари Тошифүкү",
                credit_mn_mong: "ᠠᠮᠠᠷᠢ ᠲᠤᠰᠢᠹᠦᠺᠦ",
            },
        ],
    },
    CreditsSection {
        title_zh: "美术与视觉",
        title_ja: "美術・ビジュアル",
        title_en: "ART & VISUALS",
        title_ru: "ХУДОЖЕСТВЕННОЕ ОФОРМЛЕНИЕ",
        title_mn_cyrl: "ЗУРАГ БА ДҮРСЛЭЛ",
        title_mn_mong: "ᠵᠢᠷᠤᠭᠯᠠᠯ ᠪᠠ ᠳᠦᠷᠰᠦᠯᠡᠯ",
        bibliography: false,
        entries: &[
            CreditsEntry {
                zh_role: "角色设计 · 立绘",
                ja_role: "キャラクターデザイン・立ち絵",
                en_role: "Character Design & Sprites",
                ru_role: "Дизайн персонажей и портреты",
                mn_cyrl_role: "Дүрийн загвар",
                mn_mong_role: "ᠳᠦᠷᠢ\u{202F}ᠶᠢᠨ ᠵᠠᠭᠪᠤᠷ · ᠲᠦᠷᠰᠤ ᠵᠢᠷᠤᠭ",
                credit_zh: "折木　昭一",
                credit_ja: "折木　昭一",
                credit_en: "Shoichi Oriki",
                credit_mn_cyrl: "Орики Шюүичи",
                credit_mn_mong: "ᠤᠷᠢᠺᠢ ᠰᠢᠶᠥᠤᠶ᠋ᠢᠴᠢ",
            },
            CreditsEntry {
                zh_role: "场景背景 · 事件 CG",
                ja_role: "背景美術・イベントCG",
                en_role: "Backgrounds & Event CG",
                ru_role: "Фоны и сюжетные иллюстрации",
                mn_cyrl_role: "Орчны болон үйл явдлын зураг",
                mn_mong_role: "ᠠᠷᠤ ᠦᠵᠡᠭᠳᠡᠯ · ᠦᠢᠯᠡ ᠶᠠᠪᠤᠳᠠᠯ\u{202F}ᠤᠨ CG ᠳᠦᠷᠰᠥᠯᠡᠯ",
                credit_zh: "折木　昭一",
                credit_ja: "折木　昭一",
                credit_en: "Shoichi Oriki",
                credit_mn_cyrl: "Орики Шюүичи",
                credit_mn_mong: "ᠤᠷᠢᠺᠢ ᠰᠢᠶᠥᠤᠶ᠋ᠢᠴᠢ",
            },
            CreditsEntry {
                zh_role: "UI 设计",
                ja_role: "UIデザイン",
                en_role: "UI Design",
                ru_role: "UI-дизайн",
                mn_cyrl_role: "Интерфейс",
                mn_mong_role: "UI ᠵᠢᠷᠤᠭ ᠲᠥᠯᠦᠪᠯᠡᠯᠭᠡ",
                credit_zh: "折木　昭一",
                credit_ja: "折木　昭一",
                credit_en: "Shoichi Oriki",
                credit_mn_cyrl: "Орики Шюүичи",
                credit_mn_mong: "ᠤᠷᠢᠺᠢ ᠰᠢᠶᠥᠤᠶ᠋ᠢᠴᠢ",
            },
            CreditsEntry {
                zh_role: "蒙文书法 · 题字",
                ja_role: "モンゴル語題字・書道",
                en_role: "Mongolian Calligraphy",
                ru_role: "Монгольская каллиграфия",
                mn_cyrl_role: "Уран бичлэг",
                mn_mong_role: "ᠮᠣᠩᠭᠣᠯ ᠤᠷᠠᠨ ᠪᠢᠴᠢᠯᠭᠡ",
                credit_zh: "ミンガド·ボラグ",
                credit_ja: "ミンガド・ボラグ",
                credit_en: "Minggad Borag",
                credit_mn_cyrl: "Мянгад Булаг",
                credit_mn_mong: "ᠮᠢᠩᠭᠠᠳ ᠪᠤᠯᠠᠭ",
            },
        ],
    },
    CreditsSection {
        title_zh: "音乐与音效",
        title_ja: "音楽・音響",
        title_en: "AUDIO",
        title_ru: "АУДИО",
        title_mn_cyrl: "ДУУ ХӨГЖИМ",
        title_mn_mong: "ᠳᠠᠭᠤ ᠬᠥᠭᠵᠢᠮ",
        bibliography: false,
        entries: &[
            CreditsEntry {
                zh_role: "音乐 · 音效",
                ja_role: "音楽・効果音",
                en_role: "Music & Sound Effects",
                ru_role: "Музыка и звуковые эффекты",
                mn_cyrl_role: "Хөгжим ба дууны эффект",
                mn_mong_role: "ᠬᠥᠭᠵᠢᠮ\u{202F}ᠤᠨ ᠲᠤᠬᠢᠷᠠᠭᠤᠯᠭ᠎ᠠ",
                credit_zh: "haku / Batmunkh",
                credit_ja: "haku / Batmunkh",
                credit_en: "haku / Batmunkh",
                credit_mn_cyrl: "Хаку / Батмөнх",
                credit_mn_mong: "haku / ᠪᠠᠲᠤᠮᠥᠩᠬᠡ",
            },
        ],
    },
    CreditsSection {
        title_zh: "程序与引擎",
        title_ja: "プログラム・エンジン",
        title_en: "PROGRAMMING & ENGINEERING",
        title_ru: "ПРОГРАММИРОВАНИЕ И ДВИЖОК",
        title_mn_cyrl: "ПРОГРАМ БА ХӨДӨЛГҮҮР",
        title_mn_mong: "ᠲᠧᠭᠨᠢᠭ ᠮᠡᠷᠭᠡᠵᠢᠯ",
        bibliography: false,
        entries: &[
            CreditsEntry {
                zh_role: "程序 · 系统开发",
                ja_role: "プログラム・システム開発",
                en_role: "Programming & System",
                ru_role: "Программирование и система",
                mn_cyrl_role: "Програм хангамж",
                mn_mong_role: "ᠲᠧᠭᠨᠢᠭ ᠮᠡᠷᠭᠡᠵᠢᠯ · ᠰᠢᠰᠲ᠋ᠧᠮ ᠬᠥᠭᠵᠢᠭᠦᠯᠦᠯᠲᠡ",
                credit_zh: "川島　竜希 / 白河　愁",
                credit_ja: "川島　竜希 / 白河　愁",
                credit_en: "Ryuki Kawashima / Shu Shirakawa",
                credit_mn_cyrl: "Кавашима Рюүки / Ширакава Шюү",
                credit_mn_mong: "ᠺᠠᠸᠠᠰᠢᠮᠠ ᠷᠢᠦ᠋ᠺᠢ / ᠰᠢᠷᠠᠺᠠᠸᠠ ᠰᠢᠶᠦ",
            },
            CreditsEntry {
                zh_role: "传统蒙文竖排引擎",
                ja_role: "伝統モンゴル文字 縦組エンジン",
                en_role: "Traditional Mongolian Typography",
                ru_role: "Вертикальная вёрстка монгольского письма",
                mn_cyrl_role: "Уйгаржин монгол бичгийн систем",
                mn_mong_role: "ᠤᠯᠠᠮᠵᠢᠯᠠᠯᠲᠤ ᠮᠣᠩᠭᠣᠯ ᠪᠢᠴᠢᠭ\u{202F}ᠦᠨ ᠦᠰᠦᠭ ᠥᠷᠥᠯᠲᠡ\u{202F}ᠶᠢᠨ ᠬᠥᠳᠡᠯᠭᠡᠭᠦᠷ",
                credit_zh: "川島　竜希",
                credit_ja: "川島　竜希",
                credit_en: "Ryuki Kawashima",
                credit_mn_cyrl: "Кавашима Рюүки",
                credit_mn_mong: "ᠺᠠᠸᠠᠰᠢᠮᠠ ᠷᠢᠦ᠋ᠺᠢ",
            },
        ],
    },
    CreditsSection {
        title_zh: "多语言本地化",
        title_ja: "多言語ローカライズ",
        title_en: "LOCALIZATION",
        title_ru: "ЛОКАЛИЗАЦИЯ",
        title_mn_cyrl: "ОЛОН ХЭЛНИЙ ОРЧУУЛГА",
        title_mn_mong: "ᠣᠯᠠᠨ ᠬᠡᠯᠡᠨ\u{202F}ᠦ ᠣᠷᠴᠢᠭᠤᠯᠭ᠎ᠠ",
        bibliography: false,
        entries: &[
            CreditsEntry {
                zh_role: "简体中文",
                ja_role: "中国語（簡体字）",
                en_role: "Simplified Chinese",
                ru_role: "Упрощённый китайский",
                mn_cyrl_role: "Хялбаршуулсан хятад хэл",
                mn_mong_role: "ᠤᠷᠴᠢᠮ ᠦᠶ᠎ᠡ\u{202F}ᠶᠢᠨ ᠬᠢᠲᠠᠳ ᠬᠡᠯᠡ",
                credit_zh: "風間　逸",
                credit_ja: "風間　逸",
                credit_en: "Itsu Kazama",
                credit_mn_cyrl: "Казама Ицү",
                credit_mn_mong: "ᠺᠠᠽᠠᠮᠠ ᠶᠢᠽ",
            },
            CreditsEntry {
                zh_role: "繁體中文",
                ja_role: "中国語（繁体字）",
                en_role: "Traditional Chinese",
                ru_role: "Традиционный китайский",
                mn_cyrl_role: "Уламжлалт хятад хэл",
                mn_mong_role: "ᠤᠯᠠᠮᠵᠢᠯᠠᠯᠲᠤ ᠬᠢᠲᠠᠳ ᠬᠡᠯᠡ",
                credit_zh: "風間　逸",
                credit_ja: "風間　逸",
                credit_en: "Itsu Kazama",
                credit_mn_cyrl: "Казама Ицү",
                credit_mn_mong: "ᠺᠠᠽᠠᠮᠠ ᠶᠢᠽ",
            },
            CreditsEntry {
                zh_role: "日本語",
                ja_role: "日本語",
                en_role: "Japanese",
                ru_role: "Японский",
                mn_cyrl_role: "Япон хэл",
                mn_mong_role: "ᠶᠠᠫᠣᠨ ᠬᠡᠯᠡ",
                credit_zh: "風間　逸 / ミンガド·ボラグ",
                credit_ja: "風間　逸 / ミンガド・ボラグ",
                credit_en: "Itsu Kazama / Minggad Borag",
                credit_mn_cyrl: "Казама Ицү / Мянгад Булаг",
                credit_mn_mong: "ᠺᠠᠽᠠᠮᠠ ᠶᠢᠽ / ᠮᠢᠩᠭᠠᠳ ᠪᠤᠯᠠᠭ",
            },
            CreditsEntry {
                zh_role: "传统蒙古文 (mn-Mong)",
                ja_role: "伝統モンゴル文字 (mn-Mong)",
                en_role: "Traditional Mongolian (mn-Mong)",
                ru_role: "Традиционный монгольский (mn-Mong)",
                mn_cyrl_role: "Уйгаржин монгол бичиг (mn-Mong)",
                mn_mong_role: "ᠤᠯᠠᠮᠵᠢᠯᠠᠯᠲᠤ ᠮᠣᠩᠭᠣᠯ ᠪᠢᠴᠢᠭ (mn-Mong)",
                credit_zh: "ミンガド·ボラグ",
                credit_ja: "ミンガド・ボラグ",
                credit_en: "Minggad Borag",
                credit_mn_cyrl: "Мянгад Булаг",
                credit_mn_mong: "ᠮᠢᠩᠭᠠᠳ ᠪᠤᠯᠠᠭ",
            },
            CreditsEntry {
                zh_role: "西里尔蒙古文 (mn-Cyrl)",
                ja_role: "キリルモンゴル文字 (mn-Cyrl)",
                en_role: "Cyrillic Mongolian (mn-Cyrl)",
                ru_role: "Монгольский кириллица (mn-Cyrl)",
                mn_cyrl_role: "Кирилл монгол бичиг (mn-Cyrl)",
                mn_mong_role: "ᠺᠢᠷᠢᠯᠯ ᠮᠣᠩᠭᠣᠯ ᠪᠢᠴᠢᠭ (mn-Cyrl)",
                credit_zh: "Duinkharjav Dashdelger",
                credit_ja: "Duinkharjav Dashdelger",
                credit_en: "Duinkharjav Dashdelger",
                credit_mn_cyrl: "Дуйнхаржав Дашдэлгэр",
                credit_mn_mong: "ᠳᠦᠩᠬᠠᠷᠵᠠᠪ\u{202F}ᠶᠢᠨ ᠳᠠᠰᠢᠳᠡᠯᠭᠡᠷ",
            },
            CreditsEntry {
                zh_role: "English",
                ja_role: "English",
                en_role: "English",
                ru_role: "Английский",
                mn_cyrl_role: "Англи хэл",
                mn_mong_role: "ᠠᠩᠭᠯᠢ ᠬᠡᠯᠡ",
                credit_zh: "白河　愁",
                credit_ja: "白河　愁",
                credit_en: "Shu Shirakawa",
                credit_mn_cyrl: "Ширакава Шюү",
                credit_mn_mong: "ᠰᠢᠷᠠᠺᠠᠸᠠ ᠰᠢᠶᠦ",
            },
        ],
    },
    CreditsSection {
        title_zh: "测试与特别鸣谢",
        title_ja: "テスト・スペシャルサンクス",
        title_en: "QA & SPECIAL THANKS",
        title_ru: "ТЕСТИРОВАНИЕ И БЛАГОДАРНОСТИ",
        title_mn_cyrl: "ШАЛГАЛТ БА ТАЛАРХАЛ",
        title_mn_mong: "ᠲᠤᠷᠰᠢᠯᠲᠠ ᠪᠠ ᠲᠠᠯᠠᠷᠬᠠᠯ",
        bibliography: false,
        entries: &[
            CreditsEntry {
                zh_role: "实机测试",
                ja_role: "プレイテスト",
                en_role: "Playtesting",
                ru_role: "Тестирование",
                mn_cyrl_role: "Туршилт",
                mn_mong_role: "ᠲᠧᠭᠨᠢᠭ\u{202F}ᠤᠨ ᠰᠢᠯᠭᠠᠯᠲᠠ",
                credit_zh: "リョウカケン / チョウセン",
                credit_ja: "リョウカケン / チョウセン",
                credit_en: "Ryokaken / Chosen",
                credit_mn_cyrl: "Риокакэн / Чиосэн",
                credit_mn_mong: "ᠷᠢᠣᠺᠠᠺᠧᠨ / ᠴᠢᠣᠰᠧᠨ",
            },
            CreditsEntry {
                zh_role: "特别鸣谢（个人）",
                ja_role: "スペシャルサンクス（個人）",
                en_role: "Special Thanks (Individuals)",
                ru_role: "Особая благодарность (частные лица)",
                mn_cyrl_role: "Онцгой талархал (хувь хүмүүс)",
                mn_mong_role: "ᠬᠠᠮᠲᠤᠷᠠᠨ ᠠᠵᠢᠯᠯᠠᠭᠰᠠᠨ ᠬᠤᠪᠢ ᠬᠦᠮᠦᠰ",
                credit_zh: "アラタンブフ / モンホ / 呉　鉄山\n楊　徳昌 / 楊　效娴 / 楊　倩娴",
                credit_ja: "アラタンブフ / モンホ / 呉　鉄山\n楊　徳昌 / 楊　效嫻 / 楊　倩嫻",
                credit_en: "Alatanbuhu / Monho / Tieshan Wu\nDechang Yang / Xiaoxian Yang / Qianxian Yang",
                credit_mn_cyrl: "Алтанбөх / Мөнх / Ү Тешань\nЯн Дэчан / Ян Шяосянь / Ян Цяньсянь",
                credit_mn_mong: "ᠠᠯᠲᠠᠨᠪᠥᠬᠡ / ᠮᠥᠩᠬᠡ / ᠡᠤ ᠲᠢᠶᠧ ᠱᠠᠨ\nᠶᠠᠩ ᠳᠧ ᠴᠠᠩ / ᠶᠠᠩ ᠰᠢᠶᠣᠤ ᠰᠢᠶᠠᠨ / ᠶᠠᠩ ᠴᠢᠶᠠᠨ ᠰᠢᠶᠠᠨ",
            },
            CreditsEntry {
                zh_role: "特别鸣谢（协力团体）",
                ja_role: "協力団体・法人",
                en_role: "Special Thanks (Organizations)",
                ru_role: "Особая благодарность (организации)",
                mn_cyrl_role: "Хамтран ажилласан байгууллагууд",
                mn_mong_role: "ᠬᠠᠮᠲᠤᠷᠠᠨ ᠠᠵᠢᠯᠯᠠᠭᠰᠠᠨ ᠪᠠᠢᠭᠤᠯᠤᠭ᠎ᠠ ᠨᠢᠭᠡᠴᠡ",
                credit_zh: "株式会社ARVAS / モンゴル料理アンダ",
                credit_ja: "株式会社ARVAS / モンゴル料理アンダ",
                credit_en: "ARVAS Co., Ltd. / Mongolian Restaurant Anda",
                credit_mn_cyrl: "ARVAS Хувьцаат Компани / Анда Монгол Хоолны Газар",
                credit_mn_mong: "ARVAS ᠬᠤᠪᠢᠴᠠᠭᠠᠲᠤ ᠺᠣᠮᠫᠠᠨᠢ / ᠠᠨᠳᠠ ᠮᠤᠩᠭᠤᠯ ᠬᠤᠭᠤᠯᠠᠨ ᠭᠡᠷ",
            },
        ],
    },
    CreditsSection {
        title_zh: "主要参考文献与史料",
        title_ja: "参考文献・史料",
        title_en: "REFERENCES & HISTORICAL SOURCES",
        title_ru: "ИСТОЧНИКИ И ЛИТЕРАТУРА",
        title_mn_cyrl: "АШИГЛАСАН НОМ ЗҮЙ БА ЭХ СУРВАЛЖ",
        title_mn_mong: "ᠯᠠᠪᠯᠠᠬᠤ ᠨᠣᠮ ᠵᠦᠢ ᠪᠠ ᠲᠡᠦᠬᠡᠨ ᠰᠤᠷᠪᠤᠯᠵᠢ",
        bibliography: true,
        entries: &[
            CreditsEntry {
                zh_role: "河原操子 著 · 1909年（1969年芙蓉书房改题再版《カラチン王妃と私》）",
                ja_role: "河原操子 著・1909年（1969年 芙蓉書房より『カラチン王妃と私』として改題再刊）",
                en_role: "Misako Kawahara, 1909 (reissued 1969, Fuyo Shobo)",
                ru_role: "Мисако Кавахара, 1909 (переизд. 1969, Фуё Сёбо)",
                mn_cyrl_role: "河原操子 著 · 1909年（1969年芙蓉书房改题再版《カラチン王妃と私》）",
                mn_mong_role: "河原操子 著 · 1909年（1969年芙蓉书房改题再版《カラチン王妃と私》）",
                credit_zh: "《蒙古土産》",
                credit_ja: "『蒙古土産』",
                credit_en: "Moko Miyage / Karachin Ohi to Watashi",
                credit_mn_cyrl: "《蒙古土産》",
                credit_mn_mong: "《蒙古土産》",
            },
            CreditsEntry {
                zh_role: "善邻协会调查部 编 · 改造社 · 1938年",
                ja_role: "善隣協会調査部 編・改造社・昭和13年（1938年）",
                en_role: "Zenrin Kyokai Research Dept., Kaizosha, 1938",
                ru_role: "Общество Дзэнрин, Кайдзося, 1938",
                mn_cyrl_role: "善邻协会调查部 编 · 改造社 · 1938年",
                mn_mong_role: "善邻协会调查部 编 · 改造社 · 1938年",
                credit_zh: "《蒙古大观 昭和13年版》",
                credit_ja: "『蒙古大観 昭和13年版』",
                credit_en: "Moko Taikan (1938 Edition)",
                credit_mn_cyrl: "《蒙古大观 昭和13年版》",
                credit_mn_mong: "《蒙古大观 昭和13年版》",
            },
            CreditsEntry {
                zh_role: "日本国立国会图书馆数字馆藏 · 出版者与刊年不详",
                ja_role: "国立国会図書館デジタルコレクション所蔵（出版者・刊年不明）",
                en_role: "National Diet Library Digital Collections (pub. & date unknown)",
                ru_role: "Цифровая коллекция НПБ Японии (изд. и год неизв.)",
                mn_cyrl_role: "日本国立国会图书馆数字馆藏 · 出版者与刊年不详",
                mn_mong_role: "日本国立国会图书馆数字馆藏 · 出版者与刊年不详",
                credit_zh: "《蒙古喀喇沁部农业调查报告》",
                credit_ja: "『蒙古喀喇沁部農業調査報告』",
                credit_en: "Kharachin Banner Agricultural Survey Report",
                credit_mn_cyrl: "《蒙古喀喇沁部农业调查报告》",
                credit_mn_mong: "《蒙古喀喇沁部农业调查报告》",
            },
            CreditsEntry {
                zh_role: "满洲国民政部总务司调查科 编 · 大同印书馆 · 1935年",
                ja_role: "満洲国民政部総務司調査科 編・大同印書館・1935年",
                en_role: "Dept. of Civil Affairs Research Section · Daido Inshokan, 1935",
                ru_role: "Отдел исслед. Мин-ва гражданских дел · Дайдо Инсёкан, 1935",
                mn_cyrl_role: "满洲国民政部总务司调查科 编 · 大同印书馆 · 1935年",
                mn_mong_role: "满洲国民政部总务司调查科 编 · 大同印书馆 · 1935年",
                credit_zh: "《热河省县旗事情概观》",
                credit_ja: "『熱河省県旗事情概観』",
                credit_en: "Survey of Counties & Banners in Jehol Province (1935)",
                credit_mn_cyrl: "《热河省县旗事情概观》",
                credit_mn_mong: "《热河省县旗事情概观》",
            },
            CreditsEntry {
                zh_role: "满蒙资料协会 编印 · 1943年",
                ja_role: "満蒙資料協会・1943年",
                en_role: "Manmo Shiryo Kyokai, 1943",
                ru_role: "Общество материалов Маньчжурии и Монголии, 1943",
                mn_cyrl_role: "满蒙资料协会 编印 · 1943年",
                mn_mong_role: "满蒙资料协会 编印 · 1943年",
                credit_zh: "《满洲绅士录》（第4版）",
                credit_ja: "『満洲紳士録 4版』",
                credit_en: "Manshu Shinshiroku (4th Edition, 1943)",
                credit_mn_cyrl: "《满洲绅士录》（第4版）",
                credit_mn_mong: "《满洲绅士录》（第4版）",
            },
            CreditsEntry {
                zh_role: "驻日满洲国大使馆 编印 · 东京 · 1936-1944年（东洋文库藏）",
                ja_role: "駐日満洲国大使館・東京・1936-44年（東洋文庫所蔵）",
                en_role: "Embassy of Manchukuo in Japan · Tokyo, 1936-44 (Toyo Bunko)",
                ru_role: "Посольство Маньчжоу-го в Японии · Токио, 1936-44 (Тоё Бунко)",
                mn_cyrl_role: "驻日满洲国大使馆 编印 · 东京 · 1936-1944年（东洋文库藏）",
                mn_mong_role: "驻日满洲国大使馆 编印 · 东京 · 1936-1944年（东洋文库藏）",
                credit_zh: "《满洲国留日学生录（康德3年5月现在）》",
                credit_ja: "『満洲国留日学生録［康徳3年5月現在］』",
                credit_en: "Directory of Students from Manchukuo in Japan (May 1936)",
                credit_mn_cyrl: "《满洲国留日学生录（康德3年5月现在）》",
                credit_mn_mong: "《满洲国留日学生录（康德3年5月现在）》",
            },
            CreditsEntry {
                zh_role: "札奇斯钦 著 · 赤峰市文史资料第八辑 · 内蒙古人民出版社 · 2012年",
                ja_role: "札奇斯欽 著・赤峰市文史資料第8輯・内蒙古人民出版社・2012年",
                en_role: "Sechin Jagchid · Inner Mongolia People's Publishing House, 2012",
                ru_role: "Сэчин Джагчид · Изд-во Внутренней Монголии, 2012",
                mn_cyrl_role: "札奇斯钦 著 · 赤峰市文史资料第八辑 · 内蒙古人民出版社 · 2012年",
                mn_mong_role: "札奇斯钦 著 · 赤峰市文史资料第八辑 · 内蒙古人民出版社 · 2012年",
                credit_zh: "《罗布桑车珠尔传略》",
                credit_ja: "『羅布桑車珠爾伝略』",
                credit_en: "Biography of Lobsangchoijur",
                credit_mn_cyrl: "《罗布桑车珠尔传略》",
                credit_mn_mong: "《罗布桑车珠尔传略》",
            },
            CreditsEntry {
                zh_role: "札奇斯钦 著 · 内蒙古大学出版社 · 2015年",
                ja_role: "札奇斯欽 著・内蒙古大学出版社・2015年",
                en_role: "Sechin Jagchid · Inner Mongolia University Press, 2015",
                ru_role: "Сэчин Джагчид · Изд-во Ун-та Внутренней Монголии, 2015",
                mn_cyrl_role: "札奇斯钦 著 · 内蒙古大学出版社 · 2015年",
                mn_mong_role: "札奇斯钦 著 · 内蒙古大学出版社 · 2015年",
                credit_zh: "《一个蒙古老人的回忆：札奇斯钦口述历史》",
                credit_ja: "『一個蒙古老人的回憶：札奇斯欽口述歴史』",
                credit_en: "Memoirs of an Old Mongol (Oral History)",
                credit_mn_cyrl: "《一个蒙古老人的回忆：札奇斯钦口述历史》",
                credit_mn_mong: "《一个蒙古老人的回忆：札奇斯钦口述历史》",
            },
            CreditsEntry {
                zh_role: "政协赤峰市委员会文史资料研究委员会 编印 · 1986年",
                ja_role: "政協赤峰市委員会文史資料研究委員会 編印・1986年",
                en_role: "CPPCC Chifeng Historical Materials Committee, 1986",
                ru_role: "Исторический комитет Чифэна, 1986",
                mn_cyrl_role: "政协赤峰市委员会文史资料研究委员会 编印 · 1986年",
                mn_mong_role: "政协赤峰市委员会文史资料研究委员会 编印 · 1986年",
                credit_zh: "《赤峰市文史资料选辑 第四辑（喀喇沁专辑）》",
                credit_ja: "『赤峰市文史資料選輯 第四輯（喀喇沁専輯）』",
                credit_en: "Chifeng Historical Materials Vol. 4 (Kharachin)",
                credit_mn_cyrl: "《赤峰市文史资料选辑 第四辑（喀喇沁专辑）》",
                credit_mn_mong: "《赤峰市文史资料选辑 第四辑（喀喇沁专辑）》",
            },
            CreditsEntry {
                zh_role: "政协喀喇沁旗委员会文史资料委员会 编",
                ja_role: "政協喀喇沁旗委員会文史資料委員会 編",
                en_role: "CPPCC Kharachin Banner Historical Materials Committee",
                ru_role: "Исторический комитет хошуна Харачин",
                mn_cyrl_role: "政协喀喇沁旗委员会文史资料委员会 编",
                mn_mong_role: "政协喀喇沁旗委员会文史资料委员会 编",
                credit_zh: "《喀喇沁旗文史资料 第一辑》",
                credit_ja: "『喀喇沁旗文史資料 第一輯』",
                credit_en: "Kharachin Banner Historical Materials Vol. 1",
                credit_mn_cyrl: "《喀喇沁旗文史资料 第一辑》",
                credit_mn_mong: "《喀喇沁旗文史资料 第一辑》",
            },
            CreditsEntry {
                zh_role: "邢复昌 著 · 喀喇沁历史文化研究苑资料室",
                ja_role: "邢復昌 著・喀喇沁歴史文化研究苑資料室",
                en_role: "Xing Fuchang · Kharachin Historical & Cultural Research Archive",
                ru_role: "Син Фучан · Архив истории и культуры Харачина",
                mn_cyrl_role: "邢复昌 著 · 喀喇沁历史文化研究苑资料室",
                mn_mong_role: "邢复昌 著 · 喀喇沁历史文化研究苑资料室",
                credit_zh: "《喀喇沁古今辑要》第10辑〈希中和〉",
                credit_ja: "『喀喇沁古今輯要』第10輯「希中和」",
                credit_en: "Kharachin Past & Present Vol. 10: Xi Zhonghe",
                credit_mn_cyrl: "《喀喇沁古今辑要》第10辑〈希中和〉",
                credit_mn_mong: "《喀喇沁古今辑要》第10辑〈希中和〉",
            },
            CreditsEntry {
                zh_role: "乐观人 搜集整理",
                ja_role: "楽観人 収集整理",
                en_role: "Compiled by Leguanren",
                ru_role: "Сост. Лэгуаньжэнь",
                mn_cyrl_role: "乐观人 搜集整理",
                mn_mong_role: "乐观人 搜集整理",
                credit_zh: "《喀喇沁民间故事 第四集》\n〈二大爷陪客的招数 · 我也来个双合的〉",
                credit_ja: "『喀喇沁民間故事 第四集』\n「二大爺陪客的招数・我也来個双合的」",
                credit_en: "Kharachin Folk Tales Vol. 4\n(Uncle Er Hosts Guests: I'll Take a Double Too)",
                credit_mn_cyrl: "《喀喇沁民间故事 第四集》\n〈二大爷陪客的招数 · 我也来个双合的〉",
                credit_mn_mong: "《喀喇沁民间故事 第四集》\n〈二大爷陪客的招数 · 我也来个双合的〉",
            },
            CreditsEntry {
                zh_role: "乌力吉 搜集整理",
                ja_role: "ウリジ 収集整理",
                en_role: "Compiled by Ulzii (Wuliji)",
                ru_role: "Сост. Ульзий (Улицзи)",
                mn_cyrl_role: "乌力吉 搜集整理",
                mn_mong_role: "乌力吉 搜集整理",
                credit_zh: "《喀喇沁民间故事 第十集》〈杨家大院兴衰记〉",
                credit_ja: "『喀喇沁民間故事 第十集』「楊家大院興衰記」",
                credit_en: "Kharachin Folk Tales Vol. 10: Rise and Fall of the Yang Courtyard",
                credit_mn_cyrl: "《喀喇沁民间故事 第十集》〈杨家大院兴衰记〉",
                credit_mn_mong: "《喀喇沁民间故事 第十集》〈杨家大院兴衰记〉",
            },
            CreditsEntry {
                zh_role: "杜家骥 著",
                ja_role: "杜家驥 著",
                en_role: "Du Jiaji",
                ru_role: "Ду Цзяцзи",
                mn_cyrl_role: "杜家骥 著",
                mn_mong_role: "杜家骥 著",
                credit_zh: "《清朝满蒙联姻研究》",
                credit_ja: "『清朝満蒙聯姻研究』",
                credit_en: "Study on Qing Manchu-Mongol Marriage Alliances",
                credit_mn_cyrl: "《清朝满蒙联姻研究》",
                credit_mn_mong: "《清朝满蒙联姻研究》",
            },
            CreditsEntry {
                zh_role: "内蒙古文史与人物研究资料",
                ja_role: "内蒙古文史・人物研究資料",
                en_role: "Inner Mongolia Historical & Biographical Studies",
                ru_role: "Историко-биографические сборники Внутренней Монголии",
                mn_cyrl_role: "内蒙古文史与人物研究资料",
                mn_mong_role: "内蒙古文史与人物研究资料",
                credit_zh: "《内蒙古文史资料 第四十四辑：王公补遗·蒙俗风情拾粹》\n《蒙古族历史人物论集》",
                credit_ja: "『内蒙古文史資料 第四十四輯：王公補遺・蒙俗風情拾粋』\n『蒙古族歴史人物論集』",
                credit_en: "Inner Mongolia Historical Materials Vol. 44\nEssays on Mongolian Historical Figures",
                credit_mn_cyrl: "《内蒙古文史资料 第四十四辑：王公补遗·蒙俗风情拾粹》\n《蒙古族历史人物论集》",
                credit_mn_mong: "《内蒙古文史资料 第四十四辑：王公补遗·蒙俗风情拾粹》\n《蒙古族历史人物论集》",
            },
            CreditsEntry {
                zh_role: "剧中引用文学与机构史料",
                ja_role: "作中引用文献・機関史料",
                en_role: "In-Story Literature & Institutional Archives",
                ru_role: "Литература в сюжете и музейные архивы",
                mn_cyrl_role: "剧中引用文学与机构史料",
                mn_mong_role: "剧中引用文学与机构史料",
                credit_zh: "夏目漱石《我是猫》（1905年）\n九州共立大学纪要 · 德岛县立鸟居龙藏纪念博物馆",
                credit_ja: "夏目漱石『吾輩は猫である』（1905年）\n九州共立大学紀要・徳島県立鳥居龍蔵記念博物館",
                credit_en: "Natsume Soseki, I Am a Cat (1905)\nKyushu Kyoritsu Univ. / Torii Ryuzo Memorial Museum",
                credit_mn_cyrl: "夏目漱石《我是猫》（1905年）\n九州共立大学纪要 · 德岛县立鸟居龙藏纪念博物馆",
                credit_mn_mong: "夏目漱石《我是猫》（1905年）\n九州共立大学纪要 · 德岛县立鸟居龙藏纪念博物馆",
            },
        ],
    },
    CreditsSection {
        title_zh: "技术与第三方开源致谢",
        title_ja: "技術・オープンソース謝辞",
        title_en: "OPEN-SOURCE ACKNOWLEDGEMENTS",
        title_ru: "ТЕХНОЛОГИИ И ОТКРЫТЫЕ ЛИЦЕНЗИИ",
        title_mn_cyrl: "НЭЭЛТТЭЙ ЭХИЙН ТАЛАРХАЛ",
        title_mn_mong: "ᠨᠡᠭᠡᠭᠡᠯᠲᠡᠲᠡᠢ ᠲᠧᠭᠨᠣᠯᠣᠭᠢ ᠪᠠ ᠲᠠᠯᠠᠷᠬᠠᠯ",
        bibliography: false,
        entries: &[
            CreditsEntry {
                zh_role: "游戏引擎",
                ja_role: "ゲームエンジン",
                en_role: "Game Engine",
                ru_role: "Игровой движок",
                mn_cyrl_role: "Тоглоомын хөдөлгүүр",
                mn_mong_role: "ᠲᠣᠭᠯᠠᠭᠠᠮ ᠤᠨ ᠬᠥᠳᠡᠯᠭᠡᠭᠦᠷ",
                credit_zh: "Bevy Engine (MIT / Apache-2.0)",
                credit_ja: "Bevy Engine (MIT / Apache-2.0)",
                credit_en: "Bevy Engine (MIT / Apache-2.0)",
                credit_mn_cyrl: "Bevy Engine (MIT / Apache-2.0)",
                credit_mn_mong: "Bevy Engine (MIT / Apache-2.0)",
            },
            CreditsEntry {
                zh_role: "文字塑形与光栅化",
                ja_role: "テキスト整形・ラスタライズ",
                en_role: "Text Shaping & Rasterization",
                ru_role: "Формирование глифов и рендеринг",
                mn_cyrl_role: "Үсэг хэлбэржүүлэлт",
                mn_mong_role: "ᠦᠰᠦᠭ ᠬᠡᠯᠪᠡᠷᠢᠵᠢᠭᠦᠯᠦᠯᠲᠡ ᠪᠠ ᠵᠢᠷᠤᠭᠯᠠᠯ",
                credit_zh: "harfrust, ttf-parser, tiny-skia",
                credit_ja: "harfrust, ttf-parser, tiny-skia",
                credit_en: "harfrust, ttf-parser, tiny-skia",
                credit_mn_cyrl: "harfrust, ttf-parser, tiny-skia",
                credit_mn_mong: "harfrust, ttf-parser, tiny-skia",
            },
            CreditsEntry {
                zh_role: "蒙文编码映射",
                ja_role: "モンゴル文字コード変換",
                en_role: "Mongolian Code Mapping",
                ru_role: "Кодировка монгольского письма",
                mn_cyrl_role: "Монгол бичгийн кодчилол",
                mn_mong_role: "ᠮᠣᠩᠭᠣᠯ ᠪᠢᠴᠢᠭ ᠦᠨ ᠺᠣᠳ᠋",
                credit_zh: "suragch/mongol_code",
                credit_ja: "suragch/mongol_code",
                credit_en: "suragch/mongol_code",
                credit_mn_cyrl: "suragch/mongol_code",
                credit_mn_mong: "suragch/mongol_code",
            },
            CreditsEntry {
                zh_role: "字体授权",
                ja_role: "使用フォント",
                en_role: "Fonts",
                ru_role: "Шрифты",
                mn_cyrl_role: "Үсгийн фонтууд",
                mn_mong_role: "ᠦᠰᠦᠭ  ᠦᠨ ᠲᠢᠭ ᠦᠨ ᠡᠷᠬᠡ ᠣᠯᠭᠣᠯᠲᠠ",
                credit_zh: "Mongolian White, Noto Sans Mongolian,\nLiberation Sans, Roboto (OFL / Apache-2.0)",
                credit_ja: "Mongolian White, Noto Sans Mongolian,\nLiberation Sans, Roboto (OFL / Apache-2.0)",
                credit_en: "Mongolian White, Noto Sans Mongolian,\nLiberation Sans, Roboto (OFL / Apache-2.0)",
                credit_mn_cyrl: "Mongolian White, Noto Sans Mongolian,\nLiberation Sans, Roboto (OFL / Apache-2.0)",
                credit_mn_mong: "Mongolian White, Noto Sans Mongolian,\nLiberation Sans, Roboto (OFL / Apache-2.0)",
            },
        ],
    },
];

fn smoothstep(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    v * v * (3.0 - 2.0 * v)
}

/// Linearly interpolated musical RMS energy (`0.0..=1.0`) at `t` seconds.
pub(super) fn music_energy(t: f32) -> f32 {
    let clamped = t.clamp(0.0, (CREDITS_MUSIC_ENERGY.len() - 1) as f32);
    let i0 = clamped.floor() as usize;
    let i1 = (i0 + 1).min(CREDITS_MUSIC_ENERGY.len() - 1);
    let frac = clamped - i0 as f32;
    CREDITS_MUSIC_ENERGY[i0] * (1.0 - frac) + CREDITS_MUSIC_ENERGY[i1] * frac
}

pub(super) fn ink_side_shift(t: f32) -> f32 {
    smoothstep((t - 3.8) / 1.3) * (1.0 - smoothstep((t - INK_RETURN_TIME) / 1.7))
}

pub(super) fn intro_card_alpha(t: f32) -> f32 {
    if t >= 5.0 {
        return 0.0;
    }
    smoothstep((t - 0.25) / 1.55) * (1.0 - smoothstep((t - 3.6) / 1.2))
}

pub(super) fn outro_card_alpha(t: f32) -> f32 {
    if t <= 96.4 {
        return 0.0;
    }
    smoothstep((t - 96.4) / 2.2) * (1.0 - smoothstep((t - 102.6) / 2.2))
}

/// Returns `(current_slide, previous_slide, crossfade_mix, global_gallery_alpha)`.
pub(super) fn slide_blend(t: f32) -> (Option<usize>, Option<usize>, f32, f32) {
    if t <= GALLERY_START_TIME || t >= INK_RETURN_TIME {
        return (None, None, 0.0, 0.0);
    }
    let fade_in = smoothstep((t - GALLERY_START_TIME) / 1.6);
    let fade_out = 1.0 - smoothstep((t - 93.6) / 1.6);
    let global = fade_in * fade_out;

    for (idx, slide) in CREDITS_SLIDES.iter().enumerate() {
        if t < slide.end || idx + 1 == CREDITS_SLIDES.len() {
            let local_elapsed = (t - slide.start).max(0.0);
            if idx > 0 && local_elapsed < SLIDE_CROSSFADE_SECS {
                return (
                    Some(idx),
                    Some(idx - 1),
                    smoothstep(local_elapsed / SLIDE_CROSSFADE_SECS),
                    global,
                );
            }
            return (Some(idx), None, 1.0, global);
        }
    }
    (None, None, 0.0, 0.0)
}

/// Gentle alternating Ken Burns motion inside the clipped memory frame (`scale`, `pan_x`, `pan_y`).
pub(super) fn ken_burns(slide_idx: usize, local_u: f32) -> (f32, f32, f32) {
    let u = smoothstep(local_u);
    // Keep all seven students in frame as the final photograph settles.
    if slide_idx == CREDITS_SLIDES.len() - 1 {
        return (1.02 - 0.02 * u, 0.0, 0.0);
    }
    let zoom_in = slide_idx % 2 == 0;
    let scale = if zoom_in { 1.0 + 0.065 * u } else { 1.065 - 0.055 * u };
    let dir_x = if slide_idx % 3 == 0 { 1.0 } else { -1.0 };
    let pan_x = dir_x * (u - 0.5) * 14.0;
    let pan_y = if slide_idx % 2 == 0 { -1.0 } else { 1.0 } * (u - 0.5) * 6.0;
    (scale, pan_x, pan_y)
}

pub(super) fn scroll_progress(t: f32) -> f32 {
    ((t - SCROLL_START_TIME) / (SCROLL_END_TIME - SCROLL_START_TIME)).clamp(0.0, 1.0)
}

pub(super) fn section_title(sec: &CreditsSection, locale: Locale) -> &'static str {
    match locale {
        Locale::Chinese | Locale::TraditionalChinese => sec.title_zh,
        Locale::Japanese => sec.title_ja,
        Locale::English => sec.title_en,
        Locale::Russian => sec.title_ru,
        Locale::MongolianCyrillic => sec.title_mn_cyrl,
        Locale::Mongolian => sec.title_mn_mong,
    }
}

pub(super) fn entry_role(entry: &CreditsEntry, locale: Locale) -> &'static str {
    match locale {
        Locale::Chinese | Locale::TraditionalChinese => entry.zh_role,
        Locale::Japanese => entry.ja_role,
        Locale::English => entry.en_role,
        Locale::Russian => entry.ru_role,
        Locale::MongolianCyrillic => entry.mn_cyrl_role,
        Locale::Mongolian => entry.mn_mong_role,
    }
}

pub(super) fn entry_credit(entry: &CreditsEntry, locale: Locale) -> &'static str {
    match locale {
        Locale::Chinese | Locale::TraditionalChinese => entry.credit_zh,
        Locale::Japanese => entry.credit_ja,
        Locale::MongolianCyrillic => entry.credit_mn_cyrl,
        Locale::Mongolian => entry.credit_mn_mong,
        _ => entry.credit_en,
    }
}

fn convert_text(locale: Locale, raw: &str) -> String {
    if locale == Locale::TraditionalChinese {
        crate::traditional::convert(raw)
    } else {
        raw.to_string()
    }
}

fn credits_title_text(locale: Locale) -> String {
    match locale {
        Locale::Chinese => "蒙古之风　崇正学堂篇".into(),
        Locale::TraditionalChinese => "蒙古之風　崇正學堂篇".into(),
        Locale::Japanese => "モンゴルの風 ― 崇正学堂編 ―".into(),
        Locale::English => "Mongolian Wind · Chongzheng Academy".into(),
        Locale::Russian => "Монгольский ветер · Училище Чунчжэн".into(),
        Locale::MongolianCyrillic => "Монголын салхи · Чунжэн танхим".into(),
        Locale::Mongolian => "ᠮᠣᠩᠭᠣᠯ\u{202F}ᠤᠨ ᠰᠠᠯᠬᠢ · ᠴᠦᠩᠵᠧᠩ ᠲᠠᠩᠬᠢᠮ\u{202F}ᠤᠨ ᠪᠦᠯᠦᠭ".into(),
    }
}

fn credits_theme_text(locale: Locale) -> String {
    match locale {
        Locale::Chinese => "片尾曲：崇正学堂校歌".into(),
        Locale::TraditionalChinese => "片尾曲：崇正學堂校歌".into(),
        Locale::Japanese => "エンディング曲：崇正学堂校歌".into(),
        Locale::English => "Ending Theme: Chongzheng Academy Anthem".into(),
        Locale::Russian => "Финальная тема: Гимн училища Чунчжэн".into(),
        Locale::MongolianCyrillic => "Төгсгөлийн аяз: Чунжэн танхимын сүлд дуу".into(),
        Locale::Mongolian => "ᠲᠡᠭᠦᠰᠬᠡᠯ\u{202F}ᠦᠨ ᠠᠶᠠᠯᠭᠤ᠄ ᠴᠦᠩᠵᠧᠩ ᠲᠠᠩᠬᠢᠮ\u{202F}ᠤᠨ ᠰᠦᠯᠳᠡ ᠳᠠᠭᠤ".into(),
    }
}

fn credits_closing_title(locale: Locale) -> String {
    match locale {
        Locale::Chinese => "蒙古之风　崇正学堂篇 —— 完".into(),
        Locale::TraditionalChinese => "蒙古之風　崇正學堂篇 —— 完".into(),
        Locale::Japanese => "モンゴルの風 ― 崇正学堂編 ― 完".into(),
        Locale::English => "Mongolian Wind · Chongzheng Academy — Fin".into(),
        Locale::Russian => "Монгольский ветер · Училище Чунчжэн — Конец".into(),
        Locale::MongolianCyrillic => "Монголын салхи · Чунжэн танхим — Төгсөв".into(),
        Locale::Mongolian => "ᠮᠣᠩᠭᠣᠯ\u{202F}ᠤᠨ ᠰᠠᠯᠬᠢ · ᠴᠦᠩᠵᠧᠩ ᠲᠠᠩᠬᠢᠮ\u{202F}ᠤᠨ ᠪᠦᠯᠦᠭ — ᠲᠡᠭᠦᠰᠪᠡ".into(),
    }
}

fn credits_thanks_text(locale: Locale) -> String {
    match locale {
        Locale::Chinese => "感谢游玩".into(),
        Locale::TraditionalChinese => crate::traditional::convert("感谢游玩"),
        Locale::Japanese => "プレイありがとうございました".into(),
        Locale::English => "Thank You for Playing".into(),
        Locale::Russian => "Спасибо за игру".into(),
        Locale::MongolianCyrillic => "Тоглосонд баярлалаа".into(),
        Locale::Mongolian => "ᠲᠣᠭᠯᠠᠭᠰᠠᠨ ᠳᠤ ᠪᠠᠶᠠᠷᠯᠠᠯ᠎ᠠ".into(),
    }
}

fn credits_skip_text(locale: Locale) -> &'static str {
    match locale {
        Locale::Chinese => "跳过",
        Locale::TraditionalChinese => "跳過",
        Locale::Japanese => "スキップ",
        Locale::Russian => "Пропустить",
        Locale::MongolianCyrillic => "Алгасах",
        Locale::Mongolian => "ᠠᠯᠭᠠᠰᠠᠬᠤ",
        Locale::English => "Skip",
    }
}

const MONGOLIAN_CREDITS_STRIP_HEIGHT: u32 = 428;
const MONGOLIAN_CREDITS_TOP_PAD: u32 = 20;
const MONGOLIAN_CREDITS_MAX_COL_H: f32 = 384.0;
const MONGOLIAN_INK_CINNABAR: [u8; 4] = [155, 59, 46, 230];
const MONGOLIAN_INK_HAIRLINE: [u8; 4] = [198, 196, 190, 220];

fn wrap_mongolian_columns(text: &str, font_size: f32, max_height: f32) -> Vec<String> {
    let mut columns = Vec::new();
    for para in text.split('\n') {
        let mut current = String::new();
        for token in para.split(' ') {
            if token.is_empty() {
                continue;
            }
            let cand = if current.is_empty() {
                token.to_string()
            } else {
                format!("{current} {token}")
            };
            let len_px = mongolian_text_ink_metrics(&cand, font_size, MONGOLIAN_UI_FONT_BYTES())
                .map_or(0.0, |m| m.ink_length_px + 4.0);
            if len_px <= max_height || current.is_empty() {
                current = cand;
            } else {
                columns.push(current);
                current = token.to_string();
            }
        }
        if !current.is_empty() {
            columns.push(current);
        }
    }
    columns
}

fn blit_tinted_column(
    dst: &mut [u8],
    dst_w: u32,
    dst_h: u32,
    src: &Image,
    x0: u32,
    y0: u32,
    rgb: [u8; 3],
) {
    let Some(src_data) = src.data.as_ref() else {
        return;
    };
    let sw = src.texture_descriptor.size.width;
    let sh = src.texture_descriptor.size.height;
    for sy in 0..sh {
        let dy = y0 + sy;
        if dy >= dst_h {
            break;
        }
        for sx in 0..sw {
            let dx = x0 + sx;
            if dx >= dst_w {
                break;
            }
            let sa = src_data[((sy * sw + sx) * 4 + 3) as usize];
            if sa == 0 {
                continue;
            }
            let idx = ((dy * dst_w + dx) * 4) as usize;
            let da = dst[idx + 3];
            if da == 0 {
                dst[idx] = rgb[0];
                dst[idx + 1] = rgb[1];
                dst[idx + 2] = rgb[2];
                dst[idx + 3] = sa;
            } else {
                let sa_f = f32::from(sa) / 255.0;
                let da_f = f32::from(da) / 255.0;
                let out_a = sa_f + da_f * (1.0 - sa_f);
                if out_a > 0.0 {
                    for c in 0..3 {
                        let out_c = (f32::from(rgb[c]) * sa_f
                            + f32::from(dst[idx + c]) * da_f * (1.0 - sa_f))
                            / out_a;
                        dst[idx + c] = out_c.round().clamp(0.0, 255.0) as u8;
                    }
                    dst[idx + 3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
                }
            }
        }
    }
}

fn draw_cinnabar_divider(rgba: &mut [u8], width: u32, height: u32, x: u32, y_top: u32, y_bot: u32) {
    let red_end = (y_top + 30).min(y_bot).min(height);
    for ry in y_top..red_end {
        for dx in x..(x + 2).min(width) {
            let idx = ((ry * width + dx) * 4) as usize;
            rgba[idx..idx + 4].copy_from_slice(&MONGOLIAN_INK_CINNABAR);
        }
    }
    let line_start = (red_end + 6).min(y_bot);
    for ry in line_start..y_bot.min(height) {
        if x < width {
            let idx = ((ry * width + x) * 4) as usize;
            rgba[idx..idx + 4].copy_from_slice(&MONGOLIAN_INK_HAIRLINE);
        }
    }
}

fn build_mongolian_lockup_rgba(
    seal_text: &str,
    title_text: &str,
    sub_text: &str,
    title_size: f32,
    sub_size: f32,
    sub_rgb: [u8; 3],
) -> (Vec<u8>, u32, u32) {
    let seal = rasterize_chapter_title_mongolian(seal_text, 72.0, 36.0, 310.0)
        .map(|(im, _)| im);
    let title = rasterize_chapter_title_mongolian(title_text, title_size, 18.0, 320.0)
        .map(|(im, _)| im);
    let sub = rasterize_chapter_title_mongolian(sub_text, sub_size, 14.0, 340.0)
        .map(|(im, _)| im);

    let gap_after_seal = 20_u32;
    let divider_w = 2_u32;
    let gap_after_div = 20_u32;
    let gap_after_title = 18_u32;

    let mut x = 0_u32;
    let mut parts: Vec<(u32, u32, Image, [u8; 3])> = Vec::new();
    let mut div_x = None;

    if let Some(im) = seal {
        let w = im.texture_descriptor.size.width;
        parts.push((x, 0, im, [20, 20, 26]));
        x += w + gap_after_seal;
        div_x = Some(x);
        x += divider_w + gap_after_div;
    }
    if let Some(im) = title {
        let w = im.texture_descriptor.size.width;
        parts.push((x, 10, im, [20, 20, 26]));
        x += w + gap_after_title;
    }
    if let Some(im) = sub {
        let w = im.texture_descriptor.size.width;
        parts.push((x, 12, im, sub_rgb));
        x += w;
    }

    let width = x.max(1);
    let height = parts
        .iter()
        .map(|(_, y0, im, _)| y0 + im.texture_descriptor.size.height)
        .max()
        .unwrap_or(1)
        .max(1);
    let mut rgba = vec![0_u8; (width * height * 4) as usize];
    if let Some(dx) = div_x {
        draw_cinnabar_divider(&mut rgba, width, height, dx, 12, height.saturating_sub(14));
    }
    for (cx, cy, im, rgb) in parts {
        blit_tinted_column(&mut rgba, width, height, &im, cx, cy, rgb);
    }
    (rgba, width, height)
}

// The bibliography keeps its original CJK spelling in both Mongolian locales.
// Draw upright glyphs in the horizontal credits track, one cell per character.
fn reference_column(text: &str, size: f32) -> Option<(Image, Vec2)> {
    let bytes = game_asset_bytes!("assets/fonts/NotoSansSC-Regular.otf", "../../../../examples/mongolian-wind-demo/assets/fonts/NotoSansSC-Regular.otf");
    let face = ttf_parser::Face::parse(bytes, 0).ok()?;
    let step = size + 2.0;
    let width = step as u32;
    let height = width * text.chars().count() as u32;
    let mut pixels = Pixmap::new(width, height)?;
    let mut paint = Paint::default();
    paint.set_color_rgba8(255, 255, 255, 255);
    let scale = size / f32::from(face.units_per_em());
    for (i, ch) in text.chars().enumerate() {
        if ch.is_whitespace() {
            continue;
        }
        // This column bypasses OpenType vertical substitution. Select the
        // vertical punctuation here, keeping the source citations intact.
        let glyph = match ch {
            '《' => '︽',
            '》' => '︾',
            '〈' => '︿',
            '〉' => '﹀',
            '（' | '(' => '︵',
            '）' | ')' => '︶',
            _ => ch,
        };
        let id = face.glyph_index(glyph)?;
        let bounds = face.glyph_bounding_box(id)?;
        let mut path = PathBuilder::new();
        let mut outline = VerticalGlyphPath {
            path: &mut path,
            glyph_x: 0.0,
            glyph_y: 0.0,
            ink_x_min: (f32::from(bounds.x_min) + f32::from(bounds.x_max)) / 2.0,
            ink_y_min: (f32::from(bounds.y_min) + f32::from(bounds.y_max)) / 2.0,
            scale,
            padding: 0.0,
        };
        face.outline_glyph(id, &mut outline)?;
        // Undo the Mongolian outline's clockwise rotation about the cell center.
        let transform = Transform::from_row(0.0, -1.0, 1.0, 0.0, step / 2.0, (i as f32 + 0.5) * step);
        pixels.fill_path(&path.finish()?, &paint, FillRule::Winding, transform, None);
    }
    let image = rgba_to_bevy_image(pixels.take(), width, height);
    Some((image, Vec2::new(width as f32, height as f32)))
}

fn build_mongolian_section_rgba(sec: &CreditsSection) -> (Vec<u8>, u32, u32) {
    let mut columns: Vec<(u32, Image, [u8; 3])> = Vec::new();
    let mut rule_x_offsets: Vec<u32> = Vec::new();
    let mut x: u32 = 0;

    let wrap = |text: &str, size: f32, max_height: f32| {
        if !sec.bibliography {
            return wrap_mongolian_columns(text, size, max_height);
        }
        let mut columns = Vec::new();
        for line in text.lines() {
            let chars: Vec<_> = line.chars().collect();
            for chunk in chars.chunks((max_height / (size + 2.0)) as usize) {
                columns.push(chunk.iter().collect());
            }
        }
        columns
    };
    let render = |text: &str, size, min_size, max_height| {
        if sec.bibliography {
            reference_column(text, size)
        } else {
            rasterize_chapter_title_mongolian(text, size, min_size, max_height)
        }
    };
    let title_cols = wrap_mongolian_columns(sec.title_mn_mong, 28.0, MONGOLIAN_CREDITS_MAX_COL_H);
    for (ci, col_text) in title_cols.iter().enumerate() {
        if let Some((img, _)) =
            rasterize_chapter_title_mongolian(col_text, 28.0, 16.0, MONGOLIAN_CREDITS_MAX_COL_H)
        {
            let w = img.texture_descriptor.size.width;
            columns.push((x, img, [46, 48, 58]));
            x += w + if ci + 1 < title_cols.len() { 8 } else { 0 };
        }
    }

    x += 12;
    rule_x_offsets.push(x);
    x += 2 + 18;

    for (ei, entry) in sec.entries.iter().enumerate() {
        let role_cols = wrap(entry.mn_mong_role, 18.0, MONGOLIAN_CREDITS_MAX_COL_H);
        for (ci, col_text) in role_cols.iter().enumerate() {
            if let Some((img, _)) = render(
                col_text,
                18.0,
                12.0,
                MONGOLIAN_CREDITS_MAX_COL_H,
            ) {
                let w = img.texture_descriptor.size.width;
                columns.push((x, img, [118, 120, 130]));
                x += w + if ci + 1 < role_cols.len() { 6 } else { 0 };
            }
        }
        x += 8;

        let cred_cols =
            wrap(entry.credit_mn_mong, 25.0, MONGOLIAN_CREDITS_MAX_COL_H);
        for (ci, col_text) in cred_cols.iter().enumerate() {
            if let Some((img, _)) = render(
                col_text,
                25.0,
                14.0,
                MONGOLIAN_CREDITS_MAX_COL_H,
            ) {
                let w = img.texture_descriptor.size.width;
                columns.push((x, img, [20, 20, 26]));
                x += w + if ci + 1 < cred_cols.len() { 7 } else { 0 };
            }
        }

        if ei + 1 < sec.entries.len() {
            x += 28;
        }
    }

    let width = x.max(1);
    let height = MONGOLIAN_CREDITS_STRIP_HEIGHT;
    let mut rgba = vec![0_u8; (width * height * 4) as usize];

    for rx in rule_x_offsets {
        draw_cinnabar_divider(&mut rgba, width, height, rx, MONGOLIAN_CREDITS_TOP_PAD, height - 24);
    }

    for (cx, img, rgb) in columns {
        blit_tinted_column(&mut rgba, width, height, &img, cx, MONGOLIAN_CREDITS_TOP_PAD, rgb);
    }

    (rgba, width, height)
}

fn rgba_to_bevy_image(rgba: Vec<u8>, width: u32, height: u32) -> Image {
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

// Achievements are shared between playthroughs. Only this run's script flag
// determines which film plays, including when loading an old save.
#[cfg(any(test, target_arch = "wasm32"))]
fn true_ending(session: &Session) -> bool {
    session.variables.get("Ep1_TrueEndingAchieved") == Some(&mn_adv_script::Value::Bool(true))
}

#[derive(Resource)]
struct CreditsClock {
    age: f32,
    scroll_distance: f32,
    active_slide: Option<usize>,
}

#[derive(Component)]
struct CreditsRoot;
#[derive(Component)]
pub(super) struct CreditsAudio;
#[derive(Component)]
struct CreditsStage;
#[derive(Component)]
struct CreditsInkBackdrop;
#[derive(Component)]
struct CreditsMote {
    index: usize,
    diameter: f32,
    opacity: f32,
}
#[derive(Component)]
struct CreditsIntroOverlay;
#[derive(Component)]
struct CreditsOutroOverlay;
#[derive(Component)]
struct CreditsScrollTrack {
    horizontal: bool,
    start_offset: f32,
    distance: f32,
}
#[derive(Component)]
struct CreditsMongolianScrollChrome(Color);
#[derive(Component)]
struct CreditsCgPrevious;
#[derive(Component)]
struct CreditsCgCurrent;
#[derive(Component)]
struct CreditsCgFrame;
#[derive(Component)]
struct CreditsProgressTrack;
#[derive(Component)]
struct CreditsProgressFill;

pub(super) fn install(app: &mut App) {
    app.add_systems(
        OnEnter(AppState::Credits),
        (stop_title_audio, stop_bgm_audio, spawn_credits).chain(),
    )
    .add_systems(
        Update,
        animate_credits
            .after(handle_actions)
            .run_if(in_state(AppState::Credits)),
    )
    .add_systems(OnExit(AppState::Credits), cleanup_credits);
}

fn spawn_credits(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    prefs: Res<Preferences>,
    #[cfg(target_arch = "wasm32")] session: Res<Session>,
) {
    let locale = prefs.locale;
    let body_font = assets.load(if locale == Locale::Mongolian {
        CYRILLIC_FONT
    } else {
        ui_font(locale)
    });
    let scroll_distance = 3400.0_f32;
    commands.insert_resource(CreditsClock {
        age: 0.0,
        scroll_distance,
        active_slide: None,
    });

    #[cfg(target_arch = "wasm32")]
    {
        play_web_bgm(CREDITS_BGM, prefs.master_volume * prefs.bgm_volume);
        if let Some(audio) = web_audio("game-bgm") {
            audio.set_loop(false);
            audio.set_current_time(0.0);
            let route = if true_ending(&session) { "true" } else { "normal" };
            let _ = audio.set_attribute("data-ending", &format!("{route}:{locale:?}"));
        }
        commands.spawn(CreditsAudio);
    }
    #[cfg(not(target_arch = "wasm32"))]
    commands.spawn((
        CreditsAudio,
        AudioPlayer::new(assets.load(CREDITS_BGM)),
        PlaybackSettings {
            volume: Volume::Linear(prefs.master_volume * prefs.bgm_volume),
            ..PlaybackSettings::ONCE
        },
    ));

    let xuan_paper = Color::srgb(0.992, 0.988, 0.976);
    let ink_dark = Color::srgb(0.08, 0.08, 0.10);
    let ink_mid = Color::srgb(0.28, 0.28, 0.32);
    let ink_soft = Color::srgb(0.48, 0.48, 0.52);
    let hair_border = Color::srgb(0.78, 0.77, 0.74);

    let seal_mong = rasterize_chapter_title_mongolian("ᠮᠣᠩᠭᠣᠯ ᠤᠨ ᠰᠠᠯᠬᠢ", 68.0, 34.0, 290.0)
        .map(|(img, sz)| (images.add(img), sz));
    let outro_mong = rasterize_chapter_title_mongolian("ᠮᠣᠩᠭᠣᠯ ᠤᠨ ᠰᠠᠯᠬᠢ", 68.0, 34.0, 290.0)
        .map(|(img, sz)| (images.add(img), sz));
    let ink_handle: Handle<Image> = assets.load(CHAPTER_TITLE_INK_ASSET);

    commands
        .spawn((
            CreditsRoot,
            Node {
                width: percent(100),
                height: percent(100),
                position_type: PositionType::Absolute,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(xuan_paper),
        ))
        .with_children(|root| {
            root.spawn((
                CreditsStage,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: px(GAME_REFERENCE_WIDTH),
                    height: px(GAME_REFERENCE_HEIGHT),
                    overflow: Overflow::clip(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|stage| {
                // 1. Music-reactive ambient watercolor splash softly anchoring left/center spine
                stage.spawn((
                    CreditsInkBackdrop,
                    ImageNode {
                        image: ink_handle.clone(),
                        color: Color::WHITE.with_alpha(0.26),
                        ..default()
                    },
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(290.0 - 180.0),
                        top: px(360.0 - 252.0),
                        width: px(360.0),
                        height: px(504.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                ));

                // 2. Ambient music-reactive ink dust motes
                for index in 0..CREDITS_MOTE_COUNT {
                    let size = 1.6 + (index % 4) as f32 * 0.55;
                    for (diameter, opacity) in [(size * 2.5, 0.25), (size, 1.0)] {
                        stage.spawn((
                            CreditsMote {
                                index,
                                diameter,
                                opacity,
                            },
                            BackgroundColor(Color::NONE),
                            Node {
                                position_type: PositionType::Absolute,
                                width: px(diameter),
                                height: px(diameter),
                                border_radius: BorderRadius::all(percent(50)),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ));
                    }
                }

                // 3. Left scrolling Staff window
                let (clip_top, clip_w, clip_h) = if locale == Locale::Mongolian {
                    (136.0, 460.0, 428.0)
                } else {
                    (52.0, 468.0, 616.0)
                };
                if locale == Locale::Mongolian {
                    for rule_y in [136.0_f32, 563.0_f32] {
                        stage.spawn((
                            CreditsMongolianScrollChrome(hair_border.with_alpha(0.72)),
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(56.0),
                                top: px(rule_y),
                                width: px(clip_w),
                                height: px(1.0),
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                            Pickable::IGNORE,
                        ));
                    }
                }
                stage
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(56.0),
                            top: px(clip_top),
                            width: px(clip_w),
                            height: px(clip_h),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|clip| {
                        if locale == Locale::Mongolian {
                            let sections_img: Vec<(Handle<Image>, f32, f32)> = CREDITS_SECTIONS
                                .iter()
                                .map(|sec| {
                                    let (rgba, w, h) = build_mongolian_section_rgba(sec);
                                    let handle = images.add(rgba_to_bevy_image(rgba, w, h));
                                    (handle, w as f32, h as f32)
                                })
                                .collect();
                            let total_w: f32 = sections_img.iter().map(|(_, w, _)| *w).sum::<f32>()
                                + 48.0 * sections_img.len().saturating_sub(1) as f32;
                            clip.spawn((
                                CreditsScrollTrack {
                                    horizontal: true,
                                    start_offset: clip_w,
                                    distance: total_w + clip_w,
                                },
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(clip_w),
                                    top: px(0.0),
                                    height: px(clip_h),
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::FlexStart,
                                    column_gap: px(48.0),
                                    ..default()
                                },
                                Pickable::IGNORE,
                            ))
                            .with_children(|track| {
                                for (handle, w, h) in sections_img {
                                    track.spawn((
                                        ImageNode {
                                            image: handle,
                                            color: Color::WHITE,
                                            ..default()
                                        },
                                        Node {
                                            width: px(w),
                                            height: px(h),
                                            flex_shrink: 0.0,
                                            ..default()
                                        },
                                        Pickable::IGNORE,
                                    ));
                                }
                            });

                            // Soft left & right xuan-paper fade strips inside horizontal scroll clip
                            for (left_val, alphas) in [
                                (Some(0.0_f32), [0.98, 0.72, 0.35]),
                                (None, [0.35, 0.72, 0.98]),
                            ] {
                                let mut strip = Node {
                                    position_type: PositionType::Absolute,
                                    top: px(0.0),
                                    width: px(48.0),
                                    height: px(clip_h),
                                    flex_direction: FlexDirection::Row,
                                    ..default()
                                };
                                if let Some(l) = left_val {
                                    strip.left = px(l);
                                } else {
                                    strip.right = px(0.0);
                                }
                                clip.spawn((strip, Pickable::IGNORE)).with_children(|bars| {
                                    for a in alphas {
                                        bars.spawn((
                                            Node {
                                                width: px(16.0),
                                                height: percent(100),
                                                ..default()
                                            },
                                            CreditsMongolianScrollChrome(xuan_paper.with_alpha(a)),
                                            BackgroundColor(Color::NONE),
                                            Pickable::IGNORE,
                                        ));
                                    }
                                });
                            }
                        } else {
                            clip.spawn((
                                CreditsScrollTrack {
                                    horizontal: false,
                                    start_offset: 590.0,
                                    distance: scroll_distance,
                                },
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(0.0),
                                    top: px(590.0),
                                    width: px(468.0),
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::FlexStart,
                                    row_gap: px(18.0),
                                    ..default()
                                },
                                Pickable::IGNORE,
                            ))
                            .with_children(|track| {
                                for sec in &CREDITS_SECTIONS {
                                    let section_font = if sec.bibliography && locale == Locale::MongolianCyrillic {
                                        assets.load(FONT)
                                    } else {
                                        body_font.clone()
                                    };
                                    track
                                        .spawn((
                                            Node {
                                                width: percent(100),
                                                flex_direction: FlexDirection::Column,
                                                row_gap: px(10.0),
                                                margin: UiRect::bottom(px(14.0)),
                                                ..default()
                                            },
                                            Pickable::IGNORE,
                                        ))
                                        .with_children(|block| {
                                            block.spawn((
                                                Text::new(convert_text(
                                                    locale,
                                                    section_title(sec, locale),
                                                )),
                                                TextFont {
                                                    font: body_font.clone(),
                                                    font_size: 16.0,
                                                    ..default()
                                                },
                                                TextColor(ink_soft),
                                                Pickable::IGNORE,
                                            ));
                                            block.spawn((
                                                Node {
                                                    width: px(42.0),
                                                    height: px(1.5),
                                                    margin: UiRect::bottom(px(4.0)),
                                                    ..default()
                                                },
                                                BackgroundColor(hair_border),
                                                Pickable::IGNORE,
                                            ));
                                            for entry in sec.entries {
                                                block
                                                    .spawn((
                                                        Node {
                                                            width: percent(100),
                                                            flex_direction: FlexDirection::Column,
                                                            row_gap: px(2.0),
                                                            ..default()
                                                        },
                                                        Pickable::IGNORE,
                                                    ))
                                                    .with_children(|row| {
                                                        row.spawn((
                                                            Text::new(convert_text(
                                                                locale,
                                                                entry_role(entry, locale),
                                                            )),
                                                            TextFont {
                                                                font: section_font.clone(),
                                                                font_size: 13.0,
                                                                ..default()
                                                            },
                                                            TextColor(ink_soft),
                                                            Pickable::IGNORE,
                                                        ));
                                                        let credit_text = if sec.bibliography
                                                            && locale == Locale::TraditionalChinese
                                                        {
                                                            convert_text(
                                                                locale,
                                                                entry_credit(entry, locale),
                                                            )
                                                        } else {
                                                            entry_credit(entry, locale).to_string()
                                                        };
                                                        row.spawn((
                                                            Text::new(credit_text),
                                                            TextFont {
                                                                font: section_font.clone(),
                                                                font_size: 19.0,
                                                                ..default()
                                                            },
                                                            TextColor(ink_dark),
                                                            Pickable::IGNORE,
                                                        ));
                                                    });
                                            }
                                        });
                                }
                            });

                            // Soft top & bottom xuan-paper fade strips inside scroll clip
                            for (top_val, alphas) in [
                                (Some(0.0_f32), [0.98, 0.72, 0.35]),
                                (None, [0.35, 0.72, 0.98]),
                            ] {
                                let mut strip = Node {
                                    position_type: PositionType::Absolute,
                                    left: px(0.0),
                                    width: px(468.0),
                                    height: px(42.0),
                                    flex_direction: FlexDirection::Column,
                                    ..default()
                                };
                                if let Some(t) = top_val {
                                    strip.top = px(t);
                                } else {
                                    strip.bottom = px(0.0);
                                }
                                clip.spawn((strip, Pickable::IGNORE)).with_children(|bars| {
                                    for a in alphas {
                                        bars.spawn((
                                            Node {
                                                width: percent(100),
                                                height: px(14.0),
                                                ..default()
                                            },
                                            BackgroundColor(xuan_paper.with_alpha(a)),
                                            Pickable::IGNORE,
                                        ));
                                    }
                                });
                            }
                        }
                    });

                // 4. Right framed 16:9 Ep1 Memory CG Gallery
                let (cg_left, cg_top, cg_w, cg_h, bar_top) = if locale == Locale::Mongolian {
                    (556.0_f32, 152.0_f32, 620.0_f32, 349.0_f32, 514.0_f32)
                } else {
                    (564.0_f32, 148.0_f32, 656.0_f32, 369.0_f32, 528.0_f32)
                };
                stage
                    .spawn((
                        CreditsCgFrame,
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(cg_left),
                            top: px(cg_top),
                            width: px(cg_w),
                            height: px(cg_h),
                            border: UiRect::all(px(1.0)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BorderColor::all(Color::NONE),
                        BackgroundColor(Color::NONE),
                        Pickable::IGNORE,
                    ))
                    .with_children(|frame| {
                        frame.spawn((
                            CreditsCgPrevious,
                            ImageNode {
                                color: Color::WHITE.with_alpha(0.0),
                                ..default()
                            },
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(0.0),
                                top: px(0.0),
                                width: percent(100),
                                height: percent(100),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ));
                        frame.spawn((
                            CreditsCgCurrent,
                            ImageNode {
                                color: Color::WHITE.with_alpha(0.0),
                                ..default()
                            },
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(0.0),
                                top: px(0.0),
                                width: percent(100),
                                height: percent(100),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ));
                    });

                // Hairline progress rule under CG frame
                stage
                    .spawn((
                        CreditsProgressTrack,
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(cg_left),
                            top: px(bar_top),
                            width: px(cg_w),
                            height: px(2.0),
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                        Pickable::IGNORE,
                    ))
                    .with_children(|bar| {
                        bar.spawn((
                            CreditsProgressFill,
                            Node {
                                width: px(0.0),
                                height: px(2.0),
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                            Pickable::IGNORE,
                        ));
                    });

                // 5. Opening Title Overlay (0..5.5s)
                stage
                    .spawn((
                        CreditsIntroOverlay,
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(0.0),
                            top: px(0.0),
                            width: px(GAME_REFERENCE_WIDTH),
                            height: px(GAME_REFERENCE_HEIGHT),
                            justify_content: JustifyContent::Center,
                            align_items: if locale == Locale::Mongolian {
                                AlignItems::FlexStart
                            } else {
                                AlignItems::Center
                            },
                            flex_direction: FlexDirection::Column,
                            row_gap: px(16.0),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|intro| {
                        if locale == Locale::Mongolian {
                            let (rgba, lw, lh) = build_mongolian_lockup_rgba(
                                "ᠮᠣᠩᠭᠣᠯ ᠤᠨ ᠰᠠᠯᠬᠢ",
                                &credits_title_text(Locale::Mongolian),
                                &credits_theme_text(Locale::Mongolian),
                                30.0,
                                20.0,
                                [122, 122, 132],
                            );
                            let handle = images.add(rgba_to_bevy_image(rgba, lw, lh));
                            intro.spawn((
                                ImageNode {
                                    image: handle,
                                    color: Color::WHITE.with_alpha(0.0),
                                    ..default()
                                },
                                Node {
                                    width: px(lw as f32),
                                    height: px(lh as f32),
                                    margin: UiRect::horizontal(px((GAME_REFERENCE_WIDTH - lw as f32) * 0.5)),
                                    ..default()
                                },
                                Pickable::IGNORE,
                            ));
                        } else {
                            if let Some((seal_handle, seal_sz)) = seal_mong {
                                intro.spawn((
                                    ImageNode {
                                        image: seal_handle,
                                        color: ink_dark.with_alpha(0.0),
                                        ..default()
                                    },
                                    Node {
                                        width: px(seal_sz.x),
                                        height: px(seal_sz.y),
                                        ..default()
                                    },
                                    Pickable::IGNORE,
                                ));
                            }
                            intro.spawn((
                                Text::new(credits_title_text(locale)),
                                TextFont {
                                    font: body_font.clone(),
                                    font_size: 26.0,
                                    ..default()
                                },
                                TextColor(ink_dark.with_alpha(0.0)),
                                TextLayout::new_with_justify(Justify::Center),
                                Pickable::IGNORE,
                            ));
                            intro.spawn((
                                Text::new(credits_theme_text(locale)),
                                TextFont {
                                    font: body_font.clone(),
                                    font_size: 15.0,
                                    ..default()
                                },
                                TextColor(ink_soft.with_alpha(0.0)),
                                TextLayout::new_with_justify(Justify::Center),
                                Pickable::IGNORE,
                            ));
                        }
                    });

                // 6. Epilogue Closing Card (96.2..104.8s)
                stage
                    .spawn((
                        CreditsOutroOverlay,
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(0.0),
                            top: px(0.0),
                            width: px(GAME_REFERENCE_WIDTH),
                            height: px(GAME_REFERENCE_HEIGHT),
                            justify_content: JustifyContent::Center,
                            align_items: if locale == Locale::Mongolian {
                                AlignItems::FlexStart
                            } else {
                                AlignItems::Center
                            },
                            flex_direction: FlexDirection::Column,
                            row_gap: px(14.0),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|outro| {
                        if locale == Locale::Mongolian {
                            let (rgba, lw, lh) = build_mongolian_lockup_rgba(
                                "ᠮᠣᠩᠭᠣᠯ ᠤᠨ ᠰᠠᠯᠬᠢ",
                                &credits_closing_title(Locale::Mongolian),
                                &credits_thanks_text(Locale::Mongolian),
                                28.0,
                                23.0,
                                [72, 72, 82],
                            );
                            let handle = images.add(rgba_to_bevy_image(rgba, lw, lh));
                            outro.spawn((
                                ImageNode {
                                    image: handle,
                                    color: Color::WHITE.with_alpha(0.0),
                                    ..default()
                                },
                                Node {
                                    width: px(lw as f32),
                                    height: px(lh as f32),
                                    margin: UiRect::horizontal(px((GAME_REFERENCE_WIDTH - lw as f32) * 0.5)),
                                    ..default()
                                },
                                Pickable::IGNORE,
                            ));
                            outro.spawn((
                                Text::new("© 2026 WAWE LLC"),
                                TextFont {
                                    font: assets.load(CYRILLIC_FONT),
                                    font_size: 13.0,
                                    ..default()
                                },
                                TextColor(ink_soft.with_alpha(0.0)),
                                TextLayout::new_with_justify(Justify::Center),
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(0.0),
                                    bottom: px(112.0),
                                    width: px(GAME_REFERENCE_WIDTH),
                                    ..default()
                                },
                                Pickable::IGNORE,
                            ));
                        } else {
                            if let Some((outro_handle, outro_sz)) = outro_mong {
                                outro.spawn((
                                    ImageNode {
                                        image: outro_handle,
                                        color: ink_dark.with_alpha(0.0),
                                        ..default()
                                    },
                                    Node {
                                        width: px(outro_sz.x),
                                        height: px(outro_sz.y),
                                        ..default()
                                    },
                                    Pickable::IGNORE,
                                ));
                            }
                            outro.spawn((
                                Text::new(credits_closing_title(locale)),
                                TextFont {
                                    font: body_font.clone(),
                                    font_size: 26.0,
                                    ..default()
                                },
                                TextColor(ink_dark.with_alpha(0.0)),
                                TextLayout::new_with_justify(Justify::Center),
                                Pickable::IGNORE,
                            ));
                            outro.spawn((
                                Text::new(credits_thanks_text(locale)),
                                TextFont {
                                    font: body_font.clone(),
                                    font_size: 17.0,
                                    ..default()
                                },
                                TextColor(ink_mid.with_alpha(0.0)),
                                TextLayout::new_with_justify(Justify::Center),
                                Pickable::IGNORE,
                            ));
                            outro.spawn((
                                Text::new("© 2026 WAWE LLC"),
                                TextFont {
                                    font: assets.load(CYRILLIC_FONT),
                                    font_size: 13.0,
                                    ..default()
                                },
                                TextColor(ink_soft.with_alpha(0.0)),
                                TextLayout::new_with_justify(Justify::Center),
                                Pickable::IGNORE,
                            ));
                        }
                    });
            });

            // Bottom-right Skip button
            let skip_label = credits_skip_text(locale);
            if locale == Locale::Mongolian {
                let mut skip_btn = root.spawn((
                    Button,
                    UiAction::ExitCredits,
                    Node {
                        position_type: PositionType::Absolute,
                        right: px(48.0),
                        bottom: px(26.0),
                        padding: UiRect::axes(px(12.0), px(16.0)),
                        border: UiRect::all(px(1.0)),
                        border_radius: BorderRadius::all(px(6.0)),
                        ..default()
                    },
                    BorderColor::all(hair_border),
                    BackgroundColor(Color::srgba(0.99, 0.99, 0.98, 0.88)),
                ));
                if let Some((img, sz)) = rasterize_chapter_title_mongolian(skip_label, 18.0, 14.0, 115.0) {
                    let handle = images.add(img);
                    skip_btn.with_children(|btn| {
                        btn.spawn((
                            ImageNode {
                                image: handle,
                                color: ink_mid,
                                ..default()
                            },
                            Node {
                                width: px(sz.x),
                                height: px(sz.y),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ));
                    });
                }
            } else {
                root.spawn((
                    Button,
                    UiAction::ExitCredits,
                    Node {
                        position_type: PositionType::Absolute,
                        right: px(40.0),
                        bottom: px(24.0),
                        padding: UiRect::axes(px(20.0), px(9.0)),
                        border: UiRect::all(px(1.0)),
                        border_radius: BorderRadius::all(px(6.0)),
                        ..default()
                    },
                    BorderColor::all(hair_border),
                    BackgroundColor(Color::srgba(0.99, 0.99, 0.98, 0.88)),
                ))
                .with_children(|btn| {
                    btn.spawn((
                        Text::new(skip_label),
                        TextFont {
                            font: body_font,
                            font_size: 15.0,
                            ..default()
                        },
                        TextColor(ink_mid),
                        Pickable::IGNORE,
                    ));
                });
            }
        });
}

#[derive(SystemParam)]
struct CreditsNodeQueries<'w, 's> {
    stages: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<CreditsStage>,
            Without<CreditsInkBackdrop>,
            Without<CreditsMote>,
            Without<CreditsScrollTrack>,
            Without<CreditsCgFrame>,
            Without<CreditsCgPrevious>,
            Without<CreditsCgCurrent>,
            Without<CreditsProgressFill>,
        ),
    >,
    backdrops: Query<
        'w,
        's,
        (&'static mut Node, &'static mut ImageNode),
        (
            With<CreditsInkBackdrop>,
            Without<CreditsStage>,
            Without<CreditsCgFrame>,
            Without<CreditsCgPrevious>,
            Without<CreditsCgCurrent>,
            Without<CreditsMote>,
            Without<CreditsScrollTrack>,
            Without<CreditsProgressFill>,
        ),
    >,
    motes: Query<
        'w,
        's,
        (&'static CreditsMote, &'static mut Node, &'static mut BackgroundColor),
        (
            Without<CreditsStage>,
            Without<CreditsInkBackdrop>,
            Without<CreditsScrollTrack>,
            Without<CreditsCgFrame>,
            Without<CreditsCgPrevious>,
            Without<CreditsCgCurrent>,
            Without<CreditsProgressTrack>,
            Without<CreditsProgressFill>,
            Without<CreditsMongolianScrollChrome>,
        ),
    >,
    scroll_tracks: Query<
        'w,
        's,
        (&'static CreditsScrollTrack, &'static ComputedNode, &'static mut Node, &'static mut Visibility),
        (
            Without<CreditsStage>,
            Without<CreditsInkBackdrop>,
            Without<CreditsMote>,
            Without<CreditsCgFrame>,
            Without<CreditsCgPrevious>,
            Without<CreditsCgCurrent>,
            Without<CreditsProgressTrack>,
            Without<CreditsProgressFill>,
        ),
    >,
    cg_frames: Query<
        'w,
        's,
        (&'static mut BackgroundColor, &'static mut BorderColor),
        (
            With<CreditsCgFrame>,
            Without<CreditsStage>,
            Without<CreditsInkBackdrop>,
            Without<CreditsMote>,
            Without<CreditsScrollTrack>,
            Without<CreditsCgPrevious>,
            Without<CreditsCgCurrent>,
            Without<CreditsProgressTrack>,
            Without<CreditsProgressFill>,
            Without<CreditsMongolianScrollChrome>,
        ),
    >,
    prev_cgs: Query<
        'w,
        's,
        (&'static mut Node, &'static mut ImageNode),
        (
            With<CreditsCgPrevious>,
            Without<CreditsCgFrame>,
            Without<CreditsCgCurrent>,
            Without<CreditsInkBackdrop>,
            Without<CreditsStage>,
            Without<CreditsMote>,
            Without<CreditsScrollTrack>,
            Without<CreditsProgressTrack>,
            Without<CreditsProgressFill>,
        ),
    >,
    curr_cgs: Query<
        'w,
        's,
        (&'static mut Node, &'static mut ImageNode),
        (
            With<CreditsCgCurrent>,
            Without<CreditsCgFrame>,
            Without<CreditsCgPrevious>,
            Without<CreditsInkBackdrop>,
            Without<CreditsStage>,
            Without<CreditsMote>,
            Without<CreditsScrollTrack>,
            Without<CreditsProgressTrack>,
            Without<CreditsProgressFill>,
        ),
    >,
    progress_tracks: Query<
        'w,
        's,
        &'static mut BackgroundColor,
        (
            With<CreditsProgressTrack>,
            Without<CreditsCgFrame>,
            Without<CreditsProgressFill>,
            Without<CreditsMote>,
            Without<CreditsMongolianScrollChrome>,
        ),
    >,
    progress_bars: Query<
        'w,
        's,
        (&'static mut Node, &'static mut BackgroundColor),
        (
            With<CreditsProgressFill>,
            Without<CreditsCgFrame>,
            Without<CreditsProgressTrack>,
            Without<CreditsStage>,
            Without<CreditsInkBackdrop>,
            Without<CreditsMote>,
            Without<CreditsScrollTrack>,
            Without<CreditsCgPrevious>,
            Without<CreditsCgCurrent>,
            Without<CreditsMongolianScrollChrome>,
        ),
    >,
    scroll_chrome: Query<
        'w,
        's,
        (&'static CreditsMongolianScrollChrome, &'static mut BackgroundColor),
        (
            Without<CreditsMote>,
            Without<CreditsCgFrame>,
            Without<CreditsProgressTrack>,
            Without<CreditsProgressFill>,
        ),
    >,
}

fn set_overlay_alpha(
    overlay_q: &Query<&Children, With<CreditsIntroOverlay>>,
    outro_q: &Query<&Children, With<CreditsOutroOverlay>>,
    images_q: &mut Query<
        &mut ImageNode,
        (
            Without<CreditsInkBackdrop>,
            Without<CreditsCgPrevious>,
            Without<CreditsCgCurrent>,
        ),
    >,
    texts_q: &mut Query<&mut TextColor>,
    intro_a: f32,
    outro_a: f32,
) {
    for children in overlay_q {
        for child in children.iter() {
            if let Ok(mut img) = images_q.get_mut(child) {
                img.color = img.color.with_alpha(intro_a);
            }
            if let Ok(mut tc) = texts_q.get_mut(child) {
                let c = tc.0.to_srgba();
                *tc = TextColor(Color::srgba(c.red, c.green, c.blue, intro_a));
            }
        }
    }
    for children in outro_q {
        for child in children.iter() {
            if let Ok(mut img) = images_q.get_mut(child) {
                img.color = img.color.with_alpha(outro_a);
            }
            if let Ok(mut tc) = texts_q.get_mut(child) {
                let c = tc.0.to_srgba();
                *tc = TextColor(Color::srgba(c.red, c.green, c.blue, outro_a));
            }
        }
    }
}

fn animate_credits(
    time: Res<Time>,
    assets: Res<AssetServer>,
    prefs: Res<Preferences>,
    keyboard: Res<ButtonInput<KeyCode>>,
    pads: Query<(&Gamepad, Option<&Name>)>,
    ui_scale: Res<UiScale>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut clock: ResMut<CreditsClock>,
    mut next: ResMut<NextState<AppState>>,
    mut nodes: CreditsNodeQueries,
    intro_q: Query<&Children, With<CreditsIntroOverlay>>,
    outro_q: Query<&Children, With<CreditsOutroOverlay>>,
    mut overlay_imgs: Query<
        &mut ImageNode,
        (
            Without<CreditsInkBackdrop>,
            Without<CreditsCgPrevious>,
            Without<CreditsCgCurrent>,
        ),
    >,
    mut overlay_texts: Query<&mut TextColor>,
) {
    let pad_exit = pads.iter().any(|(pad, name)| {
        let east_confirm = crate::ui::controller::east_is_confirm(
            prefs.controller_confirm,
            crate::ui::controller::detect_family(pad.vendor_id(), name.map(Name::as_str)),
        );
        let cancel_btn = if east_confirm {
            GamepadButton::South
        } else {
            GamepadButton::East
        };
        pad.just_pressed(cancel_btn) || pad.just_pressed(GamepadButton::Start)
    });
    if keyboard.just_pressed(KeyCode::Escape) || pad_exit {
        next.set(AppState::Title);
        return;
    }

    let pad_fast_forward = pads.iter().any(|(pad, _)| {
        pad.pressed(GamepadButton::RightTrigger2)
            || pad.get(GamepadButton::RightTrigger2).unwrap_or(0.0) > 0.5
    });
    let dt = time.delta_secs().min(0.05);
    clock.age += if pad_fast_forward { dt * 3.0 } else { dt };

    #[cfg(target_arch = "wasm32")]
    if let Some(audio) = web_audio("game-bgm") {
        // Keep the scroll and film on the same clock even at low frame rates.
        if clock.age < CREDITS_DURATION && !audio.paused() && audio.current_time() > 0.0 {
            clock.age = audio.current_time() as f32;
        }
        let _ = audio.set_attribute("data-ending-time", &format!("{:.3}", clock.age));
        if clock.age >= CREDITS_DURATION && clock.age < CREDITS_DURATION + 35.0
            && audio.has_attribute("data-epilogue") {
            return;
        }
    }

    if clock.age >= CREDITS_DURATION {
        next.set(AppState::Title);
        return;
    }

    let t = clock.age;
    let energy = music_energy(t);

    // Center the 16:9 stage cleanly inside any aspect ratio
    let scale = ui_scale.0.max(0.001);
    let viewport = windows
        .single()
        .map(|w| Vec2::new(w.width() / scale, w.height() / scale))
        .unwrap_or(Vec2::new(GAME_REFERENCE_WIDTH, GAME_REFERENCE_HEIGHT));
    for mut node in &mut nodes.stages {
        node.left = px((viewport.x - GAME_REFERENCE_WIDTH) * 0.5);
        node.top = px((viewport.y - GAME_REFERENCE_HEIGHT) * 0.5);
    }

    // Music-reactive ink cloud backdrop (centered during intro & outro; left-aligned during Staff scroll)
    let intro_a = intro_card_alpha(t);
    let outro_a = outro_card_alpha(t);
    let side_shift = ink_side_shift(t);
    let bg_ink_scale = 1.0 + 0.045 * energy + 0.08 * (intro_a + outro_a);
    let bg_ink_alpha = 0.22 + 0.14 * energy + 0.26 * intro_a + 0.28 * outro_a;
    let ink_cx = 640.0 - 350.0 * side_shift;
    for (mut node, mut img) in &mut nodes.backdrops {
        let w = 360.0 * bg_ink_scale;
        let h = 504.0 * bg_ink_scale;
        node.width = px(w);
        node.height = px(h);
        node.left = px(ink_cx - w * 0.5);
        node.top = px(360.0 - h * 0.5);
        img.color = Color::WHITE.with_alpha(bg_ink_alpha.clamp(0.0, 0.72));
    }

    // Music-reactive floating sumi motes
    for (mote, mut node, mut bg) in &mut nodes.motes {
        let period = 10.0 + (mote.index % 6) as f32 * 1.15;
        let phase = (t / period + mote.index as f32 * 0.163).fract();
        let x = 70.0 + ((mote.index * 113 + 47) % 1140) as f32
            + ((phase + mote.index as f32 * 0.09) * std::f32::consts::TAU).sin() * 11.0;
        let y = 690.0 - phase * 650.0;
        let env = smoothstep(phase / 0.18) * smoothstep((1.0 - phase) / 0.20);
        let peak = (0.09 + 0.14 * energy) * mote.opacity * env;
        node.left = px(x - mote.diameter * 0.5);
        node.top = px(y - mote.diameter * 0.5);
        bg.0 = Color::srgba(0.14, 0.14, 0.17, peak);
    }

    // Scrolling Staff track (dynamically adapts to real layout extent so all entries clear cleanly)
    for (track, computed, mut node, mut visibility) in &mut nodes.scroll_tracks {
        // Keep the layout measurable, but never paint a clipped last line over the end card.
        let end = if track.horizontal { INK_RETURN_TIME } else { SCROLL_END_TIME };
        *visibility = if t >= end { Visibility::Hidden } else { Visibility::Inherited };
        if track.horizontal {
            // Keep the entire strip outside the clip while the edge masks are transparent.
            let sp = ((t - GALLERY_START_TIME) / (INK_RETURN_TIME - GALLERY_START_TIME))
                .clamp(0.0, 1.0);
            let logical_w = computed.size().x * computed.inverse_scale_factor();
            let distance = if logical_w > 100.0 {
                track.start_offset + logical_w
            } else {
                track.distance
            };
            clock.scroll_distance = distance;
            node.left = px(track.start_offset - sp * distance);
        } else {
            let logical_h = computed.size().y * computed.inverse_scale_factor();
            let distance = if logical_h > 100.0 {
                track.start_offset + logical_h
            } else {
                track.distance
            };
            clock.scroll_distance = distance;
            node.top = px(track.start_offset - scroll_progress(t) * distance);
        }
    }

    // CG Memory Carousel + Cover-fit Ken Burns
    let (curr_opt, prev_opt, mix, gal_alpha) = slide_blend(t);
    if curr_opt != clock.active_slide {
        if let Some(curr_idx) = curr_opt {
            let prev_handle = nodes.curr_cgs.iter().next().map(|(_, img)| img.image.clone());
            for (_, mut p_img) in &mut nodes.prev_cgs {
                p_img.image = prev_handle.clone().unwrap_or_default();
            }
            for (_, mut c_img) in &mut nodes.curr_cgs {
                c_img.image = assets.load(CREDITS_SLIDES[curr_idx].asset);
            }
        }
        clock.active_slide = curr_opt;
    }

    let (frame_w, frame_h) = if prefs.locale == Locale::Mongolian {
        (620.0_f32, 349.0_f32)
    } else {
        (656.0_f32, 369.0_f32)
    };
    for (mut node, mut img) in &mut nodes.curr_cgs {
        if let Some(idx) = curr_opt {
            let s = CREDITS_SLIDES[idx];
            let local_u = ((t - s.start) / (s.end - s.start).max(0.1)).clamp(0.0, 1.0);
            let (kb_scale, px_off, py_off) = ken_burns(idx, local_u);
            let base_w = frame_w.max(frame_h * s.aspect);
            let base_h = base_w / s.aspect;
            let w = base_w * kb_scale;
            let h = base_h * kb_scale;
            node.width = px(w);
            node.height = px(h);
            node.left = px((frame_w - w) * 0.5 + px_off);
            node.top = px((frame_h - h) * 0.5 + py_off);
            img.color = Color::WHITE.with_alpha(mix * gal_alpha);
        } else {
            img.color = Color::WHITE.with_alpha(0.0);
        }
    }
    for (mut node, mut img) in &mut nodes.prev_cgs {
        if let Some(p_idx) = prev_opt {
            let s = CREDITS_SLIDES[p_idx];
            let (kb_scale, px_off, py_off) = ken_burns(p_idx, 1.0);
            let base_w = frame_w.max(frame_h * s.aspect);
            let base_h = base_w / s.aspect;
            let w = base_w * kb_scale;
            let h = base_h * kb_scale;
            node.width = px(w);
            node.height = px(h);
            node.left = px((frame_w - w) * 0.5 + px_off);
            node.top = px((frame_h - h) * 0.5 + py_off);
            img.color = Color::WHITE.with_alpha((1.0 - mix) * gal_alpha);
        } else {
            img.color = Color::WHITE.with_alpha(0.0);
        }
    }

    for (mut frame_bg, mut frame_border) in &mut nodes.cg_frames {
        frame_bg.0 = Color::srgba(0.965, 0.953, 0.925, gal_alpha);
        *frame_border = BorderColor::all(Color::srgba(0.78, 0.77, 0.74, gal_alpha));
    }

    for (chrome, mut chrome_bg) in &mut nodes.scroll_chrome {
        chrome_bg.0 = chrome.0.with_alpha(chrome.0.alpha() * gal_alpha);
    }

    for mut track_bg in &mut nodes.progress_tracks {
        track_bg.0 = Color::srgba(0.78, 0.77, 0.74, 0.45 * gal_alpha);
    }
    for (mut bar, mut bar_bg) in &mut nodes.progress_bars {
        bar.width = px(frame_w * (t / CREDITS_DURATION).clamp(0.0, 1.0));
        bar_bg.0 = Color::srgba(0.28, 0.28, 0.32, gal_alpha);
    }

    set_overlay_alpha(&intro_q, &outro_q, &mut overlay_imgs, &mut overlay_texts, intro_a, outro_a);
}

fn cleanup_credits(
    mut commands: Commands,
    roots: Query<Entity, With<CreditsRoot>>,
    audio: Query<Entity, With<CreditsAudio>>,
) {
    for entity in &roots {
        commands.entity(entity).despawn();
    }
    for entity in &audio {
        commands.entity(entity).despawn();
    }
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(audio) = web_audio("game-bgm") {
            for attr in ["data-ending", "data-ending-time", "data-epilogue"] {
                let _ = audio.remove_attribute(attr);
            }
        }
        stop_web_bgm();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credits_use_current_route_even_with_both_achievements() {
        let mut session = Session::new(Locale::Japanese, "stage3");
        session.unlocked.insert("Achievement/ACH_TRUE_ENDING".into());
        session.unlocked.insert("Achievement/ACH_NORMAL_ENDING".into());
        assert!(!true_ending(&session));
        for flag in [true, false] {
            session.variables.insert("Ep1_TrueEndingAchieved".into(), mn_adv_script::Value::Bool(flag));
            assert_eq!(true_ending(&session), flag);
        }
    }

    fn resolve_test_path(rel: &str) -> bool {
        [rel.to_string(), format!("../../{rel}")]
            .iter()
            .any(|p| std::path::Path::new(p).is_file())
    }


    #[test]
    fn credits_vertical_reference_punctuation_uses_vertical_glyphs() {
        for size in [18.0, 25.0] {
            let (actual, _) = reference_column("《书名》〈篇名〉（版）(年)", size).unwrap();
            let (expected, _) = reference_column("︽书名︾︿篇名﹀︵版︶︵年︶", size).unwrap();
            assert_eq!(actual.data, expected.data);
        }
    }


    #[test]
    fn mongolian_credits_animate_queries_run_without_ecs_conflicts() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::state::app::StatesPlugin,
            bevy::asset::AssetPlugin::default(),
        ));
        app.init_asset::<Image>().init_asset::<Font>();
        app.init_resource::<ButtonInput<KeyCode>>();
        app.init_resource::<UiScale>();
        app.init_resource::<Preferences>();
        app.init_state::<AppState>();
        app.insert_resource(CreditsClock {
            age: 14.0,
            scroll_distance: 2000.0,
            active_slide: None,
        });
        app.add_systems(Update, animate_credits);
        let strip = app.world_mut().spawn((
            CreditsScrollTrack {
                horizontal: true,
                start_offset: 460.0,
                distance: 2460.0,
            },
            Node::default(),
        )).id();
        let vertical = app.world_mut().spawn((
            CreditsScrollTrack {
                horizontal: false,
                start_offset: 590.0,
                distance: 3400.0,
            },
            Node::default(),
        )).id();
        let mask = app.world_mut().spawn((
            CreditsMongolianScrollChrome(Color::WHITE.with_alpha(0.98)),
            BackgroundColor(Color::NONE),
        )).id();
        app.update();
        assert_eq!(app.world().get::<BackgroundColor>(mask).unwrap().0.alpha(), 0.98);
        for t in [0.0, 1.6, 3.8, 4.8, 5.0] {
            app.world_mut().resource_mut::<CreditsClock>().age = t;
            app.update();
            assert_eq!(app.world().get::<Node>(strip).unwrap().left, px(460.0));
            assert_eq!(app.world().get::<BackgroundColor>(mask).unwrap().0.alpha(), 0.0);
        }
        for t in [95.2, 96.0, 96.5, 101.0] {
            app.world_mut().resource_mut::<CreditsClock>().age = t;
            app.update();
            assert_eq!(app.world().get::<Node>(strip).unwrap().left, px(-2000.0));
            assert_eq!(app.world().get::<Visibility>(strip), Some(&Visibility::Hidden));
            let expected = if t < SCROLL_END_TIME { Visibility::Inherited } else { Visibility::Hidden };
            assert_eq!(app.world().get::<Visibility>(vertical), Some(&expected));
            assert_eq!(app.world().get::<BackgroundColor>(mask).unwrap().0.alpha(), 0.0);
        }
    }

    #[test]
    fn gamepad_exits_credits_and_rt_fast_forwards() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::state::app::StatesPlugin,
            bevy::asset::AssetPlugin::default(),
        ));
        app.init_asset::<Image>().init_asset::<Font>();
        app.init_resource::<ButtonInput<KeyCode>>();
        app.init_resource::<UiScale>();
        app.init_resource::<Preferences>();
        app.insert_state(AppState::Credits);
        app.insert_resource(CreditsClock {
            age: 10.0,
            scroll_distance: 2000.0,
            active_slide: None,
        });
        app.add_systems(Update, animate_credits);
        let mut pad = Gamepad::default();
        pad.digital_mut().press(GamepadButton::RightTrigger2);
        let pad_id = app.world_mut().spawn(pad).id();
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(20),
        ));
        // Bevy's first update initializes Time with delta = 0.
        app.update();
        app.world_mut().resource_mut::<CreditsClock>().age = 10.0;
        app.update();
        let after_ff = app.world().resource::<CreditsClock>().age;
        assert!(
            (after_ff - 10.06).abs() < 0.005,
            "expected 3x RT fast-forward (~10.06), got {after_ff}"
        );

        app.world_mut()
            .get_mut::<Gamepad>(pad_id)
            .unwrap()
            .digital_mut()
            .press(GamepadButton::East);
        app.update();
        assert!(matches!(
            app.world().resource::<NextState<AppState>>(),
            NextState::Pending(AppState::Title)
        ));
    }
}
