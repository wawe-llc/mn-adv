mod title_effects;
mod chapter_title_fx;
mod credits;
mod mongolian_tips;
mod mongolian_saves;
mod mongolian_settings;
mod mongolian_gallery;
mod mongolian_confirmation;
mod mongolian_pause;
mod mongolian_backlog;
mod mongolian_line_break;
mod controller;
use title_effects::TitleMenuMotion;
use crate::{
    AppState, achievement,
    model::{CameraState, GameLibrary, Locale, PendingSfxEvent, Session, ShakeTarget},
    save::{CURRENT_LOCALE_DEFAULT_VERSION, Preferences, SaveStore, SkipMode},
};
use bevy::{
    asset::RenderAssetUsages,
    audio::{AudioPlayer, AudioSink, AudioSinkPlayback, PlaybackSettings, Volume},
    ecs::system::SystemParam,
    input::mouse::{MouseScrollUnit, MouseWheel},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    ui::{FocusPolicy, RelativeCursorPosition},
    window::{MonitorSelection, PrimaryWindow, WindowMode},
};
use std::collections::VecDeque;
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Transform};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;

const FONT: &str = "assets/fonts/NotoSansSC-Regular.otf";
const JAPANESE_FONT: &str = "assets/fonts/NotoSansSC-Regular.otf";
const CYRILLIC_FONT: &str = "assets/fonts/LiberationSans.ttf";
#[cfg(not(target_arch = "wasm32"))]
const TITLE_THEME: &str = "assets/audio/title-theme.mp3";
#[cfg(not(any()))]
const MONGOLIAN_UNICODE_FONT: &str = "assets/fonts/NotoSansMongolian-Regular.ttf";
#[cfg(any())]
const MONGOLIAN_UNICODE_FONT: &str = "assets/fonts/NotoSansMongolian-Regular.ttf";
// The script translations mix standard Unicode Mongolian from DOCX files with
// LegacyTips/LegacyPUA PUA text extracted from PDFs. This combined font uses the
// DOCX's Mongolian White face for Unicode and LegacyTips glyphs for PUA text, so
// both sources keep their intended appearance and encoding.
const MONGOLIAN_DIALOGUE_FONT: &str = "assets/fonts/NotoSansMongolian-Regular.ttf";
const MONGOLIAN_TIPS_FONT: &str = "assets/fonts/NotoSansMongolian-Regular.ttf";
// Reviewed standard-Unicode labels from the supplied 操作説明.pdf.
const MN_UI_SETTINGS: &str = "ᠲᠣᠬᠢᠷᠠᠭᠤᠯᠭ᠎ᠠ";
const MN_UI_SWITCH_LANGUAGE: &str = "ᠬᠡᠯᠡ ᠰᠣᠯᠢᠬᠤ";
const MN_UI_TEXT_SPEED: &str = "ᠦᠰᠦᠭ ᠦᠨ ᠬᠤᠷᠳᠤ";
const MN_UI_AUTO_DELAY: &str = "ᠠᠦ᠋ᠲ᠋ᠣ᠋ ᠲᠣᠬᠢᠷᠠᠭᠤᠯᠭ᠎ᠠ";
const MN_UI_MASTER_VOLUME: &str = "ᠦᠨᠳᠦᠰᠦᠨ ᠳᠠᠭᠤᠨ ᠤ ᠲᠣᠬᠢᠷᠠᠭᠤᠯᠭ᠎ᠠ";
const MN_UI_BGM_VOLUME: &str = "ᠬᠥᠭᠵᠢᠮ ᠦᠨ ᠲᠣᠬᠢᠷᠠᠭᠤᠯᠭ᠎ᠠ";
const MN_UI_SFX_VOLUME: &str = "ᠳᠠᠭᠤᠨ ᠤ ᠬᠡᠮᠵᠢᠶ᠎ᠡ";
const MN_UI_WINDOW: &str = "ᠴᠣᠩᠬᠣ";
const MN_UI_BACK: &str = "ᠪᠤᠴᠠᠬᠤ";
const MN_UI_NEW_GAME: &str = "ᠰᠢᠨ᠎ᠡ ᠲᠣᠭᠯᠠᠭᠠᠮ";
const MN_UI_CONTINUE: &str = "ᠦᠷᠭᠦᠯᠵᠢᠯᠡᠭᠦᠯᠬᠦ";
const MN_UI_CG_GALLERY: &str = "CGᠰᠣᠨᠢᠷᠬᠠᠬᠤ";
const MN_UI_EXIT: &str = "ᠭᠠᠷᠬᠤ";
// Reuse wording already present in the save/load, glossary, backlog and title
// confirmation screens; do not synthesize another Mongolian translation.
const MN_UI_SAVE: &str = "ᠬᠠᠳᠠᠭᠠᠯᠠᠬᠤ";
const MN_UI_LOAD: &str = "ᠠᠴᠢᠶᠠᠯᠠᠬᠤ";
const MN_UI_TIPS: &str = "ᠲᠠᠶᠢᠯᠪᠤᠷᠢ";
const MN_UI_LOG: &str = "ᠶᠠᠷᠢᠶᠠᠨ ᠤ ᠲᠡᠮᠳᠡᠭᠯᠡᠯ";
const MN_UI_TO_TITLE: &str = "ᠭᠠᠷᠴᠠᠭ ᠤᠨ ᠳᠡᠯᠭᠡᠴᠡ ᠳ᠋ᠦ ᠪᠤᠴᠠᠬᠤ";
const MN_UI_SLOT: &str = "ᠬᠠᠳᠠᠭᠠᠯᠠᠮᠵᠢ";
const MN_UI_SAVED: &str = "ᠬᠠᠳᠠᠭᠠᠯᠠᠭᠰᠠᠨ";
const MN_UI_EMPTY: &str = "ᠬᠣᠭᠣᠰᠣᠨ";
const MONGOLIAN_COLUMN_HEIGHT: f32 = 250.0;
const MONGOLIAN_DIALOGUE_COLUMN_HEIGHT: f32 = MONGOLIAN_COLUMN_HEIGHT * UNITY_UI_SCALE;
const MONGOLIAN_SPEAKER_COLUMN_HEIGHT: f32 = 130.0;
const MONGOLIAN_COLUMN_WIDTH: f32 = 38.0;
const MONGOLIAN_CHARS_PER_COLUMN: usize = 13;
// Rotated glyph ink can extend beyond its horizontal advance.  Reserve a real
// top/bottom margin and measure the shaped ink, rather than guessing from a
// character count or from advances alone.
const MONGOLIAN_COLUMN_INK_TOP_PADDING: f32 = 6.0;
const MONGOLIAN_COLUMN_INK_BOTTOM_PADDING: f32 = 12.0;
// Cosmic Text rasterizes a rotated no-wrap line a few pixels beyond the raw
// OpenType X bounds because of its line box and antialias fringe.  Keep this
// calibrated reserve in addition to the exact outline metrics.
const MONGOLIAN_ROTATED_RASTER_SAFETY: f32 = 4.0;

fn mongolian_column_usable_height(column_height: f32) -> f32 {
    (column_height
        - MONGOLIAN_COLUMN_INK_TOP_PADDING
        - MONGOLIAN_COLUMN_INK_BOTTOM_PADDING
        - MONGOLIAN_ROTATED_RASTER_SAFETY)
        .max(1.0)
}

fn mongolian_column_vertical_offset() -> f32 {
    (MONGOLIAN_COLUMN_INK_TOP_PADDING - MONGOLIAN_COLUMN_INK_BOTTOM_PADDING) * 0.5
}
// Only the letter paper has fixed rules. Dialogue uses the space between
// the two embroidered side ornaments, measured in logical UI pixels.
const LETTER_TEXT_COLUMNS: usize = 14;
const MONGOLIAN_BODY_INSET: f32 = 115.1 * UNITY_UI_SCALE;
const MONGOLIAN_BODY_GAP: f32 = 7.0;

fn mongolian_column_capacity(body_width: f32) -> usize {
    // No trailing gap after the last column.
    ((body_width + MONGOLIAN_BODY_GAP) / (MONGOLIAN_COLUMN_WIDTH + MONGOLIAN_BODY_GAP))
        .floor().max(1.) as usize
}

fn mongolian_body_capacity(body: Option<&ComputedNode>) -> usize {
    // The initial frame and newly switched locales have not run UI layout yet.
    let width = body.map(|node| node.size().x * node.inverse_scale_factor())
        .filter(|w| w.is_finite() && *w > 0.)
        .unwrap_or_else(|| {
            dialogue_panel_geometry(Locale::Mongolian, GAME_REFERENCE_WIDTH, None).1
                - 2.0 * MONGOLIAN_BODY_INSET
        });
    mongolian_column_capacity(width)
}
// Unity's CanvasScaler targets 1920x1080, while Bevy's logical window is 1280x720.
const UNITY_UI_SCALE: f32 = 2.0 / 3.0;
const GAME_REFERENCE_WIDTH: f32 = 1280.0;
const GAME_REFERENCE_HEIGHT: f32 = 720.0;
const DIALOGUE_PANEL_WIDTH: f32 = 1801.0 * UNITY_UI_SCALE;
const DIALOGUE_PANEL_SIDE_MARGIN: f32 = (GAME_REFERENCE_WIDTH - DIALOGUE_PANEL_WIDTH) * 0.5;
const MONGOLIAN_NAME_PANEL_WIDTH: f32 = MONGOLIAN_COLUMN_WIDTH + 16.0;
const MONGOLIAN_NAME_PANEL_GAP: f32 = 4.0;
const DIALOGUE_PANEL_HEIGHT: f32 = 312.0 * UNITY_UI_SCALE;
const TOOLBAR_BOTTOM: f32 = 326.5 * UNITY_UI_SCALE;
const TOOLBAR_HEIGHT: f32 = 47.0 * UNITY_UI_SCALE;
// The side knots reach 80 source pixels into the frame. Latin words need
// matching 100-pixel insets (including shadow clearance), not the legacy
// 74-pixel right inset which lets long English lines touch the right knot.
fn dialogue_body_insets(locale: Locale) -> (f32, f32) {
    (100.0 * UNITY_UI_SCALE,
        if locale.uses_reviewed_chapter() { 100.0 } else { 74.0 } * UNITY_UI_SCALE)
}

fn dialogue_body_width(locale: Locale) -> f32 {
    let (left, right) = dialogue_body_insets(locale);
    DIALOGUE_PANEL_WIDTH - left - right
}

// Keep the complete printer (name + body) centered at the original width.
// Only traditional Mongolian reserves a column to the LEFT of the dialogue.
fn mongolian_name_panel_width(_speaker: Option<&str>) -> f32 {
    // A person's name always occupies one vertical column. Fit its font, not
    // its word boundaries or the surrounding dialogue geometry.
    MONGOLIAN_NAME_PANEL_WIDTH
}

fn dialogue_panel_geometry(locale: Locale, viewport_width: f32, speaker: Option<&str>) -> (f32, f32) {
    let left = ((viewport_width - DIALOGUE_PANEL_WIDTH) * 0.5).max(0.0);
    let inset = if locale == Locale::Mongolian {
        mongolian_name_panel_width(speaker) + MONGOLIAN_NAME_PANEL_GAP
    } else { 0.0 };
    (left + inset, DIALOGUE_PANEL_WIDTH - inset)
}
#[cfg(not(any()))]
fn MONGOLIAN_UI_FONT_BYTES() -> &'static [u8] { game_asset_bytes!("assets/fonts/NotoSansMongolian-Regular.ttf", "../../../examples/mongolian-wind-demo/assets/fonts/NotoSansMongolian-Regular.ttf") }
#[cfg(any())]
fn MONGOLIAN_UI_FONT_BYTES() -> &'static [u8] { game_asset_bytes!("assets/fonts/NotoSansMongolian-Regular.ttf", "../../../examples/mongolian-wind-demo/assets/fonts/NotoSansMongolian-Regular.ttf") }
fn MONGOLIAN_DIALOGUE_FONT_BYTES() -> &'static [u8] { game_asset_bytes!("assets/fonts/NotoSansMongolian-Regular.ttf", "../../../examples/mongolian-wind-demo/assets/fonts/NotoSansMongolian-Regular.ttf") }
// Unicode measurement and rasterization must always use the same active face.
// Keep standard Unicode and legacy script checks cleanly separated.
fn MONGOLIAN_WHITE_FONT_BYTES() -> &'static [u8] { MONGOLIAN_UI_FONT_BYTES() }
fn MONGOLIAN_TIPS_FONT_BYTES() -> &'static [u8] { game_asset_bytes!("assets/fonts/NotoSansMongolian-Regular.ttf", "../../../examples/mongolian-wind-demo/assets/fonts/NotoSansMongolian-Regular.ttf") }
fn CYRILLIC_FONT_BYTES() -> &'static [u8] { game_asset_bytes!("assets/fonts/LiberationSans.ttf", "../../../examples/mongolian-wind-demo/assets/fonts/LiberationSans.ttf") }
const BLUE: Color = Color::srgb(0.075, 0.25, 0.52);
const PAPER: Color = Color::srgb(0.94, 0.94, 0.91);
const SETTINGS_PAPER: Color = Color::srgb_u8(241, 241, 243);
const RESOLUTIONS: [(u32, u32); 3] = [(1280, 720), (1600, 900), (1920, 1080)];

fn ui<'a>(locale: Locale, chinese: &'a str, japanese: &'a str, mongolian: &'a str) -> &'a str {
    match locale {
        Locale::Chinese => chinese,
        Locale::TraditionalChinese => crate::traditional::ui(chinese),
        Locale::Japanese => japanese,
        Locale::Mongolian => mongolian,
        Locale::MongolianCyrillic => cyrillic_ui(chinese),
        Locale::English => crate::english::ui(chinese),
        Locale::Russian => crate::russian::ui(chinese),
    }
}

fn cyrillic_ui(chinese: &str) -> &str {
    match chinese {
        "：" => ": ",
        "蒙古之风 崇正学堂篇" => "Монголын салхи · Чунжэн танхим",
        "保存完成" => "Амжилттай хадгаллаа",
        "保存失败" => "Хадгалж чадсангүй",
        "保存" => "Хадгалах",
        "读取" => "Ачаалах",
        "词条" => "Тайлбар толь",
        "对话记录" => "Ярианы түүх",
        "返回标题" => "Үндсэн цэс",
        "快速保存完成" => "Түргэн хадгаллаа",
        "快速保存失败" => "Түргэн хадгалж чадсангүй",
        "快速读取完成" => "Түргэн хадгалалтыг ачааллаа",
        "读取完成" => "Амжилттай ачааллаа",
        "读取失败" => "Ачаалж чадсангүй",
        "没有可读取的快速存档" => "Ачаалах түргэн хадгалалт алга",
        "确定要覆盖这个存档吗？" => "Энэ хадгалалтыг дарж бичих үү?",
        "确定要返回标题画面吗？\n所有未保存的游戏进度都将丢失。" =>
            "Үндсэн цэс рүү буцах уу?\nХадгалаагүй бүх явц алдагдана.",
        "文字速度（字/秒）" => "Текстийн хурд (үсэг/секунд)",
        "购买后立即解锁本内容，永久持有。" =>
            "Худалдан авмагц энэ агуулга нээгдэж, хугацаагүй ашиглах боломжтой болно.",
        "测试菜单" => "Туршилтын цэс",
        "快速跳转" => "Түргэн шилжих",
        "返回" => "Буцах",
        "是" => "Тийм",
        "否" => "Үгүй",
        "设置" => "Тохиргоо",
        "语言" => "Хэл",
        "切换语言" => "Хэл солих",
        "自动播放延迟" => "Автомат тоглуулах саатал",
        "秒" => "секунд",
        "主音量" => "Ерөнхий дуу",
        "音乐音量" => "Хөгжмийн дуу",
        "音效音量" => "Дууны эффект",
        "显示模式" => "Дэлгэцийн горим",
        "无边框全屏" => "Хүрээгүй бүтэн дэлгэц",
        "窗口" => "Цонх",
        "快速存档" => "Түргэн хадгалах",
        "已保存" => "Хадгалсан",
        "空" => "Хоосон",
        "选择章节" => "Бүлэг сонгох",
        "解锁" => "Нээх",
        "立即购买" => "Одоо худалдаж авах",
        "稍后" => "Дараа",
        "恢复购买" => "Худалдан авалтыг сэргээх",
        "关闭" => "Хаах",
        "已解锁曲目" => "Нээгдсэн дуунууд",
        "未解锁" => "Нээгдээгүй",
        "原声音乐" => "Тоглоомын хөгжим",
        "暂无已解锁曲目" => "Дуу нээгдээгүй байна",
        "拖动或滚轮浏览曲目" => "Чирэх буюу хулганын хүрдээр гүйлгэнэ",
        "选择已解锁的曲目播放 · 循环播放" => "Дуугаа сонгон тоглуулна · Давтан тоглуулах",
        "上一首" => "Өмнөх",
        "播放" => "Тоглуулах",
        "下一首" => "Дараах",
        "基础设置" => "Ерөнхий",
        "文本" => "Текст",
        "音频" => "Дуу",
        "分辨率" => "Нягтаршил",
        "画质" => "Дүрсний чанар",
        "文字速度" => "Текстийн хурд",
        "自动播放间隔" => "Автомат тоглуулах завсар",
        "跳过模式" => "Алгасах горим",
        "字体大小" => "Үсгийн хэмжээ",
        "语音音量" => "Дүрийн дуу хоолой",
        "配音音量" => "Дүрийн дуу хоолой",
        "Windowed" => "Цонхтой",
        "Borderless" => "Хүрээгүй бүтэн дэлгэц",
        "Very Low" => "Маш бага",
        "Low" => "Бага",
        "Medium" => "Дунд",
        "High" => "Өндөр",
        "Very High" => "Маш өндөр",
        "Ultra" => "Хамгийн өндөр",
        "Read Only" => "Уншсан хэсэг",
        "Everything" => "Бүгд",
        "Small" => "Жижиг",
        "Default" => "Хэвийн",
        "Large" => "Том",
        "Extra Large" => "Маш том",
        _ => chinese,
    }
}

// Safety net for dynamic labels, saved history and legacy save-slot titles.
// Convert complete display strings, never assets or mn-adv command tokens.
fn localize_traditional_text(
    session: Option<Res<Session>>,
    mut texts: Query<&mut Text, Changed<Text>>,
    mut spans: Query<&mut TextSpan, Changed<TextSpan>>,
) {
    if !session.is_some_and(|session| session.locale == Locale::TraditionalChinese) {
        return;
    }
    for mut text in &mut texts {
        let translated = crate::traditional::display(&text.0);
        if text.0 != translated { text.0 = translated; }
    }
    for mut text in &mut spans {
        let translated = crate::traditional::display(&text.0);
        if text.0 != translated { text.0 = translated; }
    }
}

#[derive(Component)]
struct TraditionalImageLabel;

#[derive(Component)]
struct CyrillicImageLabel;

fn cyrillic_image_label(path: &str) -> Option<&'static str> {
    match path {
        "assets/ui/A5.png" => Some("Буцах"),
        "assets/ui/A9.png" => Some("Дуу"),
        "assets/ui/A10.png" => Some("Текст"),
        "assets/ui/A11.png" => Some("Ерөнхий"),
        "assets/ui/A25.png" => Some("Хадгалах"),
        "assets/ui/A26.png" => Some("Ачаалах"),
        "assets/ui/A27.png" => Some("Түргэн ачаалах"),
        "assets/ui/A32.png" => Some("Зургийн цомог"),
        "assets/ui/A33.png" => Some("Хөгжим"),
        _ => None,
    }
}

fn cyrillic_label_font_size(label: &str, width: f32, preferred: f32) -> f32 {
    let face = ttf_parser::Face::parse(CYRILLIC_FONT_BYTES(), 0).expect("bundled Cyrillic font");
    let units: f32 = label.chars().filter_map(|ch| face.glyph_index(ch))
        .filter_map(|id| face.glyph_hor_advance(id)).map(|advance| advance as f32).sum();
    preferred.min(width * face.units_per_em() as f32 / units.max(1.0))
}

fn localize_cyrillic_image_labels(
    mut commands: Commands, assets: Res<AssetServer>, session: Option<Res<Session>>,
    images: Query<(Entity, &ImageNode, &Node), Without<CyrillicImageLabel>>,
) {
    if !session.is_some_and(|s| s.locale == Locale::MongolianCyrillic) { return; }
    for (entity, image, node) in &images {
        let Some(path) = assets.get_path(image.image.id()) else { continue; };
        let Some(label) = cyrillic_image_label(&path.path().to_string_lossy().replace('\\', "/")) else { continue; };
        let width = if let Val::Px(width) = node.width { width } else { 186.0 };
        let mut blank = image.clone();
        blank.image = assets.load("assets/ui/A43.png");
        commands.entity(entity).insert((CyrillicImageLabel, blank)).with_children(|button| {
            button.spawn((Node { position_type: PositionType::Absolute,
                left: percent(12), top: percent(18), width: percent(76), height: percent(64),
                align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default()
            }, Pickable::IGNORE)).with_child((Text::new(label),
                TextFont { font: assets.load(CYRILLIC_FONT),
                    font_size: cyrillic_label_font_size(label, width * 0.72, 24.0), ..default() },
                TextColor(BLUE), TextLayout::new_with_justify(Justify::Center), Pickable::IGNORE));
        });
    }
}

fn traditional_image_label(path: &str) -> Option<&'static str> {
    match path {
        "assets/ui/A5.png" => Some("返回"),
        "assets/ui/A9.png" => Some("聲音"),
        "assets/ui/A10.png" => Some("文字"),
        "assets/ui/A11.png" => Some("基本設定"),
        "assets/ui/A25.png" => Some("儲存進度"),
        "assets/ui/A26.png" => Some("讀取進度"),
        "assets/ui/A27.png" => Some("快速讀取"),
        "assets/ui/A32.png" => Some("CG 鑑賞"),
        "assets/ui/A33.png" => Some("音樂鑑賞"),
        _ => None,
    }
}

fn localize_traditional_image_labels(
    mut commands: Commands,
    assets: Res<AssetServer>,
    session: Option<Res<Session>>,
    mut images: Query<(Entity, &mut ImageNode), Without<TraditionalImageLabel>>,
) {
    if !session.is_some_and(|session| session.locale == Locale::TraditionalChinese) {
        return;
    }
    for (entity, mut image) in &mut images {
        let Some(path) = assets.get_path(image.image.id()) else { continue; };
        let Some(label) = traditional_image_label(&path.path().to_string_lossy().replace('\\', "/")) else { continue; };
        image.image = assets.load("assets/ui/A43.png");
        commands.entity(entity).insert(TraditionalImageLabel).with_children(|parent| {
            // Reuse the blank ornamental frame rather than masking baked text;
            // no Simplified strokes can leak around the translated label.
            parent.spawn((Node {
                position_type: PositionType::Absolute,
                left: percent(12), top: percent(18), width: percent(76), height: percent(64),
                align_items: AlignItems::Center, justify_content: JustifyContent::Center,
                ..default()
            }, Pickable::IGNORE)).with_child((
                Text::new(label),
                TextFont { font: assets.load(FONT), font_size: 24.0, ..default() },
                TextColor(BLUE), TextLayout::new_with_justify(Justify::Center), Pickable::IGNORE,
            ));
        });
    }
}

#[cfg(any())]
fn configure_eval_mongolian_font_smoothing(
    assets: Res<AssetServer>,
    mut fonts: Query<&mut TextFont, Changed<TextFont>>,
) {
    let pixel_font: Handle<Font> = assets.load(MONGOLIAN_UNICODE_FONT);
    for mut font in &mut fonts {
        if font.font == pixel_font && font.font_smoothing != bevy::text::FontSmoothing::None {
            font.font_smoothing = bevy::text::FontSmoothing::None;
        }
    }
}

pub(crate) fn ui_font(locale: Locale) -> &'static str {
    match locale {
        // The reviewed operation guide uses Mongolian White. Keep UI shaping
        // and advances on that original face; the merged dialogue face has
        // deliberately tightened advances and is reserved for mixed PUA story
        // text rather than exact UI reproduction.
        Locale::Mongolian => MONGOLIAN_UNICODE_FONT,
        Locale::MongolianCyrillic => CYRILLIC_FONT,
        Locale::English | Locale::Russian => CYRILLIC_FONT,
        Locale::Japanese => JAPANESE_FONT,
        Locale::Chinese | Locale::TraditionalChinese => FONT,
    }
}

fn ui_separator(locale: Locale) -> &'static str {
    ui(locale, "：", "：", ": ")
}

fn save_toast(locale: Locale, saved: bool) -> ToastRequest {
    if saved {
        ToastRequest::info(ui(locale, "保存完成", "セーブしました", "ᠬᠠᠳᠠᠭᠠᠯᠠᠪᠠ"))
    } else {
        ToastRequest::error(ui(
            locale,
            "保存失败",
            "セーブに失敗しました",
            "ᠬᠠᠳᠠᠭᠠᠯᠠᠵᠤ ᠴᠢᠳᠠᠭᠰᠠᠨ ᠦᠭᠡᠢ",
        ))
    }
}

fn dialogue_font(locale: Locale) -> &'static str {
    match locale {
        Locale::Mongolian => MONGOLIAN_DIALOGUE_FONT,
        Locale::MongolianCyrillic => CYRILLIC_FONT,
        Locale::English | Locale::Russian => CYRILLIC_FONT,
        Locale::Japanese => JAPANESE_FONT,
        Locale::Chinese | Locale::TraditionalChinese => FONT,
    }
}

fn mongolian_story_font(source: &str) -> &'static str {
    if is_legacy_pua_text(source) {
        MONGOLIAN_DIALOGUE_FONT
    } else {
        MONGOLIAN_UNICODE_FONT
    }
}

fn body_font_size(index: usize) -> f32 {
    // SettingsUI serializes [25, -1, 35, 40]. Bevy/ab_glyph rasterizes the
    // bundled Roboto smaller than Unity's dynamic-font path, hence the
    // empirically matched 45/50 px equivalents for Unity's 35/40 settings.
    [25.0, 30.0, 45.0, 50.0][index.min(3)]
}

fn speaker_font_size(index: usize) -> f32 {
    [25.0, 40.0, 45.0, 50.0][index.min(3)]
}

fn fitted_speaker_font_size(locale: Locale, name: &str, index: usize) -> f32 {
    let preferred = speaker_font_size(index) * UNITY_UI_SCALE;
    if locale.uses_reviewed_chapter() || locale == Locale::MongolianCyrillic {
        return cyrillic_label_font_size(name, (357.4 - 12.0) * UNITY_UI_SCALE, preferred);
    }
    if locale != Locale::Japanese { return preferred; }
    // Japanese name/readings are full-width glyphs. Conservatively reserve an
    // em even for spaces/Latin characters, plus 12 reference pixels of inset.
    preferred.min((357.4 - 12.0) * UNITY_UI_SCALE / name.chars().count().max(1) as f32)
}

fn japanese_name_ruby(locale: Locale, source: &str) -> (&str, Option<String>) {
    if locale != Locale::Japanese { return (source, None); }
    let Some((base, reading)) = source.rsplit_once('（') else { return (source, None); };
    let Some(reading) = reading.strip_suffix('）') else { return (source, None); };
    let reading: String = reading.chars().filter(|c| !c.is_whitespace()).collect();
    if base.is_empty() || base.contains('（') || reading.is_empty()
        || !reading.chars().all(|c| ('\u{3040}'..='\u{30ff}').contains(&c)) {
        return (source, None);
    }
    (base.trim(), Some(reading))
}

const JAPANESE_NAMEPLATE_HEIGHT: f32 = 86.0;

fn speaker_frame_mode(height: f32) -> bevy::ui::widget::NodeImageMode {
    // Preserve the complete top/bottom ornaments; only the plain middle of
    // A2 (446 x 110) may stretch horizontally. Scale side caps uniformly.
    bevy::ui::widget::NodeImageMode::Sliced(bevy::sprite::TextureSlicer {
        border: bevy::sprite::BorderRect { min_inset: Vec2::new(48.0, 54.0), max_inset: Vec2::new(48.0, 54.0) },
        max_corner_scale: height / 110.0 * UNITY_UI_SCALE,
        ..default()
    })
}

fn speaker_panel_width(locale: Locale, source: &str, font_index: usize) -> f32 {
    if locale != Locale::Japanese { return 446.0; }
    let (name, reading) = japanese_name_ruby(locale, source);
    let base_size = if reading.is_some() { speaker_font_size(font_index).min(40.0) }
        else { speaker_font_size(font_index) };
    let name_width = name.chars().count() as f32 * base_size;
    let ruby_width = reading.as_deref().unwrap_or("").chars().count() as f32 * 18.0;
    (name_width.max(ruby_width) + 88.6).clamp(230.0, 446.0)
}

fn fit_reviewed_japanese_speaker_names(
    session: Res<Session>, prefs: Res<Preferences>, assets: Res<AssetServer>,
    mut speakers: Query<(Ref<Text>, &mut TextFont, &mut Node, &mut TextLayout), (With<SpeakerText>, Without<SpeakerRuby>)>,
    mut panels: Query<(&mut Node, Option<&mut ImageNode>), (With<SpeakerPanel>, Without<SpeakerText>, Without<SpeakerRuby>, Without<MongolianNameFrame>, Without<MongolianSpeakerRoot>)>,
    mut rubies: Query<(&mut Text, &mut TextFont, &mut Node), (With<SpeakerRuby>, Without<SpeakerText>)>,
    mut vertical_frames: Query<(&mut Node, &mut ImageNode), (With<MongolianNameFrame>, Without<SpeakerPanel>, Without<SpeakerText>, Without<SpeakerRuby>, Without<MongolianSpeakerRoot>)>,
    mut vertical_roots: Query<&mut Node, (With<MongolianSpeakerRoot>, Without<SpeakerPanel>, Without<SpeakerText>, Without<SpeakerRuby>, Without<MongolianNameFrame>)>,
) {
    if session.locale == Locale::Mongolian {
        let width = mongolian_name_panel_width(session.speaker.as_deref());
        for (mut node, _) in &mut panels {
            if node.width == px(width) { continue; }
            node.width = px(width);
            node.left = px(-(width + MONGOLIAN_NAME_PANEL_GAP));
        }
        for (mut node, mut image) in &mut vertical_frames {
            if node.height == px(width) { continue; }
            node.left = px((width - DIALOGUE_PANEL_HEIGHT) * 0.5);
            node.top = px((DIALOGUE_PANEL_HEIGHT - width) * 0.5);
            node.height = px(width);
            image.image_mode = speaker_frame_mode(width / UNITY_UI_SCALE);
        }
        for mut node in &mut vertical_roots {
            if node.width == px(width - 16.0) { continue; }
            node.left = px(8.0);
            node.width = px(width - 16.0);
        }
    }
    let (_, reading) = japanese_name_ruby(session.locale, session.speaker.as_deref().unwrap_or(""));
    let width = speaker_panel_width(session.locale, session.speaker.as_deref().unwrap_or(""), prefs.font_size_index);
    let content_width = (width - 88.6) * UNITY_UI_SCALE;
    if session.locale != Locale::Mongolian {
        let height = if session.locale == Locale::Japanese { JAPANESE_NAMEPLATE_HEIGHT } else { 110.0 };
        for (mut node, image) in &mut panels {
            let desired = px(width * UNITY_UI_SCALE);
            if node.width != desired { node.width = desired; }
            let desired_height = px(height * UNITY_UI_SCALE);
            if node.height != desired_height {
                node.height = desired_height;
                node.top = px(-height * UNITY_UI_SCALE);
                if let Some(mut image) = image { image.image_mode = speaker_frame_mode(height); }
            }
        }
    }
    for (text, mut font, mut node, mut layout) in &mut speakers {
        if !text.is_changed() && !session.is_changed() && !prefs.is_changed() { continue; }
        let mut size = fitted_speaker_font_size(session.locale, &text, prefs.font_size_index);
        if reading.is_some() { size = size.min(40.0 * UNITY_UI_SCALE); }
        if session.locale == Locale::Japanese {
            size = size.min(content_width / text.chars().count().max(1) as f32);
        }
        font.font_size = size;
        if session.locale == Locale::Russian { font.font = assets.load(crate::russian::display_font(&text)); }
        node.width = px(content_width);
        node.left = px(44.3 * UNITY_UI_SCALE + if session.locale == Locale::Japanese {
            ((content_width - text.chars().count() as f32 * size) * 0.5).max(0.0)
        } else { 0.0 });
        node.top = if reading.is_some() { px(26.0 * UNITY_UI_SCALE) }
            else if session.locale == Locale::Japanese { px(((JAPANESE_NAMEPLATE_HEIGHT - size / UNITY_UI_SCALE) * 0.5 - 3.0) * UNITY_UI_SCALE) }
            else { px(24.1 * UNITY_UI_SCALE
                + (speaker_font_size(prefs.font_size_index) * UNITY_UI_SCALE - size) * 0.6) };
        *layout = if session.locale == Locale::Japanese {
            TextLayout { justify: if reading.is_some() { Justify::Center } else { Justify::Left }, ..TextLayout::new_with_no_wrap() }
        } else if session.locale == Locale::MongolianCyrillic {
            // Retain the translator's Latin reading, but never wrap it across
            // the frame/baseline. The measured fitter reserves both side caps.
            TextLayout::new_with_no_wrap()
        } else { TextLayout::default() };
    }
    for (mut text, mut font, mut node) in &mut rubies {
        let value = reading.as_deref().unwrap_or("");
        if !session.is_changed() && !prefs.is_changed() && text.0 == value { continue; }
        if text.0 != value { text.0 = value.to_string(); }
        node.display = if reading.is_some() { Display::Flex } else { Display::None };
        font.font_size = (18.0 * UNITY_UI_SCALE).min(content_width / value.chars().count().max(1) as f32);
        node.width = px(content_width);
        node.left = px(44.3 * UNITY_UI_SCALE
            + ((content_width - value.chars().count() as f32 * font.font_size) * 0.5).max(0.0));
    }
}

fn choice_font_size(index: usize) -> f32 {
    [25.0, 40.0, 45.0, 50.0][index.min(3)]
}

const CHOICE_FRAME: &str = "assets/ui/A2.png";
const VERTICAL_CHOICE_HEIGHT: f32 = 310.0;
const VERTICAL_CHOICE_COLUMN_HEIGHT: f32 = 232.0;
const VERTICAL_CHOICE_COLUMN_WIDTH: f32 = 32.0;
const VERTICAL_CHOICE_COLUMN_GAP: f32 = 7.0;

struct VerticalChoiceLayout {
    columns: Vec<String>,
    font_size: f32,
    body_height: f32,
    width: f32,
}

fn english_display_font(text: &str) -> &'static str {
    let face = ttf_parser::Face::parse(CYRILLIC_FONT_BYTES(), 0).expect("Latin font");
    if text.chars().any(|ch| !ch.is_whitespace() && face.glyph_index(ch).is_none()) {
        // Reviewed glossary copy retains some full-width punctuation. Use the
        // resident CJK face rather than rewriting copy or displaying tofu.
        FONT
    } else { CYRILLIC_FONT }
}

fn reviewed_display_font(locale: Locale, text: &str) -> &'static str {
    if locale == Locale::Russian { crate::russian::display_font(text) } else { english_display_font(text) }
}

#[derive(Component)]
struct EnglishImageLabel;

fn english_image_label(path: &str) -> Option<&'static str> {
    let source = match path {
        "assets/ui/A5.png" => "返回",
        "assets/ui/A9.png" => "音频",
        "assets/ui/A10.png" => "文本",
        "assets/ui/A11.png" => "基础设置",
        "assets/ui/A25.png" => "保存",
        "assets/ui/A26.png" => "读取",
        "assets/ui/A27.png" => "快速读取完成",
        "assets/ui/A32.png" => "鉴赏室",
        "assets/ui/A33.png" => "音乐鉴赏",
        _ => return None,
    };
    // Quick Load's reviewed completed-message starts with the action label.
    Some(if source == "快速读取完成" {
        crate::english::ui(source).strip_suffix(" complete").unwrap()
    } else { crate::english::ui(source) })
}

fn russian_image_label(path: &str) -> Option<&'static str> {
    let source = match path {
        "assets/ui/A5.png" => "返回",
        "assets/ui/A9.png" => "音频",
        "assets/ui/A10.png" => "文本",
        "assets/ui/A11.png" => "基础设置",
        "assets/ui/A25.png" => "保存",
        "assets/ui/A26.png" => "读取",
        "assets/ui/A27.png" => "快速读取完成",
        "assets/ui/A32.png" => "鉴赏室",
        "assets/ui/A33.png" => "音乐鉴赏",
        _ => return None,
    };
    Some(if source == "快速读取完成" {
        crate::russian::ui(source).strip_suffix(" завершена").expect("reviewed quick-load label")
    } else { crate::russian::ui(source) })
}

fn localize_english_image_labels(
    mut commands: Commands, assets: Res<AssetServer>, session: Option<Res<Session>>,
    images: Query<(Entity, &ImageNode, &Node), Without<EnglishImageLabel>>,
) {
    let Some(session) = session else { return; };
    if !session.locale.uses_reviewed_chapter() { return; }
    for (entity, image, node) in &images {
        let Some(path) = assets.get_path(image.image.id()) else { continue; };
        let path = path.path().to_string_lossy().replace('\\', "/");
        let Some(label) = (if session.locale == Locale::Russian { russian_image_label(&path) }
            else { english_image_label(&path) }) else { continue; };
        let width = if let Val::Px(width) = node.width { width } else { 186.0 };
        let mut blank = image.clone();
        blank.image = assets.load("assets/ui/A43.png");
        commands.entity(entity).insert((EnglishImageLabel, blank)).with_children(|button| {
            button.spawn((Node { position_type: PositionType::Absolute,
                left: percent(12), top: percent(18), width: percent(76), height: percent(64),
                align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default()
            }, Pickable::IGNORE)).with_child((Text::new(label),
                TextFont { font: assets.load(CYRILLIC_FONT),
                    font_size: cyrillic_label_font_size(label, width * 0.72, 24.0), ..default() },
                TextColor(BLUE), TextLayout::new_with_justify(Justify::Center), Pickable::IGNORE));
        });
    }
}

const STANDARD_TIP_TITLE_WIDTH: f32 = 780.0;

fn standard_tip_title_font_size(locale: Locale, title: &str) -> f32 {
    // Reserve space for shaping/rounding. Long localized headers shrink,
    // rather than putting a second line into the description below.
    let width = STANDARD_TIP_TITLE_WIDTH * UNITY_UI_SCALE * 0.9;
    let preferred = 65.0 * UNITY_UI_SCALE;
    if locale == Locale::MongolianCyrillic || (locale.uses_reviewed_chapter()
        && reviewed_display_font(locale, title) == CYRILLIC_FONT)
    {
        cyrillic_label_font_size(title, width, preferred)
    } else {
        preferred.min(width / standard_text_advance_units(title).max(1.0))
    }
}

fn horizontal_choice_font(locale: Locale, text: &str) -> &'static str {
    match locale {
        Locale::English => english_display_font(text),
        Locale::Russian => crate::russian::display_font(text),
        Locale::Mongolian => FONT,
        _ => dialogue_font(locale),
    }
}

fn vertical_choice_layout(text: &str, font_index: usize) -> VerticalChoiceLayout {
    let font_size = [20.0, 23.0, 25.0, 27.0][font_index.min(3)];
    let bytes = if is_legacy_pua_text(text) { MONGOLIAN_DIALOGUE_FONT_BYTES() } else { MONGOLIAN_UI_FONT_BYTES() };
    let columns = mongolian_columns_by_width_for_font(text, font_size,
        mongolian_column_usable_height(VERTICAL_CHOICE_COLUMN_HEIGHT), MONGOLIAN_CHARS_PER_COLUMN, bytes);
    let count = columns.len().max(1) as f32;
    let ink_height = columns.iter().filter_map(|column| mongolian_text_ink_metrics(column, font_size, bytes))
        .map(|metrics| metrics.ink_max_px.max(metrics.advance_px)).fold(0.0_f32, f32::max);
    VerticalChoiceLayout {
        width: (count * VERTICAL_CHOICE_COLUMN_WIDTH + (count - 1.0) * VERTICAL_CHOICE_COLUMN_GAP + 48.0).max(112.0),
        body_height: (ink_height.ceil() + MONGOLIAN_COLUMN_INK_TOP_PADDING + MONGOLIAN_COLUMN_INK_BOTTOM_PADDING)
            .clamp(48.0, VERTICAL_CHOICE_COLUMN_HEIGHT),
        columns, font_size,
    }
}

fn vertical_choice_group_width<'a>(texts: impl Iterator<Item = &'a str>, font_index: usize) -> f32 {
    texts.map(|text| vertical_choice_layout(text, font_index).width).fold(112.0, f32::max)
}

fn vertical_choice_color(interaction: Interaction) -> Color {
    match interaction {
        Interaction::None => Color::srgba(0.96, 0.96, 0.945, 0.94),
        Interaction::Hovered => Color::srgb(0.86, 0.92, 0.99),
        Interaction::Pressed => Color::srgb(0.72, 0.82, 0.95),
    }
}

#[derive(Component)]
struct VerticalChoiceFramePiece;

fn vertical_choice_frame_slices(width: f32) -> Vec<(Rect, Rect)> {
    // Fixed-size corners match the toast artwork even when two choices have
    // different widths. Bevy's standard slicer shrinks corners with card width.
    let sx = [0.0, 48.0, 398.0, 446.0];
    let sy = [0.0, 54.0, 56.0, 110.0];
    let dx = [0.0, 32.0, width - 32.0, width];
    let dy = [0.0, 36.0, VERTICAL_CHOICE_HEIGHT - 36.0, VERTICAL_CHOICE_HEIGHT];
    let mut slices = Vec::new();
    for y in 0..3 { for x in 0..3 {
        slices.push((Rect::new(sx[x], sy[y], sx[x+1], sy[y+1]),
            Rect::new(dx[x], dy[y], dx[x+1], dy[y+1])));
    }}
    slices
}

fn spawn_vertical_choice_frame(parent: &mut ChildSpawnerCommands, assets: &AssetServer, width: f32) {
    let texture = assets.load(CHOICE_FRAME);
    for (source, target) in vertical_choice_frame_slices(width) {
        parent.spawn((VerticalChoiceFramePiece, ImageNode {
            rect: Some(source), color: vertical_choice_color(Interaction::None),
            ..ImageNode::new(texture.clone())
        }, Node {
            position_type: PositionType::Absolute, left: px(target.min.x), top: px(target.min.y),
            width: px(target.width()), height: px(target.height()), ..default()
        }, Pickable::IGNORE));
    }
}

fn vertical_choice_frame_visuals(
    choices: Query<&Interaction, With<ChoiceButton>>,
    mut pieces: Query<(&ChildOf, &mut ImageNode), With<VerticalChoiceFramePiece>>,
) {
    for (parent, mut image) in &mut pieces {
        if let Ok(interaction) = choices.get(parent.parent()) {
            let color = vertical_choice_color(*interaction);
            if image.color != color { image.color = color; }
        }
    }
}

fn choice_uses_vertical_text(text: &str) -> bool {
    is_legacy_pua_text(text) || text.chars().any(|c| ('\u{1800}'..='\u{18af}').contains(&c))
}
fn choice_frame_color(interaction: Interaction) -> Color {
    match interaction {
        Interaction::None => Color::WHITE.with_alpha(0.94),
        Interaction::Hovered => Color::WHITE,
        Interaction::Pressed => Color::srgb(0.78, 0.78, 0.78),
    }
}

fn choice_frame_image(assets: &AssetServer) -> ImageNode {
    ImageNode {
        color: choice_frame_color(Interaction::None),
        image_mode: bevy::ui::widget::NodeImageMode::Sliced(bevy::sprite::TextureSlicer {
            border: bevy::sprite::BorderRect::all(48.0),
            max_corner_scale: UNITY_UI_SCALE,
            ..default()
        }),
        ..ImageNode::new(assets.load(CHOICE_FRAME))
    }
}

#[derive(Component)]
struct TitleRoot;
#[derive(Component)]
struct TitleFrameBase;
#[derive(Component)]
struct TitleFrameBlend;
#[derive(Component)]
struct TitleAudio;
#[derive(Component)]
struct GameRoot;
#[derive(Component)]
struct GameBackground;
#[derive(Component)]
struct PreviousBackground;
#[derive(Component)]
struct ChapterTitleOverlay;
#[derive(Component)]
struct ChapterTitleStage;
#[derive(Component)]
struct ActorLayer;
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct GamePresentation;

#[derive(Component)]
pub(crate) struct ActorImage {
    pub(crate) id: String,
    pub(crate) appearance: String,
    start_left: f32,
    current_left: f32,
    base_left: f32,
    start_bottom: f32,
    current_bottom: f32,
    base_bottom: f32,
    start_width: f32,
    current_width: f32,
    base_width: f32,
    start_height: f32,
    current_height: f32,
    base_height: f32,
    age: f32,
    start_color: Color,
    current_color: Color,
    base_color: Color,
    fade_in: bool,
    removing: bool,
}
#[derive(Component)]
struct SpeakerText;
#[derive(Component)]
struct SpeakerRuby;
#[derive(Component)]
struct BodyText;
#[derive(Component)]
struct ChoiceText;
#[derive(Component)]
struct DialogueText;
#[derive(Component)]
struct MongolianSpeakerRoot;
#[derive(Component)]
struct MongolianBodyRoot;
#[derive(Component)]
struct DialogueWritingMode(bool);
#[derive(Component)]
struct ChoiceRoot;
#[derive(Component, Default)]
struct RenderedChoices(Option<String>);

fn choice_presentation_key(session: &Session, prefs: &Preferences) -> String {
    format!("{:?}:{}:{:?}", session.locale, prefs.font_size_index, session.choices)
}

fn choice_group_node(session: &Session, vertical: bool) -> Node {
    // The lake scene hides the dialogue panel. Center the entire group on
    // every attempt and leave the right-hand shore free for the pig.
    let lake = session.choices.iter().any(|choice| choice.target == ".猪");
    let inset = percent(if vertical { 5 } else if lake { 26 } else { 18 });
    Node {
        position_type: PositionType::Absolute,
        left: inset,
        right: inset,
        top: if lake { px(0) } else if vertical { px(156) }
            else { percent(if session.choices.len() > 3 { 12 } else { 22 }) },
        height: if lake { percent(100) } else if vertical { px(VERTICAL_CHOICE_HEIGHT) }
            else { Val::Auto },
        flex_direction: if vertical { FlexDirection::Row } else { FlexDirection::Column },
        justify_content: if vertical || lake { JustifyContent::Center } else { JustifyContent::FlexStart },
        align_items: if vertical { AlignItems::Center } else { AlignItems::Stretch },
        column_gap: px(if vertical { 20 } else { 0 }),
        row_gap: px(if vertical { 0 } else { 14 }),
        ..default()
    }
}
#[derive(Component)]
struct DialoguePanel;
#[derive(Component)]
struct DialogueFrameArtwork;
#[derive(Component)]
struct DialogueOuterFrame;
#[derive(Resource, Default)]
struct DialogueFrameTexture(Option<Handle<Image>>);

// UV slices tile the paper exactly once, avoiding doubled translucent fill.
// Move only the side knots 16 source pixels inward; the curl tips overlapping
// their top/bottom rows stay in place. Original artwork is never repainted.
fn dialogue_frame_slices() -> Vec<(Rect, Rect)> {
    let mut slices = Vec::new();
    let mut add = |source: Rect, destination: Rect| slices.push((source, destination));
    for rect in [Rect::new(17.0, 17.0, 1784.0, 111.0), Rect::new(17.0, 202.0, 1784.0, 295.0)] {
        add(rect, rect);
    }
    for (top, bottom, knot_left) in [(111.0, 116.0, 32.0), (116.0, 196.0, 17.0), (196.0, 202.0, 32.0)] {
        if knot_left > 17.0 {
            for rect in [Rect::new(17.0, top, knot_left, bottom), Rect::new(1801.0 - knot_left, top, 1784.0, bottom)] {
                add(rect, rect);
            }
        }
        // Fill the newly exposed strips with the original paper sample.
        let paper = Rect::new(100.0, 150.0, 101.0, 151.0);
        add(paper, Rect::new(knot_left, top, knot_left + 16.0, bottom));
        add(paper, Rect::new(1801.0 - knot_left - 16.0, top, 1801.0 - knot_left, bottom));
        add(Rect::new(knot_left, top, 64.0, bottom), Rect::new(knot_left + 16.0, top, 80.0, bottom));
        add(Rect::new(1737.0, top, 1801.0 - knot_left, bottom), Rect::new(1721.0, top, 1801.0 - knot_left - 16.0, bottom));
        let center = Rect::new(80.0, top, 1721.0, bottom);
        add(center, center);
    }
    slices
}

fn spawn_dialogue_frame_artwork(panel: &mut ChildSpawnerCommands, assets: &AssetServer) {
    panel.spawn((
        DialogueFrameArtwork,
        ImageNode {
            rect: Some(Rect::new(0.0, 0.0, 1801.0, 312.0)),
            ..ImageNode::new(assets.load("assets/ui/A1-linear-alpha.png"))
        },
        Node {
            position_type: PositionType::Absolute,
            left: px(0.0),
            top: px(0.0),
            width: percent(100.0),
            height: percent(100.0),
            ..default()
        },
        Pickable::IGNORE,
    ));
    spawn_dialogue_outer_frame(panel);
}

fn spawn_dialogue_outer_frame(panel: &mut ChildSpawnerCommands) {
    // A geometric border has one thickness on every edge, even when the
    // Mongolian nameplate narrows the body without changing its height.
    panel.spawn((
        DialogueOuterFrame,
        Node {
            position_type: PositionType::Absolute,
            left: px(0.0),
            top: px(0.0),
            width: percent(100.0),
            height: percent(100.0),
            border: UiRect::all(px(7.0 * UNITY_UI_SCALE)),
            ..default()
        },
        BorderColor::all(Color::srgb_u8(38, 85, 155)),
        Pickable::IGNORE,
    ));
}

fn compose_dialogue_frame(original: &[u8]) -> Vec<u8> {
    let mut pixels = vec![0; 1801 * 312 * 4];
    // The outer outline is separate UI geometry, not texture pixels that can
    // scale differently along X/Y. Keep the original translucent paper beneath
    // it; the continuous inner ornament and inset knots remain unchanged.
    let paper = (150 * 1801 + 100) * 4;
    for y in 0..312 {
        for x in 0..1801 {
            let to = (y * 1801 + x) * 4;
            pixels[to..to + 4].copy_from_slice(&original[paper..paper + 4]);
        }
    }
    for (source, destination) in dialogue_frame_slices() {
        let paper = source.width() == 1.0;
        for y in destination.min.y as usize..destination.max.y as usize {
            for x in destination.min.x as usize..destination.max.x as usize {
                let sx = source.min.x as usize + if paper { 0 } else { x - destination.min.x as usize };
                let sy = source.min.y as usize + if paper { 0 } else { y - destination.min.y as usize };
                let from = (sy * 1801 + sx) * 4;
                let to = (y * 1801 + x) * 4;
                pixels[to..to + 4].copy_from_slice(&original[from..from + 4]);
            }
        }
    }
    draw_dialogue_horizontal_joins(&mut pixels);
    draw_dialogue_vertical_joins(&mut pixels);
    pixels
}

fn draw_dialogue_horizontal_joins(pixels: &mut [u8]) {
    // A single antialiased vector fill joins the long rule to each hook along
    // its tangent. It narrows from 4px to 3.5px, with its rounded end buried in
    // the original ink, instead of exposing a rectangular cap on the hook.
    let mut mask = Pixmap::new(1801, 312).expect("dialogue join mask dimensions");
    let mut paint = Paint::default();
    paint.set_color_rgba8(255, 255, 255, 255);
    // Rasterize one quadrant, then mirror its coverage exactly. Independently
    // rasterizing reflected paths gives subtly different AA at the small caps.
    let mut path = PathBuilder::new();
    path.move_to(900.0, 278.0);
    path.line_to(1664.0, 278.0);
    path.cubic_to(1677.0, 278.0, 1682.0, 278.0, 1688.5, 286.0);
    path.line_to(1685.5, 288.0);
    path.cubic_to(1680.0, 282.0, 1677.0, 282.0, 1664.0, 282.0);
    path.line_to(900.0, 282.0);
    path.close();
    mask.fill_path(&path.finish().unwrap(), &paint, FillRule::Winding, Transform::identity(), None);
    let cap = PathBuilder::from_circle(1687.0, 287.0, 1.75).unwrap();
    mask.fill_path(&cap, &paint, FillRule::Winding, Transform::identity(), None);
    blend_mirrored_dialogue_ink(pixels, &mask, true);
}

fn draw_dialogue_vertical_joins(pixels: &mut [u8]) {
    let mut mask = Pixmap::new(1801, 312).expect("dialogue side join mask dimensions");
    let mut paint = Paint::default();
    paint.set_color_rgba8(255, 255, 255, 255);
    let [x, top, width, height] = DIALOGUE_SIDE_RULES[0];
    // Follow the top hook's down/right tangent, then gently return to the old
    // vertical line position. The middle stays outside the inset knot's ink.
    let mut path = PathBuilder::new();
    path.move_to(23.8, 114.3);
    path.cubic_to(30.0, 120.0, x, 121.0, x, top);
    path.line_to(x, top + height * 0.5);
    path.line_to(x + width, top + height * 0.5);
    path.line_to(x + width, top);
    path.cubic_to(x + width, 122.0, 36.0, 119.0, 26.2, 111.7);
    path.close();
    mask.fill_path(&path.finish().unwrap(), &paint, FillRule::Winding, Transform::identity(), None);
    let cap = PathBuilder::from_circle(25.0, 113.0, 1.75).unwrap();
    mask.fill_path(&cap, &paint, FillRule::Winding, Transform::identity(), None);
    blend_mirrored_dialogue_ink(pixels, &mask, false);
}

fn blend_mirrored_dialogue_ink(pixels: &mut [u8], mask: &Pixmap, bottom_right: bool) {
    // Source-over only the blue ink coverage, not a second translucent paper
    // layer. The cached result stays one image, avoiding UI-quad seam filtering.
    for (index, dst) in pixels.chunks_exact_mut(4).enumerate() {
        let x = index % 1801;
        let y = index / 1801;
        let (mx, my) = if bottom_right {
            (x.max(1800 - x), y.max(311 - y))
        } else {
            (x.min(1800 - x), y.min(311 - y))
        };
        let a = mask.data()[(my * 1801 + mx) * 4 + 3];
        if a == 0 { continue; }
        let coverage = a as f32 / 255.0;
        let old_alpha = dst[3] as f32 / 255.0;
        let alpha = coverage + old_alpha * (1.0 - coverage);
        for (channel, blue) in [38.0, 85.0, 155.0].into_iter().enumerate() {
            dst[channel] = ((blue * coverage + dst[channel] as f32 * old_alpha * (1.0 - coverage)) / alpha).round() as u8;
        }
        dst[3] = (alpha * 255.0).round() as u8;
    }
}

fn sync_dialogue_frame_texture(
    assets: Res<AssetServer>, mut images: ResMut<Assets<Image>>,
    mut cache: ResMut<DialogueFrameTexture>,
    mut frames: Query<&mut ImageNode, With<DialogueFrameArtwork>>,
) {
    if frames.is_empty() { return; }
    if cache.0.is_none() {
        let source = assets.load("assets/ui/A1-linear-alpha.png");
        let Some(original) = images.get(&source) else { return; };
        let Some(data) = original.data.as_ref() else { return; };
        if data.len() != 1801 * 312 * 4 { return; }
        // Composite once in source texels, not as separate fractional UI quads:
        // their filtered edges can expose hairline seams through translucent paper.
        let mut composed = original.clone();
        composed.data = Some(compose_dialogue_frame(data));
        cache.0 = Some(images.add(composed));
    }
    for mut frame in &mut frames {
        if frame.image != *cache.0.as_ref().unwrap() {
            frame.image = cache.0.as_ref().unwrap().clone();
        }
    }
}

// Middle sections only: curved terminals replace the old line segments that
// cut across the hooks. All inner connections now share one cached texture.
const DIALOGUE_SIDE_RULES: [[f32; 4]; 2] = [
    [22.0, 133.0, 4.0, 46.0],
    [1775.0, 133.0, 4.0, 46.0],
];

fn sync_dialogue_ornament_joins(
    session: Res<Session>,
    mut joins: Query<&mut Visibility, Or<(With<DialogueFrameArtwork>, With<DialogueOuterFrame>)>>,
) {
    // Fullscreen narration has no ornamental frame. Normal printer visibility
    // is inherited from its parent, including hidePrinter and the hide-UI action.
    let visibility = if session.printer.eq_ignore_ascii_case("Fullscreen") {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    for mut join in &mut joins { *join = visibility; }
}
#[derive(Component)]
struct SpeakerPanel;

fn sync_speaker_frame_visibility(
    session: Res<Session>,
    mut frames: Query<&mut Visibility, Or<(With<SpeakerPanel>, With<MongolianNameFrame>)>>,
) {
    // Display::None alone can leave a rotated nine-slice with a zero-sized
    // layout and an oversized blue fragment. Suppress rendering explicitly on
    // both the nameplate root and its rotated artwork during unnamed narration.
    let visible = session.printer_visible
        && !session.printer.eq_ignore_ascii_case("Fullscreen")
        && session.speaker.as_deref().is_some_and(|name| !name.trim().is_empty());
    for mut frame in &mut frames {
        *frame = if visible { Visibility::Inherited } else { Visibility::Hidden };
    }
}

#[derive(Component)]
struct MongolianNameFrame;

#[derive(Component)]
struct MongolianToastFrame;

#[derive(Resource, Default)]
struct MongolianNameFrameTexture(Option<Handle<Image>>);

// Unity's source A2 stores its paper opacity in gamma space. Match the
// dialogue's A1-linear-alpha at rendering time, without globally fading the
// frame: opaque blue (38,85,155,255) must remain opaque blue.
fn linearize_name_frame_alpha(data: &mut [u8]) {
    for pixel in data.chunks_exact_mut(4) {
        let alpha = pixel[3] as f32 / 255.0;
        let linear = if alpha <= 0.04045 { alpha / 12.92 }
            else { ((alpha + 0.055) / 1.055).powf(2.4) };
        pixel[3] = (linear * 255.0).round() as u8;
    }
}

fn sync_mongolian_name_frame_texture(
    assets: Res<AssetServer>, mut images: ResMut<Assets<Image>>,
    mut texture: ResMut<MongolianNameFrameTexture>,
    mut frames: Query<(&mut ImageNode, Option<&MongolianToastFrame>),
        Or<(With<MongolianNameFrame>, With<MongolianToastFrame>)>>,
) {
    if frames.is_empty() { return; }
    if texture.0.is_none() {
        let source = assets.load("assets/ui/A2.png");
        let Some(original) = images.get(&source) else { return; };
        let mut corrected = original.clone();
        let Some(data) = corrected.data.as_mut() else { return; };
        linearize_name_frame_alpha(data);
        texture.0 = Some(images.add(corrected));
    }
    let handle = texture.0.as_ref().unwrap();
    for (mut image, toast) in &mut frames {
        if image.image != *handle { image.image = handle.clone(); }
        // Toast artwork owns its fade; nameplate artwork remains opaque.
        if toast.is_none() && image.color != Color::WHITE { image.color = Color::WHITE; }
    }
}
#[derive(Component)]
struct GameControlPanel;
#[derive(Component)]
struct ControlButton;
#[derive(Component)]
struct ConfirmationButton;
#[derive(Component)]
struct InvisibleButton;
#[derive(Component)]
struct DisabledButton;
#[derive(Component)]
struct QuickLoadControl;
#[derive(Component)]
struct PaginationButton {
    enabled: bool,
}
#[derive(Component)]
struct ImageOnlyButton;
#[derive(Component, Clone, Copy)]
struct PressedImageTint(Color);
#[derive(Component)]
struct ButtonPressArmed;
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum SettingsSlider {
    TextSpeed,
    AutoDelay,
    MasterVolume,
    BgmVolume,
    SfxVolume,
    VoiceVolume,
}
#[derive(Component)]
struct SettingsSliderFill(SettingsSlider);
#[derive(Component)]
struct SettingsSliderThumb(SettingsSlider);
#[derive(Resource, Default)]
struct SettingsSliderDrag {
    dirty: bool,
}
#[derive(Component)]
struct SaveLoadSlotButton;
#[derive(Component)]
struct SaveSlotFade {
    opacity: f32,
}
#[derive(Component)]
struct SaveSlotImage;
#[derive(Component)]
struct SaveSlotText;
#[derive(Message, Clone, Copy)]
struct QuickSaveAvailabilityChanged(bool);
#[derive(Message, Clone)]
struct ToastRequest {
    text: String,
    appearance: ToastAppearance,
    duration: f32,
    font_override: Option<&'static str>,
    // The vertical label and stacked, upright entry numbers use separate nodes.
    // Keep the entire Mongolian notice narrow; never fall back to a wide banner.
    mongolian_entry_numbers: Option<String>,
}

impl ToastRequest {
    fn info(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            appearance: ToastAppearance::Info,
            duration: TOAST_DEFAULT_DURATION,
            font_override: None,
            mongolian_entry_numbers: None,
        }
    }

    fn error(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            appearance: ToastAppearance::Error,
            duration: TOAST_DEFAULT_DURATION,
            font_override: None,
            mongolian_entry_numbers: None,
        }
    }

    fn warning(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            appearance: ToastAppearance::Warning,
            duration: TOAST_DEFAULT_DURATION,
            font_override: None,
            mongolian_entry_numbers: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ToastAppearance {
    Info,
    Warning,
    Error,
}
#[derive(Component)]
struct RollbackIndicator(Timer);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ControlToggle {
    Auto,
    Skip,
}
#[derive(Component, Clone, Copy)]
struct ControlImageButton {
    toggle: Option<ControlToggle>,
    active: bool,
}
#[derive(Component)]
pub(crate) struct ModalRoot;
#[derive(Component)]
struct ReferenceStage;
#[derive(Component)]
struct SettingsContentStage;
#[derive(Component)]
struct SettingsDropdownRoot(SettingsDropdown);
#[derive(Component)]
struct PaywallModalRoot;
#[derive(Component, Clone, Copy)]
struct PaywallPriceText(&'static str);
#[derive(Component, Clone, Copy)]
struct PaywallPriceLocale(Locale);
#[derive(Clone, Copy, PartialEq, Eq)]
enum PaywallButtonKind {
    Purchase,
    Dismiss,
}
#[derive(Component, Clone, Copy)]
struct PaywallButtonStyle {
    kind: PaywallButtonKind,
    disables_when_busy: bool,
}
#[derive(Resource, Default)]
struct LastCommandSaveSucceeded(Option<bool>);
#[derive(SystemParam)]
struct SettingsUiQueries<'w, 's> {
    scrollbar: Option<Res<'w, mongolian_tips::ScrollbarDrag>>,
    native_settings_drag: Option<Res<'w, mongolian_settings::SliderDrag>>,
    tips_stage: Query<'w, 's, Entity, With<StandardTipsStage>>,
    tips_detail: Query<'w, 's, Entity, With<TipsDetailRoot>>,
    modal: Query<'w, 's, Entity, With<ModalRoot>>,
    modal_nodes: Query<'w, 's, (Entity, &'static ComputedNode), With<ModalRoot>>,
    settings_stage: Query<'w, 's, Entity, With<SettingsContentStage>>,
    settings_dropdown: Query<'w, 's, (Entity, &'static SettingsDropdownRoot)>,
    touch_buttons: Query<
        'w,
        's,
        (
            Entity,
            &'static UiAction,
            &'static ComputedNode,
            &'static UiGlobalTransform,
            Option<&'static DisabledButton>,
            Option<&'static InheritedVisibility>,
        ),
        With<Button>,
    >,
    parents: Query<'w, 's, &'static ChildOf>,
    primary_window: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    gallery_actions: MessageReader<'w, 's, GalleryActionRequest>,
    controller_actions: MessageReader<'w, 's, controller::ControllerAction>,
    touches: Res<'w, Touches>,
    tips_test: ResMut<'w, TipsTestMode>,
    native_gallery: ResMut<'w, mongolian_gallery::GalleryState>,
    horizontal_drag: Res<'w, TipsHorizontalDragState>,
    iap: ResMut<'w, crate::iap::IapService>,
}
#[derive(Component)]
struct BacklogViewport;
#[derive(Component)]
struct BacklogScrollThumb;
#[derive(Component)]
struct BacklogScrollTrack;
#[derive(Component)]
struct BacklogAutoScroll(u8);
#[derive(Component)]
struct CgGalleryViewport;
#[derive(Component)]
struct BgmGalleryViewport;
#[derive(Component, Clone, Copy)]
struct GalleryItemAction(UiAction);
#[derive(Component, Clone, Copy)]
struct BgmGalleryRow {
    active: bool,
}
#[derive(Component, Clone, Copy)]
struct GalleryScrollContent(GalleryDragTarget);
#[derive(Message, Clone, Copy)]
struct GalleryActionRequest(UiAction);
#[derive(Clone, Copy, PartialEq, Eq)]
enum GalleryDragTarget {
    Cg,
    Bgm,
}
#[derive(Clone, Copy)]
enum GalleryPointer {
    Mouse,
    Touch(u64),
}
#[derive(Resource, Default)]
struct GalleryDragState {
    target: Option<GalleryDragTarget>,
    pointer: Option<GalleryPointer>,
    start_y: f32,
    last_y: f32,
    dragged: bool,
    pending_action: Option<UiAction>,
    velocity_y: f32,
}
#[derive(Component)]
struct TipsListViewport;
#[derive(Component)]
struct StandardTipsStage;
#[derive(Component)]
struct TipsDetailRoot(usize);
#[derive(Component)]
struct TipsDescriptionViewport;
#[derive(Component)]
struct TipsListScrollThumb;
#[derive(Component)]
struct TipsDescriptionScrollThumb;
#[derive(Component)]
struct TipsListItemButton;
#[derive(Component, Clone, Copy)]
struct TipsItemAction(UiAction);
#[derive(Component, Clone, Copy)]
struct TipsScrollContent(TipsDragTarget);
#[derive(Component, Clone, Copy)]
struct TipsScrollbar(TipsDragTarget);
#[derive(Component)]
struct TipsHorizontalViewport;
#[derive(Component)]
struct TipsHorizontalContent;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TipsDragTarget {
    List,
    Description,
}
#[derive(Resource, Default)]
struct TipsDragState {
    target: Option<TipsDragTarget>,
    pointer: Option<GalleryPointer>,
    scrollbar: bool,
    start_y: f32,
    last_y: f32,
    dragged: bool,
    pending_action: Option<UiAction>,
    velocity_y: f32,
}
#[derive(Resource, Default)]
struct TipsHorizontalDragState {
    viewport: Option<Entity>,
    pointer: Option<GalleryPointer>,
    start_x: f32,
    start_y: f32,
    last_x: f32,
    dragged: bool,
    pending_action: Option<UiAction>,
    velocity_x: f32,
    released_drag: bool,
}
#[derive(Component)]
struct ToastRoot {
    elapsed: f32,
    duration: f32,
    foreground: Color,
}
#[derive(Component)]
struct ToastText;
#[derive(Resource, Default)]
struct ToastQueue(VecDeque<ToastRequest>);
#[derive(Component)]
struct LoadingRoot {
    age: f32,
    fade_elapsed: f32,
    min_visible: f32,
    hiding: bool,
    wait_for_title_assets: bool,
}
#[derive(Component)]
struct LoadingSpinner;
#[derive(Component)]
struct SceneTransitionRoot {
    elapsed: f32,
    duration: f32,
}
#[derive(Component)]
struct BgmEntity {
    path: String,
    fade_elapsed: f32,
    fade_duration: f32,
    fading_out: bool,
}
#[derive(Component)]
struct SfxEntity {
    volume: f32,
}
#[derive(Component)]
struct SfxDelay {
    path: String,
    remaining: f32,
    volume: f32,
}

#[derive(Component, Clone)]
struct TitleImageButton {
    // Keep both images strongly referenced for the whole button lifetime.
    // Loading the hover texture only after the pointer enters allowed it to
    // be unloaded again when the pointer left, producing a blank frame while
    // moving rapidly across the toolbar.
    normal: Handle<Image>,
    hover: Handle<Image>,
}

#[derive(Component, Clone, Copy, Debug)]
enum UiAction {
    Pause,
    ToggleDialogue,
    NewGame,
    Continue,
    TitleTestMenu,
    OpenAllTips,
    TestChapter(&'static str),
    TitleSettings,
    TitleCg,
    TitleBgm,
    Exit,
    Advance,
    Choice(usize),
    Auto,
    Skip,
    QuickSave,
    QuickLoad,
    QuickLoadSlot(usize),
    SaveMenu,
    LoadMenu,
    QuickLoadMenu,
    SaveLoadPage(SaveLoadMode, usize),
    Backlog,
    RollbackToHistory(usize),
    OpenTips,
    ToTitle,
    Confirm(ConfirmationAction),
    CancelConfirmation(ConfirmationReturn),
    Save(usize),
    Load(usize),
    CloseModal,
    SettingsTab(SettingsTab),
    ToggleSettingsDropdown(SettingsDropdown),
    SelectLocale(Locale),
    SetFullscreen(bool),
    SetResolution(usize),
    SetQuality(usize),
    SetLive2d(bool),
    SetSkipMode(SkipMode),
    SetFontSize(usize),
    SetControllerGlyphs(crate::save::ControllerGlyphStyle),
    SetControllerConfirm(crate::save::ControllerConfirmMode),
    SetControllerPrompts(bool),
    SetTvSafeZone(crate::save::TvSafeZone),
    ChangeLocale,
    TextSpeed(i8),
    AutoDelay(i8),
    MasterVolume(i8),
    BgmVolume(i8),
    SfxVolume(i8),
    ToggleFullscreen,
    PurchaseProduct(&'static str),
    RestorePurchases,
    DismissPaywall,
    PreviewBgm(usize),
    GalleryTab(GalleryMode),
    NativeGalleryPage(GalleryMode, usize),
    ViewCg(usize),
    TipsPage(usize),
    MongolianTipsScroll(i8),
    ViewTip(usize, usize),
    ExitCredits,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ConfirmationAction {
    ToTitle,
    OverwriteSave { slot: usize, page: usize },
    OpenStoreUrl,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ConfirmationReturn {
    Gameplay,
    SavePage(usize),
    Title,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SaveLoadMode {
    QuickLoad,
    Save,
    Load,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SettingsTab {
    Basic,
    Text,
    Sound,
    Controller,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SettingsDropdown {
    Locale,
    WindowMode,
    Resolution,
    Quality,
    Live2d,
    SkipMode,
    FontSize,
    ControllerGlyphs,
    ControllerConfirm,
    ControllerPrompts,
    TvSafeZone,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GalleryMode {
    Cg,
    Bgm,
}

fn any_game_save_exists(store: &SaveStore) -> bool {
    store.exists("quick")
        || (1..=SAVELOAD_SLOT_COUNT).any(|slot| store.exists(&format!("slot{slot}")))
}

fn load_enters_playing_from(state: AppState) -> bool {
    state == AppState::Title
}

fn title_continue_mode(store: &SaveStore, prefs: &Preferences) -> Option<SaveLoadMode> {
    let quick = store.exists("quick");
    let manual = (1..=SAVELOAD_SLOT_COUNT).any(|slot| store.exists(&format!("slot{slot}")));
    choose_title_continue_mode(quick, manual, prefs.last_save_was_quick)
}

fn choose_title_continue_mode(
    quick_exists: bool,
    manual_exists: bool,
    last_save_was_quick: bool,
) -> Option<SaveLoadMode> {
    if !quick_exists && !manual_exists {
        None
    } else if quick_exists && (last_save_was_quick || !manual_exists) {
        Some(SaveLoadMode::QuickLoad)
    } else {
        Some(SaveLoadMode::Load)
    }
}

pub(crate) fn quick_save_key(index: usize) -> String {
    if index <= 1 {
        "quick".to_string()
    } else {
        format!("quick{index}")
    }
}

/// mn-adv frees quick slot 1 by shifting the existing 18 slots towards
/// the end before writing the new state. Keep the legacy `quick.json` name as
/// slot 1 so saves from earlier Rust builds remain readable.
fn rotate_quick_save(store: &SaveStore, session: &Session) -> Result<(), String> {
    for index in (2..=QUICK_SAVE_SLOT_COUNT).rev() {
        let source = quick_save_key(index - 1);
        let target = quick_save_key(index);
        if store.exists(&source) {
            store.copy(&source, &target)?;
        } else {
            store.delete(&target)?;
        }
    }
    store.save("quick", session)
}

fn smoke_settings_tab() -> SettingsTab {
    match std::env::var("MN_ADV_SETTINGS_TAB").as_deref() {
        Ok("text") => SettingsTab::Text,
        Ok("sound") | Ok("audio") => SettingsTab::Sound,
        Ok("controller") | Ok("gamepad") => SettingsTab::Controller,
        _ => SettingsTab::Basic,
    }
}

#[derive(Clone, Copy)]
struct GameControlSpec {
    action: UiAction,
    normal: &'static str,
    hover: &'static str,
    width: f32,
    toggle: Option<ControlToggle>,
}

// Dialogue.prefab replaces mn-adv's managed text controls with these ten
// image buttons. The original HideButton is disabled; holding Space now uses
// the same temporary fast-forward behaviour as holding Control.
const GAME_CONTROL_ACTIONS: [GameControlSpec; 10] = [
    GameControlSpec {
        action: UiAction::OpenTips,
        normal: "assets/ui/AA1.png",
        hover: "assets/ui/AB1.png",
        width: 108.0,
        toggle: None,
    },
    GameControlSpec {
        action: UiAction::Backlog,
        normal: "assets/ui/AA2.png",
        hover: "assets/ui/AB2.png",
        width: 106.0,
        toggle: None,
    },
    GameControlSpec {
        action: UiAction::Auto,
        normal: "assets/ui/AA3.png",
        hover: "assets/ui/AB3.png",
        width: 105.0,
        toggle: Some(ControlToggle::Auto),
    },
    GameControlSpec {
        action: UiAction::Skip,
        normal: "assets/ui/AA4.png",
        hover: "assets/ui/AB4.png",
        width: 106.0,
        toggle: Some(ControlToggle::Skip),
    },
    GameControlSpec {
        action: UiAction::QuickSave,
        normal: "assets/ui/AA8.png",
        hover: "assets/ui/AB8.png",
        width: 106.0,
        toggle: None,
    },
    GameControlSpec {
        action: UiAction::QuickLoad,
        normal: "assets/ui/AA7.png",
        hover: "assets/ui/AB7.png",
        width: 105.0,
        toggle: None,
    },
    GameControlSpec {
        action: UiAction::SaveMenu,
        normal: "assets/ui/AA6.png",
        hover: "assets/ui/AB6.png",
        width: 106.0,
        toggle: None,
    },
    GameControlSpec {
        action: UiAction::LoadMenu,
        normal: "assets/ui/AA5.png",
        hover: "assets/ui/AB5.png",
        width: 105.0,
        toggle: None,
    },
    GameControlSpec {
        action: UiAction::TitleSettings,
        normal: "assets/ui/AA9.png",
        hover: "assets/ui/AB9.png",
        width: 105.0,
        toggle: None,
    },
    GameControlSpec {
        action: UiAction::ToTitle,
        normal: "assets/ui/AA10.png",
        hover: "assets/ui/AB10.png",
        width: 106.0,
        toggle: None,
    },
];

// Unity PauseUI.prefab uses the same managed labels as ControlPanel.prefab and
// lays these six buttons out vertically in this exact order.
const PAUSE_ACTIONS: [(&str, UiAction); 6] = [
    ("SAVE", UiAction::SaveMenu),
    ("LOAD", UiAction::LoadMenu),
    ("TIPS", UiAction::OpenTips),
    ("LOG", UiAction::Backlog),
    ("SETTINGS", UiAction::TitleSettings),
    ("TITLE", UiAction::ToTitle),
];

fn pause_label(locale: Locale, token: &str) -> &str {
    if locale == Locale::Mongolian {
        return match token {
            "SAVE" => MN_UI_SAVE, "LOAD" => MN_UI_LOAD, "TIPS" => MN_UI_TIPS,
            "LOG" => MN_UI_LOG, "SETTINGS" => MN_UI_SETTINGS, "TITLE" => MN_UI_TO_TITLE,
            _ => token,
        };
    }
    match token {
        "SAVE" => ui(locale, "保存", "セーブ", "SAVE"),
        "LOAD" => ui(locale, "读取", "ロード", "LOAD"),
        "TIPS" => ui(locale, "词条", "用語集", "TIPS"),
        "LOG" => ui(locale, "对话记录", "会話履歴", "LOG"),
        "SETTINGS" => ui(locale, "设置", "設定", "SETTINGS"),
        "TITLE" => ui(locale, "返回标题", "タイトルへ", "TITLE"),
        _ => token,
    }
}
const CONTINUE_KEYS: [KeyCode; 2] = [KeyCode::Enter, KeyCode::NumpadEnter];
const PAUSE_KEYS: [KeyCode; 2] = [KeyCode::Escape, KeyCode::Backspace];
const FAST_FORWARD_KEYS: [KeyCode; 3] =
    [KeyCode::Space, KeyCode::ControlLeft, KeyCode::ControlRight];
const BACKLOG_CAPACITY: usize = 100;
const BACKLOG_SIDE_MARGIN: f32 = 150.0;
const BACKLOG_SCROLLBAR_WIDTH: f32 = 20.0;
const BACKLOG_SCROLLBAR_GAP: f32 = 12.0;
const BACKLOG_TOP_MARGIN: f32 = 50.0;
const BACKLOG_BOTTOM_MARGIN: f32 = 110.0;
const SAVELOAD_ITEMS_PER_PAGE: usize = 9;
const SAVELOAD_NAVIGATION_TOP: f32 = 18.0;
const SAVELOAD_NAVIGATION_HEIGHT: f32 = 96.0;
const SAVELOAD_GRID_TOP: f32 = 123.0;
const SAVELOAD_SLOT_COUNT: usize = 99;
pub(crate) const QUICK_SAVE_SLOT_COUNT: usize = 18;
// Draw the page frame and arrows together on the bottom-anchored reference row.
const SAVELOAD_PAGINATION_BOTTOM: f32 = 166.0;
const SAVELOAD_PAGINATION_ARROW_BOTTOM: f32 = 167.0;
const SAVELOAD_PREVIOUS_LEFT: f32 = 838.0;
const SAVELOAD_PAGE_NUMBER_LEFT: f32 = 905.0;
const SAVELOAD_NEXT_LEFT: f32 = 1032.0;
const SAVELOAD_PAGE_NUMBER_WIDTH: f32 = 111.0;
const SAVELOAD_PAGE_NUMBER_HEIGHT: f32 = 52.0;
const SAVELOAD_PAGE_NUMBER_BORDER: f32 = 3.0;
const SAVELOAD_PAGE_NUMBER_RADIUS: f32 = 12.0;
// Bevy positions the glyph box near the top of the Text node; offset the node
// so the numeral's visual bounds are centered in the page-number frame.
const SAVELOAD_PAGE_NUMBER_TEXT_TOP_OFFSET: f32 = 11.0;
const SAVELOAD_SLOT_LABEL_FONT_SIZE: f32 = 20.0;
const SAVELOAD_SLOT_LABEL_HEIGHT: f32 = 35.0;
const ROLLBACK_CAPACITY: usize = 1024;
// Notification cards share the blue-white dialogue/choice frame.
// Gameplay (and centered paywall modals) use the upper-right anchor. Full-height
// modal menus reserve a lower-right gutter so notifications cannot cover tabs.
const TOAST_RIGHT: f32 = 50.0;
const TOAST_TOP: f32 = 50.0;
const TOAST_WIDTH: f32 = 660.0;
const TOAST_MIN_HEIGHT: f32 = 96.0;
const TOAST_MODAL_BOTTOM: f32 = 96.0;
const TOAST_FADE_TIME: f32 = 0.3;
const TOAST_DEFAULT_DURATION: f32 = 5.0;
const MONGOLIAN_TOAST_COLUMN_HEIGHT: f32 = 100.0;
const LOADING_BACKGROUND: Color = Color::srgb(0.137_254_91, 0.121_568_63, 0.125_490_2);
const LOADING_ICON_SIZE: f32 = 55.0;
const LOADING_ICON_ALPHA: f32 = 0.588_235_3;
const LOADING_ROTATION_SPEED: f32 = 100.0;
const LOADING_FADE_TIME: f32 = 0.3;
const SCENE_TRANSITION_DURATION: f32 = 0.35;

fn reference_stage_node() -> Node {
    Node {
        width: px(GAME_REFERENCE_WIDTH),
        height: px(GAME_REFERENCE_HEIGHT),
        flex_shrink: 0.0,
        ..default()
    }
}

fn title_stage_node(_locale: Locale) -> Node {
    // The PSD illustration contains people: keep the entire authored composition
    // at one uniform scale, with quiet letterboxing outside its 16:9 safe area.
    reference_stage_node()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ChapterProduct {
    product_id: &'static str,
    script: &'static str,
    title_zh: &'static str,
    title_ja: &'static str,
    title_mn: &'static str,
    title_mn_cyrl: &'static str,
    price: &'static str,
}

#[derive(Clone, Copy)]
struct TestJumpEntry {
    script: &'static str,
    title_zh: &'static str,
    title_ja: &'static str,
    title_mn: &'static str,
}

const TEST_JUMP_ENTRIES: [TestJumpEntry; 2] = [
    TestJumpEntry {
        script: "Stage1",
        title_zh: "第一话　话起东风",
        title_ja: "第一話　東風に乗せて",
        title_mn: "ᠨᠢᠭᠡᠳᠦᠭᠡᠷ ᠪᠦᠯᠦᠭ",
    },
    TestJumpEntry {
        script: "stage3",
        title_zh: "第二话　学堂二三事",
        title_ja: "第二話　学堂二三事",
        title_mn: "ᠬᠣᠶᠠᠳᠤᠭᠠᠷ ᠪᠦᠯᠦᠭ",
    },
];

const CHAPTER_PRODUCTS: [ChapterProduct; 1] = [
    ChapterProduct {
        product_id: "full_unlock",
        script: "Stage1",
        title_zh: "Ep1 话起东风",
        title_ja: "Ep1 東風に乗せて",
        title_mn: "Ep1 ᠰᠢᠨᠡᠴᠢᠯᠡᠯ\u{202F}ᠦᠨ ᠰᠠᠯᠬᠢ",
        title_mn_cyrl: "Ep1 Шинэчлэлийн салхи",
        price: "¥480",
    },
];

#[derive(Resource, Default)]
struct Rendered {
    revision: u64,
    background: Option<String>,
    actors: String,
    chapter_title_key: Option<(usize, Locale)>,
    lake_pig_visible: bool,
    chapter_title_leaving: bool,
    camera_from: CameraState,
    camera_current: CameraState,
    camera_target: CameraState,
    camera_elapsed: f32,
    camera_duration: f32,
    camera_revision: u64,
    background_fade: f32,
    background_duration: f32,
    background_transition: String,
    shake_serial: u64,
    shake_elapsed: f32,
    shake_target: Option<ShakeTarget>,
    shake_strength: f32,
    shake_duration: f32,
}

#[derive(Clone, Copy)]
struct ChapterTitleSpec {
    mn_mong: &'static str,
    zh_hans: &'static str,
    ja: &'static str,
    en: (&'static str, &'static str),
    ru: (&'static str, &'static str),
    mn_cyrl: (&'static str, &'static str),
}

const CHAPTER_TITLE_INK_ASSET: &str = "assets/ui/chapter-title-ink.png";
const CHAPTER_TITLE_INK_WIDTH: f32 = 342.0;
const CHAPTER_TITLE_INK_HEIGHT: f32 = 480.0;
const CHAPTER_TITLE_CENTER_X: f32 = 665.0;
const CHAPTER_TITLE_CENTER_Y: f32 = 256.0;

const CHAPTER_TITLE_SPECS: [ChapterTitleSpec; 5] = [
    ChapterTitleSpec {
        mn_mong: "ᠨᠢᠭᠡᠳᠦᠭᠡᠷ ᠪᠦᠯᠦᠭ ᠰᠢᠨᠡᠴᠢᠯᠡᠯ\u{202F}ᠦᠨ ᠰᠠᠯᠬᠢ",
        zh_hans: "第一话·话起东风",
        ja: "第一話・東風に乗せて",
        en: ("CHAPTER I", "A Tale Begins with the East Wind"),
        ru: ("ЭПИЗОД I", "Рассказ начинается с восточного ветра"),
        mn_cyrl: ("НЭГДҮГЭЭР БҮЛЭГ", "Шинэчлэлийн салхи"),
    },
    ChapterTitleSpec {
        mn_mong: "ᠬᠣᠶᠠᠳᠤᠭᠠᠷ ᠪᠦᠯᠦᠭ ᠲᠠᠩᠬᠢᠮ\u{202F}ᠤᠨ ᠡᠳᠦᠷ\u{202F}ᠦᠳ",
        zh_hans: "第二话·学堂二三事",
        ja: "第二話・学堂のひとこま",
        en: ("CHAPTER II", "A Few Tales from School"),
        ru: ("ЭПИЗОД II", "Кое-что об училище"),
        mn_cyrl: ("ХОЁРДУГААР БҮЛЭГ", "Танхимын өдрүүд"),
    },
    ChapterTitleSpec {
        mn_mong: "ᠭᠤᠷᠪᠠᠳᠤᠭᠠᠷ ᠪᠦᠯᠦᠭ ᠲᠡᠮᠡᠦᠯᠦᠯ",
        zh_hans: "第三话·希突猛进",
        ja: "第三話・突き進め！",
        en: ("CHAPTER III", "Xi Rushes Headlong"),
        ru: ("ЭПИЗОД III", "Си рвётся вперёд"),
        mn_cyrl: ("ГУРАВДУГААР БҮЛЭГ", "Тэмүүлэх"),
    },
    ChapterTitleSpec {
        mn_mong: "ᠳᠥᠷᠪᠡᠳᠦᠭᠡᠷ ᠪᠦᠯᠦᠭ ᠴᠡᠴᠡᠷᠯᠢᠭ\u{202F}ᠦᠨ ᠦᠳᠡᠰᠢᠯᠡᠭ",
        zh_hans: "第四话·园游会",
        ja: "第四話・園遊会",
        en: ("CHAPTER IV", "The School Fair"),
        ru: ("ЭПИЗОД IV", "Школьный праздник"),
        mn_cyrl: ("ДӨРӨВДҮГЭЭР БҮЛЭГ", "Цэцэрлэгийн үдэшлэг"),
    },
    ChapterTitleSpec {
        mn_mong: "ᠲᠠᠪᠤᠳᠤᠭᠠᠷ ᠪᠦᠯᠦᠭ ᠮᠣᠷᠢᠨ\u{202F}ᠤ ᠬᠤᠷᠳᠤᠨ ᠰᠠᠯᠬᠢ",
        zh_hans: "第五话·马背上的疾风",
        ja: "第五話・馬上の疾風",
        en: ("CHAPTER V", "A Swift Wind on Horseback"),
        ru: ("ЭПИЗОД V", "Стремительный ветер в седле"),
        mn_cyrl: ("ТАВДУГААР БҮЛЭГ", "Морин уралдаан"),
    },
];

fn rasterize_chapter_title_mongolian(
    source: &str,
    target_font_size: f32,
    min_font_size: f32,
    max_height: f32,
) -> Option<(Image, Vec2)> {
    let (image, size) = rasterize_mongolian_column(source, target_font_size)?;
    if size.y <= max_height {
        return Some((image, size));
    }
    let scaled = (target_font_size * (max_height / size.y.max(1.0))).clamp(min_font_size, target_font_size);
    rasterize_mongolian_column(source, scaled)
}

fn chapter_title_vertical_cjk(spec: ChapterTitleSpec, locale: Locale) -> Option<String> {
    let raw = match locale {
        Locale::Chinese => spec.zh_hans.to_string(),
        Locale::TraditionalChinese => crate::traditional::convert(spec.zh_hans),
        Locale::Japanese => spec.ja.to_string(),
        _ => return None,
    };
    let stacked = raw
        .chars()
        .map(|ch| ch.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    Some(stacked)
}

fn chapter_title_two_line_left(spec: ChapterTitleSpec, locale: Locale) -> Option<(&'static str, &'static str)> {
    match locale {
        Locale::English => Some(spec.en),
        Locale::Russian => Some(spec.ru),
        Locale::MongolianCyrillic => Some(spec.mn_cyrl),
        _ => None,
    }
}

fn spawn_chapter_title_stage_children(
    commands: &mut Commands,
    stage_entity: Entity,
    assets: &AssetServer,
    images: &mut Assets<Image>,
    clock: &chapter_title_fx::ChapterTitleFxClock,
    chapter_idx: usize,
    locale: Locale,
) {
    let spec = CHAPTER_TITLE_SPECS[chapter_idx.min(CHAPTER_TITLE_SPECS.len() - 1)];
    let ink_handle: Handle<Image> = assets.load(CHAPTER_TITLE_INK_ASSET);
    let main_mong = rasterize_chapter_title_mongolian(spec.mn_mong, 76.0, 34.0, 435.0).map(
        |(mut img, size)| {
            let w = img.texture_descriptor.size.width;
            let h = img.texture_descriptor.size.height;
            let source_alpha: Vec<u8> = img
                .data
                .as_ref()
                .map(|d| d.chunks_exact(4).map(|p| p[3]).collect())
                .unwrap_or_default();
            let finished = clock.reduced || clock.age >= 2.55;
            if !finished && let Some(data) = img.data.as_mut() && w > 0 && h > 0 {
                let row_stride = w as usize * 4;
                let h_denom = (h.saturating_sub(1)).max(1) as f32;
                for (y, row) in data.chunks_exact_mut(row_stride).enumerate() {
                    let factor =
                        chapter_title_fx::brush_reveal_alpha(clock.age, y as f32 / h_denom, false);
                    for (x, pixel) in row.chunks_exact_mut(4).enumerate() {
                        pixel[3] = (source_alpha[y * w as usize + x] as f32 * factor)
                            .round()
                            .clamp(0.0, 255.0) as u8;
                    }
                }
            }
            (images.add(img), size, source_alpha, w, h, finished)
        },
    );
    let main_width = main_mong.as_ref().map_or(72.0, |(_, size, ..)| size.x);
    let clearance_right = (CHAPTER_TITLE_CENTER_X - main_width * 0.5 - 16.0).min(592.0);
    let cjk_vertical = chapter_title_vertical_cjk(spec, locale);
    let two_line = chapter_title_two_line_left(spec, locale);
    let font = assets.load(ui_font(locale));
    let main_ink_color = Color::srgb(0.07, 0.07, 0.08);
    let side_title_color = Color::srgb(0.08, 0.08, 0.10);
    let side_sub_color = Color::srgb(0.30, 0.30, 0.34);
    let divider_color = Color::srgb(0.56, 0.56, 0.60);
    let (init_scale, init_ink_alpha) = chapter_title_fx::ink_bloom_state(clock.age, clock.reduced);
    let init_w = CHAPTER_TITLE_INK_WIDTH * init_scale;
    let init_h = CHAPTER_TITLE_INK_HEIGHT * init_scale;
    let brush_settle_y = chapter_title_fx::brush_settle_offset_y(clock.age, clock.reduced);

    commands
        .entity(stage_entity)
        .despawn_children()
        .with_children(|stage| {
            stage.spawn((
                chapter_title_fx::ChapterTitleInkCloud {
                    center_x: CHAPTER_TITLE_CENTER_X,
                    center_y: CHAPTER_TITLE_CENTER_Y,
                    base_width: CHAPTER_TITLE_INK_WIDTH,
                    base_height: CHAPTER_TITLE_INK_HEIGHT,
                },
                ImageNode {
                    image: ink_handle,
                    color: Color::WHITE.with_alpha(init_ink_alpha),
                    ..default()
                },
                Node {
                    position_type: PositionType::Absolute,
                    left: px(CHAPTER_TITLE_CENTER_X - init_w * 0.5),
                    top: px(CHAPTER_TITLE_CENTER_Y - init_h * 0.5),
                    width: px(init_w),
                    height: px(init_h),
                    ..default()
                },
                Pickable::IGNORE,
            ));

            chapter_title_fx::spawn_motes(stage);

            if let Some((handle, size, source_alpha, width, height, finished)) = main_mong {
                let base_left = CHAPTER_TITLE_CENTER_X - size.x * 0.5;
                let base_top = CHAPTER_TITLE_CENTER_Y - size.y * 0.5;
                stage.spawn((
                    chapter_title_fx::ChapterTitleBrushReveal {
                        base_top,
                        base_color: main_ink_color,
                        source_alpha,
                        width,
                        height,
                        last_frame: -1,
                        finished,
                    },
                    ImageNode {
                        image: handle,
                        color: main_ink_color,
                        ..default()
                    },
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(base_left),
                        top: px(base_top + brush_settle_y),
                        width: px(size.x),
                        height: px(size.y),
                        ..default()
                    },
                    Pickable::IGNORE,
                ));
            }

            if let Some(stacked) = cjk_vertical {
                let col_width = 44.0;
                let (ease, alpha) =
                    chapter_title_fx::left_element_state(clock.age, 1.35, 1.25, clock.reduced);
                stage
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(clearance_right - col_width),
                            top: px(CHAPTER_TITLE_CENTER_Y - 200.0),
                            width: px(col_width),
                            height: px(400.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|col| {
                        col.spawn((
                            chapter_title_fx::ChapterTitleSideReveal {
                                base_left: 0.0,
                                base_top: 0.0,
                                shift_x: 0.0,
                                shift_y: -10.0,
                                delay: 1.35,
                                duration: 1.25,
                                base_color: side_title_color,
                            },
                            Text::new(stacked),
                            TextFont {
                                font: font.clone(),
                                font_size: 19.0,
                                ..default()
                            },
                            TextColor(side_title_color.with_alpha(alpha)),
                            TextLayout::new_with_justify(Justify::Center),
                            Node {
                                position_type: PositionType::Relative,
                                left: px(0.0),
                                top: px(-10.0 * (1.0 - ease)),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ));
                    });
            } else if let Some((ordinal, title)) = two_line {
                let box_left = 48.0;
                let box_right = (CHAPTER_TITLE_CENTER_X - main_width * 0.5 - 24.0).min(526.0);
                let (ord_ease, ord_alpha) =
                    chapter_title_fx::left_element_state(clock.age, 1.30, 0.95, clock.reduced);
                let (div_ease, div_alpha) =
                    chapter_title_fx::left_element_state(clock.age, 1.55, 0.80, clock.reduced);
                let (tit_ease, tit_alpha) =
                    chapter_title_fx::left_element_state(clock.age, 1.75, 1.05, clock.reduced);
                stage
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(box_left),
                            top: px(CHAPTER_TITLE_CENTER_Y - 150.0),
                            width: px((box_right - box_left).max(200.0)),
                            height: px(300.0),
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::FlexEnd,
                            row_gap: px(10.0),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|col| {
                        col.spawn((
                            chapter_title_fx::ChapterTitleSideReveal {
                                base_left: 0.0,
                                base_top: 0.0,
                                shift_x: -12.0,
                                shift_y: 0.0,
                                delay: 1.30,
                                duration: 0.95,
                                base_color: side_sub_color,
                            },
                            Text::new(ordinal),
                            TextFont {
                                font: font.clone(),
                                font_size: 14.0,
                                ..default()
                            },
                            TextColor(side_sub_color.with_alpha(ord_alpha)),
                            TextLayout::new_with_justify(Justify::Right),
                            Node {
                                position_type: PositionType::Relative,
                                left: px(-12.0 * (1.0 - ord_ease)),
                                top: px(0.0),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ));
                        col.spawn((
                            chapter_title_fx::ChapterTitleDividerReveal {
                                full_width: 48.0,
                                delay: 1.55,
                                duration: 0.80,
                                base_color: divider_color,
                            },
                            Node {
                                width: px(48.0 * div_ease),
                                height: px(1.5),
                                ..default()
                            },
                            BackgroundColor(divider_color.with_alpha(div_alpha)),
                            Pickable::IGNORE,
                        ));
                        col.spawn((
                            chapter_title_fx::ChapterTitleSideReveal {
                                base_left: 0.0,
                                base_top: 0.0,
                                shift_x: -14.0,
                                shift_y: 0.0,
                                delay: 1.75,
                                duration: 1.05,
                                base_color: side_title_color,
                            },
                            Text::new(title),
                            TextFont {
                                font: font.clone(),
                                font_size: 24.0,
                                ..default()
                            },
                            TextColor(side_title_color.with_alpha(tit_alpha)),
                            TextLayout::new_with_justify(Justify::Right),
                            Node {
                                position_type: PositionType::Relative,
                                left: px(-14.0 * (1.0 - tit_ease)),
                                top: px(0.0),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ));
                    });
            }
        });
}
#[derive(Resource)]
struct AutoTimer(Timer);

#[derive(Resource, Default)]
struct HeldSkip {
    restore: Option<bool>,
}

#[derive(Resource, Default)]
struct RollbackHistory {
    snapshots: VecDeque<Session>,
}

#[derive(Resource, Default)]
struct TitleFrames(Vec<Handle<Image>>);

#[derive(Resource, Default)]
pub(crate) struct TextReveal {
    revision: u64,
    font_size_index: usize,
    mongolian_capacity: usize,
    full_source: String,
    source: String,
    pages: Vec<String>,
    page: usize,
    visible: usize,
}

#[derive(Resource, Default)]
struct MongolianRasterState {
    key: String,
    images: Vec<Handle<Image>>,
}

#[derive(SystemParam)]
struct MongolianRasterAssets<'w> {
    images: ResMut<'w, Assets<Image>>,
    state: ResMut<'w, MongolianRasterState>,
}

#[derive(Resource, Default)]
struct TipsTestMode(bool);

impl TextReveal {
    fn reflow_mongolian_pages(&mut self, pages: Vec<String>) {
        // Within a page columns are joined by one newline. Count that same
        // separator across page breaks to preserve the typewriter cursor.
        let mut cursor = self.pages.iter().take(self.page)
            .map(|page| page.chars().count() + 1).sum::<usize>() + self.visible;
        self.pages = pages;
        for (index, page) in self.pages.iter().enumerate() {
            let len = page.chars().count();
            if cursor <= len || index + 1 == self.pages.len() {
                self.page = index;
                self.source.clone_from(page);
                self.visible = cursor.min(len);
                return;
            }
            cursor -= len + 1;
        }
    }

    fn total(&self) -> usize {
        self.source.chars().count()
    }
    pub(crate) fn complete(&self) -> bool {
        self.visible >= self.total()
    }
    fn next_page(&mut self) -> bool {
        if self.page + 1 >= self.pages.len() {
            return false;
        }
        self.page += 1;
        self.source = self.pages[self.page].clone();
        self.visible = 0;
        true
    }
}

const LOCALE_FONT_PATHS: [&str; 7] = [FONT, JAPANESE_FONT, CYRILLIC_FONT,
    MONGOLIAN_UNICODE_FONT, MONGOLIAN_DIALOGUE_FONT, MONGOLIAN_TIPS_FONT, crate::russian::MIXED_FONT];

/// Retain strong font handles while switching UI trees. Bevy 0.18 frees a
/// removed font's glyph atlases before every old TextShadow layout has been
/// replaced, which can panic in extract_text_shadows on a language change.
#[derive(Resource)]
struct ResidentLocaleFonts {
    _handles: Vec<Handle<Font>>,
}

fn retain_locale_fonts(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(ResidentLocaleFonts {
        _handles: LOCALE_FONT_PATHS.into_iter().map(|path| assets.load(path)).collect(),
    });
}

// A browser zoom/DPR change can leave winit's cursor event scaling stale.
// UI focus uses physical Window coordinates, so normalize the captured DOM
// position before Bevy hit-tests buttons (not just custom slider/scroll rails).
#[cfg(target_arch = "wasm32")]
fn sync_browser_ui_cursor(mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    let Ok(mut window)=windows.single_mut() else {return;};
    let point=mongolian_tips::browser_pointer(&window);
    if window.physical_cursor_position()!=point {
        window.set_physical_cursor_position(point.map(|point| point.as_dvec2()));
    }
}

pub struct GameUiPlugin;
impl Plugin for GameUiPlugin {
    fn build(&self, app: &mut App) {
        title_effects::install(app);
        credits::install(app);
        controller::install(app);
        mongolian_tips::install(app);
        mongolian_settings::install(app);
        mongolian_gallery::install(app);
        mongolian_confirmation::install(app);
        mongolian_backlog::install(app);
        #[cfg(target_arch = "wasm32")]
        app.add_systems(PreUpdate, sync_browser_ui_cursor
            .after(bevy::input::InputSystems)
            .before(bevy::ui::UiSystems::Focus));
        #[cfg(any())]
        app.add_systems(PostUpdate, configure_eval_mongolian_font_smoothing);
        app.init_resource::<Rendered>()
            .init_resource::<chapter_title_fx::ChapterTitleFxClock>()
            .init_resource::<TitleFrames>()
            .init_resource::<TextReveal>()
            .init_resource::<MongolianRasterState>()
            .init_resource::<MongolianNameFrameTexture>()
            .add_systems(Update, sync_speaker_frame_visibility.after(sync_text))
            .init_resource::<DialogueFrameTexture>()
            .add_systems(Update, sync_dialogue_frame_texture.after(sync_text))
            .add_systems(Update, sync_mongolian_name_frame_texture.after(fit_reviewed_japanese_speaker_names))
            .init_resource::<TipsTestMode>()
            .init_resource::<HeldSkip>()
            .init_resource::<RollbackHistory>()
            .init_resource::<SettingsSliderDrag>()
            .init_resource::<GalleryDragState>()
            .init_resource::<TipsDragState>()
            .init_resource::<TipsHorizontalDragState>()
            .init_resource::<ToastQueue>()
            .init_resource::<crate::iap::IapService>()
            .init_resource::<LastCommandSaveSucceeded>()
            .add_systems(Startup, retain_locale_fonts)
            .add_message::<QuickSaveAvailabilityChanged>()
            .add_message::<GalleryActionRequest>()
            .add_message::<ToastRequest>()
            .insert_resource(AutoTimer(Timer::from_seconds(2.2, TimerMode::Repeating)))
            .add_systems(OnEnter(AppState::Title), spawn_title)
            .add_systems(
                OnExit(AppState::Title),
                (
                    despawn_marked::<TitleRoot>,
                    stop_title_audio,
                    stop_bgm_audio,
                    despawn_marked::<LoadingRoot>,
                    despawn_marked::<SceneTransitionRoot>,
                    clear_title_frames,
                ),
            )
            .add_systems(OnEnter(AppState::Playing), spawn_game)
            .add_systems(
                OnExit(AppState::Playing),
                (
                    despawn_marked::<GameRoot>,
                    stop_bgm_audio,
                    despawn_marked::<SfxEntity>,
                    despawn_marked::<SfxDelay>,
                    despawn_marked::<RollbackIndicator>,
                    despawn_marked::<LoadingRoot>,
                    despawn_marked::<SceneTransitionRoot>,
                    |mut last_save: ResMut<LastCommandSaveSucceeded>| {
                        last_save.0 = None;
                    },
                ),
            )
            .add_systems(
                Update,
                (
                    button_visuals,
                    paywall_button_visuals,
                    vertical_choice_frame_visuals,
                    pressed_image_button_visuals,
                    update_tips_drag,
                    update_tips_horizontal_drag,
                    handle_actions,
                    keyboard_input,
                )
                    .chain(),
            )
            .add_systems(Update, update_backlog_scroll)
            .add_systems(PostUpdate, (localize_traditional_text, localize_traditional_image_labels).chain().before(bevy::ui::UiSystems::Prepare))
            .add_systems(PostUpdate, localize_cyrillic_image_labels.before(bevy::ui::UiSystems::Prepare))
            .add_systems(PostUpdate, localize_english_image_labels.before(bevy::ui::UiSystems::Prepare))
            .add_systems(Update, update_cg_gallery_scroll)
            .add_systems(Update, update_bgm_gallery_scroll)
            .add_systems(Update, update_gallery_drag)
            .add_systems(Update, update_tips_scroll.after(update_tips_drag))
            .add_systems(Update, tips_list_item_visuals)
            .add_systems(Update, apply_save_availability)
            .add_systems(Update, poll_iap_outcomes.after(handle_actions))
            .add_systems(Update, sync_paywall_runtime_state.after(handle_actions))
            .add_systems(Update, (show_toasts, position_toasts, animate_toasts).chain())
            .add_systems(
                Update,
                (
                    animate_loading_overlay,
                    rotate_loading_spinner,
                    animate_scene_transition,
                ),
            )
            .add_systems(Update, animate_save_slot_opacity)
            .add_systems(Update, update_settings_sliders)
            .add_systems(Update, gameplay_wheel_input)
            .add_systems(Update, animate_rollback_indicator)
            .add_systems(Update, animate_title.run_if(in_state(AppState::Title)))
            .add_systems(Update, (apply_preferences, sync_ui_scale).chain())
            .add_systems(
                Update,
                sync_iap_gate
                    .after(sync_command_save)
                    .in_set(GamePresentation)
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(
                Update,
                (
                    sync_dialogue_writing_mode,
                    sync_letter_columns,
                    (sync_visuals, sync_lake_pig, sync_lantern_tag, sync_pig_escape_caption).chain(),
                    sync_text,
                    sync_dialogue_ornament_joins,
                    fit_reviewed_japanese_speaker_names,
                    animate_text,
                    sync_completed_dialogue_text,
                    sync_control_states,
                    sync_audio,
                    start_delayed_sfx,
                    animate_audio_fades,
                    sync_command_save,
                    tick_runtime,
                    animate_scene,
                    chapter_title_fx::animate_chapter_title,
                    auto_advance,
                    sync_achievements,
                    sync_gallery_unlocks,
                    sync_tip_notifications,
                )
                    .chain()
                    .in_set(GamePresentation)
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

fn despawn_marked<T: Component>(mut commands: Commands, q: Query<Entity, With<T>>) {
    for e in &q {
        commands.entity(e).despawn();
    }
}

fn clear_title_frames(mut frames: ResMut<TitleFrames>) {
    frames.0.clear();
}

fn stop_title_audio(mut commands: Commands, audio: Query<Entity, With<TitleAudio>>) {
    for entity in &audio {
        commands.entity(entity).despawn();
    }
    #[cfg(target_arch = "wasm32")]
    stop_web_title_audio();
}

fn stop_bgm_audio(mut commands: Commands, bgm: Query<Entity, With<BgmEntity>>) {
    for entity in &bgm {
        commands.entity(entity).despawn();
    }
    #[cfg(target_arch = "wasm32")]
    stop_web_bgm();
}

fn spawn_title(
    mut commands: Commands,
    assets: Res<AssetServer>,
    store: Res<SaveStore>,
    library: Res<GameLibrary>,
    mut tips_test: ResMut<TipsTestMode>,
    steam: Option<Res<crate::build_mode::SteamStatus>>,
) {
    tips_test.0 = false;
    let mut prefs = store.load_preferences();
    if let Ok(locale) = std::env::var("MN_ADV_SMOKE_LOCALE") {
        prefs.locale = match locale.as_str() {
            "zh-Hant" | "zh-TW" | "traditional-chinese" => Locale::TraditionalChinese,
            "ja" | "jp" | "japanese" => Locale::Japanese,
            "en" | "en-US" | "en-GB" | "english" => Locale::English,
            "ru" | "ru-RU" | "russian" => Locale::Russian,
            "mn-Mong" | "mongolian" | "traditional-mongolian" => Locale::Mongolian,
            "mn" | "mn-Cyrl" | "mongolian-cyrillic" | "cyrillic-mongolian" => {
                Locale::MongolianCyrillic
            }
            _ => Locale::Chinese,
        };
    }
    let session = Session::new(prefs.locale, "Stage1");
    commands.insert_resource(session.clone());
    commands.insert_resource(prefs.clone());
    spawn_title_audio(&mut commands, &assets, &prefs);
    spawn_title_content(&mut commands, &assets, &prefs, &store);
    if let Some(steam) = steam {
        let label: Option<String> = match (steam.initialized, steam.read_only, prefs.locale) {
            (true, false, _) => None,
            (true, true, _) => Some("Steam · READ-ONLY TEST".to_string()),
            (false, _, Locale::Japanese) => Some("Steam 未接続 · ローカル保存".to_string()),
            (false, _, Locale::Chinese) => Some("Steam 未连接 · 本地存档".to_string()),
            (false, _, Locale::TraditionalChinese) => Some("Steam 未連線 · 本機存檔".to_string()),
            (false, _, Locale::English) => Some(crate::english::ui("Steam 未连接 · 本地存档").to_string()),
            (false, _, Locale::Russian) => Some(crate::russian::ui("Steam 未连接 · 本地存档").to_string()),
            (false, _, Locale::MongolianCyrillic) => Some("Steam · Офлайн".to_string()),
            (false, _, Locale::Mongolian) => Some("Steam · OFFLINE".to_string()),
        };
        if let Some(label) = label {
            commands.spawn((
                Text::new(label),
                TextFont { font: assets.load(ui_font(prefs.locale)), font_size: 14.0, ..default() },
                TextColor(Color::srgba(0.95, 0.86, 0.66, 0.9)),
                Node { position_type: PositionType::Absolute, left: px(28), bottom: px(22), padding: UiRect::axes(px(8),px(4)), ..default() },
                BackgroundColor(Color::srgba(0.08, 0.065, 0.04, 0.75)), GlobalZIndex(20),
                DespawnOnExit(AppState::Title), Pickable::IGNORE,
            ));
        }
    }
    if std::env::var_os("MN_ADV_SKIP_LOADING").is_none() {
        let preview = std::env::var_os("MN_ADV_OPEN_LOADING").is_some();
        spawn_loading_overlay(
            &mut commands,
            &assets,
            if preview { 10.0 } else { LOADING_FADE_TIME },
            !preview,
        );
    }
    if std::env::var_os("MN_ADV_OPEN_SCENE_TRANSITION").is_some() {
        spawn_scene_transition(&mut commands, 10.0);
    }
    if std::env::var_os("MN_ADV_OPEN_SETTINGS").is_some() {
        spawn_title_settings(
            &mut commands,
            &assets,
            &session,
            &prefs,
            smoke_settings_tab(),
        );
    }
    if std::env::var_os("MN_ADV_OPEN_CONFIRMATION").is_some() {
        spawn_confirmation(
            &mut commands,
            &assets,
            prefs.locale,
            ConfirmationAction::ToTitle,
            ConfirmationReturn::Gameplay,
        );
    }
    if crate::build_mode::test_menu_enabled()
        && std::env::var_os("MN_ADV_OPEN_TEST_MENU").is_some() {
        spawn_test_menu(&mut commands, &assets, prefs.locale, &library);
    }
    if std::env::var_os("MN_ADV_OPEN_TIPS").is_some() {
        let mut preview = session.clone();
        for tip in library.tips(preview.locale) {
            preview.unlocked.insert(format!("Tips/{}", tip.id));
        }
        if let Some(index) = std::env::var("MN_ADV_TIP_INDEX")
            .ok()
            .and_then(|value| value.parse::<usize>().ok())
        {
            spawn_tip_detail(
                &mut commands,
                &assets,
                &library,
                &preview,
                index.saturating_sub(1),
                0,
            );
        } else {
            spawn_tips_gallery(&mut commands, &assets, &library, &preview, 0);
        }
    }
    if std::env::var_os("MN_ADV_OPEN_BGM").is_some() {
        let mut preview = session;
        for (id, _) in &library.audio_tracks {
            preview.unlocked.insert(format!("BGM/{id}"));
        }
        spawn_bgm_gallery(&mut commands, &assets, &library, &preview, None, 0);
    }
    if std::env::var_os("MN_ADV_OPEN_CG").is_some() {
        let mut preview = Session::new(prefs.locale, "Stage1");
        for (id, _, _) in sorted_cg_entries(&library) {
            if let Some(name) = id.rsplit('/').next() {
                preview.unlocked.insert(format!("CG/{name}"));
            }
        }
        spawn_cg_gallery(&mut commands, &assets, &library, &preview, 0);
    }
    if std::env::var_os("MN_ADV_OPEN_CONTINUE").is_some()
        && let Some(mode) = title_continue_mode(&store, &prefs)
    {
        spawn_slots(&mut commands, &assets, mode, 0, &store, prefs.locale);
    }
    if std::env::var_os("MN_ADV_START_CREDITS").is_some() {
        commands.queue(|world: &mut World| {
            world.resource_mut::<NextState<AppState>>().set(AppState::Credits);
        });
    }
    if std::env::var_os("MN_ADV_OPEN_TOAST").is_some() {
        spawn_toast(
            &mut commands,
            &assets,
            prefs.locale,
            ToastRequest::info(ui(
                prefs.locale,
                "快速保存完成",
                "クイックセーブしました",
                "ᠲᠦᠷᠭᠡᠨ ᠬᠠᠳᠠᠭᠠᠯᠠᠪᠠ",
            )),
        );
    }
}

fn spawn_title_audio(commands: &mut Commands, assets: &AssetServer, prefs: &Preferences) {
    #[cfg(target_arch = "wasm32")]
    {
        let _ = assets;
        play_web_title_audio(prefs.master_volume * prefs.bgm_volume);
        commands.spawn(TitleAudio);
    }
    #[cfg(not(target_arch = "wasm32"))]
    commands.spawn((
        TitleAudio,
        AudioPlayer::new(assets.load(TITLE_THEME)),
        PlaybackSettings {
            volume: Volume::Linear(prefs.master_volume * prefs.bgm_volume),
            ..PlaybackSettings::LOOP
        },
    ));
}

#[cfg(target_arch = "wasm32")]
fn web_title_audio() -> Option<web_sys::HtmlAudioElement> {
    web_audio("title-theme")
}

#[cfg(target_arch = "wasm32")]
fn web_audio(id: &str) -> Option<web_sys::HtmlAudioElement> {
    web_sys::window()?
        .document()?
        .get_element_by_id(id)?
        .dyn_into()
        .ok()
}

#[cfg(target_arch = "wasm32")]
fn play_web_title_audio(volume: f32) {
    let Some(audio) = web_title_audio() else {
        return;
    };
    audio.set_volume(volume.clamp(0.0, 1.0) as f64);
    audio.set_loop(true);
    let _ = audio.set_attribute("data-active", "true");
    let _ = audio.play();
}

#[cfg(target_arch = "wasm32")]
fn stop_web_title_audio() {
    let Some(audio) = web_title_audio() else {
        return;
    };
    let _ = audio.set_attribute("data-active", "false");
    let _ = audio.pause();
    audio.set_current_time(0.0);
}

#[cfg(target_arch = "wasm32")]
fn play_web_bgm(path: &str, volume: f32) {
    let Some(audio) = web_audio("game-bgm") else {
        return;
    };
    if audio.get_attribute("data-path").as_deref() != Some(path) {
        let _ = audio.pause();
        audio.set_src(path);
        audio.load();
        let _ = audio.set_attribute("data-path", path);
    }
    audio.set_volume(volume.clamp(0.0, 1.0) as f64);
    audio.set_loop(true);
    let _ = audio.set_attribute("data-active", "true");
    let _ = audio.play();
}

#[cfg(target_arch = "wasm32")]
fn stop_web_bgm() {
    let Some(audio) = web_audio("game-bgm") else {
        return;
    };
    let _ = audio.set_attribute("data-active", "false");
    let _ = audio.pause();
    audio.set_current_time(0.0);
}

fn show_toasts(
    mut commands: Commands,
    assets: Res<AssetServer>,
    session: Option<Res<Session>>,
    mut requests: MessageReader<ToastRequest>,
    existing: Query<Entity, With<ToastRoot>>,
    mut queue: ResMut<ToastQueue>,
) {
    queue.0.extend(requests.read().cloned());
    if !existing.is_empty() {
        return;
    }
    let Some(request) = queue.0.pop_front() else {
        return;
    };
    let locale = session
        .as_deref()
        .map(|session| session.locale)
        .unwrap_or(Locale::Chinese);
    spawn_toast(&mut commands, &assets, locale, request);
}

fn spawn_toast(
    commands: &mut Commands,
    assets: &AssetServer,
    locale: Locale,
    request: ToastRequest,
) {
    if request.mongolian_entry_numbers.is_some() {
        spawn_mongolian_glossary_toast(commands, assets, request);
        return;
    }
    if locale == Locale::Mongolian && (is_legacy_pua_text(&request.text)
        || request.text.chars().any(|ch| ('\u{1820}'..='\u{18af}').contains(&ch))) {
        spawn_mongolian_toast(commands, assets, request);
        return;
    }
    let font = request.font_override.unwrap_or(ui_font(locale));
    let runs = toast_font_runs(&request.text, font);
    let foreground = match request.appearance {
        ToastAppearance::Info => Color::srgb(0.16, 0.32, 0.57),
        ToastAppearance::Warning => Color::srgb(0.53, 0.33, 0.10),
        ToastAppearance::Error => Color::srgb(0.65, 0.15, 0.16),
    };
    let mut frame = choice_frame_image(assets);
    frame.color = Color::WHITE.with_alpha(0.0);
    commands
        .spawn((
            ToastRoot {
                elapsed: 0.0,
                duration: request.duration.max(TOAST_FADE_TIME * 2.0),
                foreground,
            },
            Node {
                position_type: PositionType::Absolute,
                right: px(TOAST_RIGHT * UNITY_UI_SCALE),
                top: px(TOAST_TOP * UNITY_UI_SCALE),
                width: px(TOAST_WIDTH * UNITY_UI_SCALE),
                max_width: percent(90.0),
                min_height: px(TOAST_MIN_HEIGHT * UNITY_UI_SCALE),
                padding: UiRect::axes(px(38.0 * UNITY_UI_SCALE), px(26.0 * UNITY_UI_SCALE)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            frame,
            GlobalZIndex(100),
            Pickable::IGNORE,
        ))
        .with_children(|frame| { frame.spawn((
            ToastText,
            Text::new(""),
            TextFont {
                font: assets.load(font),
                font_size: 26.0 * UNITY_UI_SCALE,
                ..default()
            },
            Node { width: percent(100.0), min_width: px(0.0), ..default() },
            TextColor(foreground.with_alpha(0.0)),
            TextLayout::new_with_justify(Justify::Center),
            Pickable::IGNORE,
        )).with_children(|text| {
            for (content, font) in runs {
                text.spawn((ToastText, TextSpan::new(content), TextColor(foreground.with_alpha(0.0)), TextFont {
                    font: assets.load(font), font_size: 26.0 * UNITY_UI_SCALE, ..default()
                }));
            }
        }); });
}

fn spawn_mongolian_toast(commands: &mut Commands, assets: &AssetServer, request: ToastRequest) {
    let (font, bytes) = match request.font_override {
        Some(MONGOLIAN_TIPS_FONT) => (MONGOLIAN_TIPS_FONT, MONGOLIAN_TIPS_FONT_BYTES()),
        _ if is_legacy_pua_text(&request.text) => (MONGOLIAN_DIALOGUE_FONT, MONGOLIAN_DIALOGUE_FONT_BYTES()),
        _ => (MONGOLIAN_UNICODE_FONT, MONGOLIAN_UI_FONT_BYTES()),
    };
    let foreground = match request.appearance {
        ToastAppearance::Info => Color::srgb(0.16, 0.32, 0.57),
        ToastAppearance::Warning => Color::srgb(0.53, 0.33, 0.10),
        ToastAppearance::Error => Color::srgb(0.65, 0.15, 0.16),
    };
    let height = 154.0;
    let width = mongolian_column_usable_height(height);
    let column_width = 28.0;
    let font_size = 22.0;
    let columns = mongolian_columns_by_width_for_font(&request.text, font_size, width, usize::MAX, bytes);
    let mut image = choice_frame_image(assets);
    image.color = Color::WHITE.with_alpha(0.0);
    commands.spawn((
        ToastRoot { elapsed: 0.0, duration: request.duration.max(TOAST_FADE_TIME * 2.0), foreground },
        image, GlobalZIndex(100), Pickable::IGNORE,
        Node { position_type: PositionType::Absolute,
            right: px(TOAST_RIGHT * UNITY_UI_SCALE), top: px(TOAST_TOP * UNITY_UI_SCALE),
            min_width: px(112.0), max_width: percent(90.0),
            padding: UiRect::all(px(22.0)), column_gap: px(4.0),
            align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() },
    )).with_children(|card| {
        for column in columns {
            let ink = mongolian_text_ink_metrics(&column, font_size, bytes).expect("bundled Mongolian toast font");
            let fitted = font_size * (width / ink.ink_max_px.max(1.0)).min(1.0);
            card.spawn((Node { width: px(column_width), min_width: px(column_width),
                height: px(height), position_type: PositionType::Relative, ..default() },))
                .with_child((ToastText, Text::new(column),
                    TextFont { font: assets.load(font), font_size: fitted, ..default() },
                    TextColor(foreground.with_alpha(0.0)), TextLayout::new_with_no_wrap(), Pickable::IGNORE,
                    Node { position_type: PositionType::Absolute,
                        left: px((column_width - width) * 0.5), top: px((height - column_width) * 0.5),
                        width: px(width), height: px(column_width), ..default() },
                    UiTransform { translation: Val2::px(0.0, mongolian_column_vertical_offset()),
                        rotation: Rot2::degrees(90.0), ..UiTransform::IDENTITY }));
        }
    });
}

fn spawn_mongolian_glossary_toast(
    commands: &mut Commands, assets: &AssetServer, request: ToastRequest,
) {
    let foreground = Color::srgb(0.16, 0.32, 0.57);
    let column_height = MONGOLIAN_TOAST_COLUMN_HEIGHT;
    let column_width = 28.0;
    let text_width = mongolian_column_usable_height(column_height);
    let font_size = 22.0;
    let ink = mongolian_text_ink_metrics(&request.text, font_size, MONGOLIAN_UI_FONT_BYTES())
        .expect("bundled Mongolian UI font");
    let fitted_size = font_size * (text_width / ink.ink_max_px.max(1.0)).min(1.0);
    let numbers = mongolian_glossary_number_stack(
        request.mongolian_entry_numbers.as_deref().unwrap_or_default());
    let width = MONGOLIAN_NAME_PANEL_WIDTH;
    let height = DIALOGUE_PANEL_HEIGHT.max(column_height + 48.0 + numbers.lines().count() as f32 * 24.0);
    let number_font_size = 18.0_f32.min(70.0 / numbers.lines().map(str::len).max().unwrap_or(1).max(1) as f32);
    commands.spawn((
        ToastRoot { elapsed: 0.0, duration: request.duration.max(TOAST_FADE_TIME * 2.0), foreground },
        Node {
            position_type: PositionType::Absolute,
            right: px(TOAST_RIGHT * UNITY_UI_SCALE), top: px(TOAST_TOP * UNITY_UI_SCALE),
            width: px(width), height: px(height), max_width: percent(18.0),
            padding: UiRect::axes(px(8.0), px(20.0)),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center, justify_content: JustifyContent::Center,
            row_gap: px(8.0), ..default()
        }, GlobalZIndex(100), Pickable::IGNORE,
    )).with_children(|frame| {
        // Exact A2 artwork/alpha treatment used by the reference nameplate.
        // Rotate the sliced artwork, not a screenshot or the text/ID contents.
        frame.spawn((MongolianToastFrame,
            ImageNode { color: Color::WHITE.with_alpha(0.0),
                image_mode: speaker_frame_mode(width / UNITY_UI_SCALE),
                ..ImageNode::new(assets.load("assets/ui/A2.png")) },
            Node { position_type: PositionType::Absolute,
                left: px((width - height) * 0.5), top: px((height - width) * 0.5),
                width: px(height), height: px(width), ..default() },
            UiTransform { rotation: Rot2::degrees(90.0), ..UiTransform::IDENTITY },
            Pickable::IGNORE));
        // Entry IDs lead the vertical reading order, above the Mongolian label.
        frame.spawn((ToastText, Text::new(numbers),
            TextFont { font: assets.load(FONT), font_size: number_font_size, ..default() },
            TextColor(foreground.with_alpha(0.0)),
            TextLayout { justify: Justify::Center, ..TextLayout::new_with_no_wrap() },
            Node { flex_shrink: 0.0, ..default() }, Pickable::IGNORE));
        frame.spawn((Node { width: px(column_width), min_width: px(column_width),
            height: px(column_height), position_type: PositionType::Relative, ..default() },))
            .with_child((
                ToastText, Text::new(request.text),
                TextFont { font: assets.load(MONGOLIAN_UNICODE_FONT), font_size: fitted_size, ..default() },
                TextColor(foreground.with_alpha(0.0)),
                TextLayout { justify: Justify::Center, ..TextLayout::new_with_no_wrap() },
                Node { position_type: PositionType::Absolute,
                    left: px((column_width - text_width) * 0.5),
                    top: px((column_height - column_width) * 0.5),
                    width: px(text_width), height: px(column_width), ..default() },
                UiTransform { translation: Val2::px(0.0, mongolian_column_vertical_offset()),
                    rotation: Rot2::degrees(90.0), ..UiTransform::IDENTITY }, Pickable::IGNORE,
            ));

    });
}

fn mongolian_glossary_number_stack(numbers: &str) -> String {
    // A two-digit ID remains upright as one group; groups run top-to-bottom.
    numbers.replace(", ", " ").split_whitespace().collect::<Vec<_>>().join("\n")
}

// A Cyrillic notification may include an untranslated CJK name. Keep Mongolian
// letters in Liberation Sans, but render missing glyphs with the bundled CJK face.
fn toast_font_runs(text: &str, primary: &'static str) -> Vec<(String, &'static str)> {
    let face = ttf_parser::Face::parse(CYRILLIC_FONT_BYTES(), 0).expect("Cyrillic font");
    let mut runs: Vec<(String, &'static str)> = Vec::new();
    for ch in text.chars() {
        let font = if primary == CYRILLIC_FONT && !ch.is_whitespace() && face.glyph_index(ch).is_none() {
            FONT
        } else { primary };
        if let Some((content, _)) = runs.last_mut().filter(|(_, previous)| *previous == font) {
            content.push(ch);
        } else { runs.push((ch.to_string(), font)); }
    }
    runs
}

fn position_toasts(
    modal: Query<
        Option<&controller::ControllerPromptKind>,
        (With<ModalRoot>, Without<PaywallModalRoot>),
    >,
    mut toasts: Query<&mut Node, With<ToastRoot>>,
) {
    // Tips places its Return button in the bottom-right gutter, so keep active
    // toasts in the open top-right corner while browsing glossary entries.
    let modal_bottom = modal
        .iter()
        .any(|kind| !matches!(kind, Some(controller::ControllerPromptKind::Tips)));
    let top = if modal_bottom { Val::Auto } else { px(TOAST_TOP * UNITY_UI_SCALE) };
    let bottom = if modal_bottom { px(TOAST_MODAL_BOTTOM * UNITY_UI_SCALE) } else { Val::Auto };
    for mut node in &mut toasts {
        // Avoid marking Node changed and forcing another layout every frame.
        if node.top != top || node.bottom != bottom {
            node.top = top;
            node.bottom = bottom;
        }
    }
}

fn animate_toasts(
    mut commands: Commands,
    time: Res<Time>,
    mut toasts: Query<(Entity, &mut ToastRoot, Option<&mut ImageNode>)>,
    mut artwork: Query<(&ChildOf, &mut ImageNode), (With<MongolianToastFrame>, Without<ToastRoot>)>,
    mut texts: Query<&mut TextColor, With<ToastText>>,
) {
    for (entity, mut toast, frame) in &mut toasts {
        toast.elapsed += time.delta_secs();
        if toast.elapsed >= toast.duration {
            commands.entity(entity).despawn();
            continue;
        }
        let fade_in = (toast.elapsed / TOAST_FADE_TIME).clamp(0.0, 1.0);
        let fade_out = ((toast.duration - toast.elapsed) / TOAST_FADE_TIME).clamp(0.0, 1.0);
        let opacity = fade_in.min(fade_out);
        if let Some(mut frame) = frame { frame.color = Color::WHITE.with_alpha(0.97 * opacity); }
        for (parent, mut frame) in &mut artwork {
            if parent.parent() == entity { frame.color = Color::WHITE.with_alpha(0.97 * opacity); }
        }
        for mut text in &mut texts {
            text.0 = toast.foreground.with_alpha(opacity);
        }
    }
}

fn spawn_loading_overlay(
    commands: &mut Commands,
    assets: &AssetServer,
    min_visible: f32,
    wait_for_title_assets: bool,
) {
    commands
        .spawn((
            LoadingRoot {
                age: 0.0,
                fade_elapsed: 0.0,
                min_visible,
                hiding: false,
                wait_for_title_assets,
            },
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(LOADING_BACKGROUND),
            GlobalZIndex(999),
            Interaction::None,
            FocusPolicy::Block,
        ))
        .with_child((
            LoadingSpinner,
            ImageNode {
                color: Color::WHITE.with_alpha(LOADING_ICON_ALPHA),
                ..ImageNode::new(assets.load("assets/ui/icons/loading_indicator.png"))
            },
            Node {
                width: px(LOADING_ICON_SIZE),
                height: px(LOADING_ICON_SIZE),
                ..default()
            },
            UiTransform::IDENTITY,
            Pickable::IGNORE,
        ));
}

fn animate_loading_overlay(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<AssetServer>,
    title_frames: Res<TitleFrames>,
    mut overlays: Query<(Entity, &mut LoadingRoot, &mut BackgroundColor)>,
    mut spinners: Query<&mut ImageNode, With<LoadingSpinner>>,
) {
    for (entity, mut loading, mut background) in &mut overlays {
        loading.age += time.delta_secs();
        let title_ready = !loading.wait_for_title_assets
            || (!title_frames.0.is_empty()
                && title_frames
                    .0
                    .iter()
                    .all(|handle| assets.is_loaded_with_dependencies(handle)));
        if !loading.hiding && loading.age >= loading.min_visible && title_ready {
            loading.hiding = true;
            loading.fade_elapsed = 0.0;
        }
        let opacity = if loading.hiding {
            loading.fade_elapsed += time.delta_secs();
            1.0 - (loading.fade_elapsed / LOADING_FADE_TIME).clamp(0.0, 1.0)
        } else {
            1.0
        };
        background.0 = LOADING_BACKGROUND.with_alpha(opacity);
        for mut spinner in &mut spinners {
            spinner.color = Color::WHITE.with_alpha(LOADING_ICON_ALPHA * opacity);
        }
        if loading.hiding && loading.fade_elapsed >= LOADING_FADE_TIME {
            commands.entity(entity).despawn();
        }
    }
}

fn rotate_loading_spinner(
    time: Res<Time>,
    mut spinners: Query<&mut UiTransform, With<LoadingSpinner>>,
) {
    for mut transform in &mut spinners {
        transform.rotation *= Rot2::degrees(-LOADING_ROTATION_SPEED * time.delta_secs());
    }
}

fn spawn_scene_transition(commands: &mut Commands, duration: f32) {
    commands.spawn((
        SceneTransitionRoot {
            elapsed: 0.0,
            duration: duration.max(f32::EPSILON),
        },
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: percent(100),
            height: percent(100),
            ..default()
        },
        BackgroundColor(Color::BLACK),
        GlobalZIndex(9_998),
        Interaction::None,
        FocusPolicy::Block,
    ));
}

fn animate_scene_transition(
    mut commands: Commands,
    time: Res<Time>,
    mut transitions: Query<(Entity, &mut SceneTransitionRoot, &mut BackgroundColor)>,
) {
    for (entity, mut transition, mut background) in &mut transitions {
        transition.elapsed += time.delta_secs();
        let opacity = 1.0 - (transition.elapsed / transition.duration).clamp(0.0, 1.0);
        background.0 = Color::BLACK.with_alpha(opacity);
        if transition.elapsed >= transition.duration {
            commands.entity(entity).despawn();
        }
    }
}

const PSD_TITLE_DIR: &str = "assets/ui/title-psd";
const PSD_TITLE_BACKGROUND: &str = "academy-op-background.jpg";
const PSD_TITLE_CALLIGRAPHY_BACKGROUND: &str = "background.jpg";
const PSD_TITLE_CALLIGRAPHY_SPRITE: &str = "calligraphy-r93.png";
const PSD_TITLE_CALLIGRAPHY_BOX: [f32; 4] = [1720.0, 100.0, 160.0, 975.0];

fn psd_title_logo_box(locale: Locale) -> [f32; 4] {
    if locale == Locale::Mongolian { [112., 101., 555., 373.] }
    else { [61., 42., 555., 373.] }
}

fn psd_title_button_box(locale: Locale, index: usize) -> [f32; 4] {
    if locale == Locale::Mongolian {
        [57.0 + 140.0 * index as f32, 476.0, 120.0, 546.0]
    } else {
        [69.0, 523.0 + 98.0 * index as f32, 522.0, 88.0]
    }
}

fn psd_title_asset_paths(locale: Locale, index: usize) -> (String, String) {
    let prefix = match locale { Locale::Chinese => "zh-r85", Locale::Japanese => "ja-r85",
        Locale::Mongolian => "mn-r89", _ => "generic-r85" };
    let key = if prefix == "generic-r85" { prefix.to_string() } else { format!("{prefix}-{index}") };
    (format!("{PSD_TITLE_DIR}/{key}-normal.png"), format!("{PSD_TITLE_DIR}/{key}-hover.png"))
}

fn spawn_title_content(
    commands: &mut Commands, assets: &AssetServer, prefs: &Preferences, store: &SaveStore,
) {
    title_effects::reset(commands);
    let locale = prefs.locale;
    let font = assets.load(ui_font(locale));
    let chinese_font = assets.load(FONT);
    let background = assets.load(format!("{PSD_TITLE_DIR}/{PSD_TITLE_BACKGROUND}"));
    let frame = assets.load(format!("{PSD_TITLE_DIR}/frame-r91.png"));
    let logo = assets.load(format!("{PSD_TITLE_DIR}/logo-r92.png"));
    let calligraphy = (PSD_TITLE_BACKGROUND != PSD_TITLE_CALLIGRAPHY_BACKGROUND)
        .then(|| assets.load(format!("{PSD_TITLE_DIR}/{PSD_TITLE_CALLIGRAPHY_SPRITE}")));
    // Hold normal AND hover images; the loading overlay waits for the whole set.
    let mut resident = vec![background.clone(), frame.clone(), logo.clone()];
    if let Some(calligraphy) = &calligraphy {
        resident.push(calligraphy.clone());
    }
    for index in 0..5 {
        let (normal, hover) = psd_title_asset_paths(locale, index);
        resident.extend([assets.load(normal), assets.load(hover)]);
    }
    commands.insert_resource(TitleFrames(resident));
    commands.spawn((TitleRoot, Node {
        width: percent(100), height: percent(100), position_type: PositionType::Absolute,
        align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default()
    }, BackgroundColor(Color::srgb(0.13, 0.09, 0.055))))
    .with_children(|root| {
        root.spawn((ReferenceStage, title_stage_node(locale))).with_children(|stage| {
            for image in [background, frame] {
                stage.spawn((ImageNode::new(image), Node {
                    position_type: PositionType::Absolute, width: percent(100), height: percent(100),
                    ..default()
                }, Pickable::IGNORE));
            }
            let [logo_x, logo_y, logo_w, logo_h] = psd_title_logo_box(locale);
            if locale.uses_reviewed_chapter() {
                stage.spawn((Text::new(ui(locale, "蒙古之风 崇正学堂篇", "モンゴルの風 ― 崇正学堂編 ―", "ᠮᠣᠩᠭᠣᠯ\u{202F}ᠤᠨ ᠰᠠᠯᠬᠢ · ᠴᠦᠩᠵᠧᠩ ᠲᠠᠩᠬᠢᠮ\u{202F}ᠤᠨ ᠪᠦᠯᠦᠭ")), TextFont {
                    font: font.clone(), font_size: 72.0 * UNITY_UI_SCALE, ..default()
                }, TextColor(Color::srgb(0.95, 0.79, 0.43)), TextShadow::default(), Node {
                    position_type: PositionType::Absolute, left: px(logo_x * UNITY_UI_SCALE),
                    top: px(170.0 * UNITY_UI_SCALE), width: px(logo_w * UNITY_UI_SCALE),
                    ..default()
                }, Pickable::IGNORE));
            } else {
            stage.spawn((ImageNode::new(logo.clone()), Node {
                position_type: PositionType::Absolute, left: px(logo_x * UNITY_UI_SCALE),
                top: px(logo_y * UNITY_UI_SCALE), width: px(logo_w * UNITY_UI_SCALE),
                height: px(logo_h * UNITY_UI_SCALE), ..default()
            }, Pickable::IGNORE));
            title_effects::spawn_glint(stage, logo, psd_title_logo_box(locale));
            }
            title_effects::spawn_dust(stage);
            if let Some(calligraphy) = calligraphy {
                let [cx, cy, cw, ch] = PSD_TITLE_CALLIGRAPHY_BOX;
                stage.spawn((
                    ImageNode::new(calligraphy),
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(cx * UNITY_UI_SCALE),
                        top: px(cy * UNITY_UI_SCALE),
                        width: px(cw * UNITY_UI_SCALE),
                        height: px(ch * UNITY_UI_SCALE),
                        ..default()
                    },
                    Pickable::IGNORE,
                ));
            }
            title_effects::spawn_calligraphy(stage);
            for (index, action) in [UiAction::NewGame, UiAction::Continue, UiAction::TitleCg,
                UiAction::TitleSettings, UiAction::Exit].into_iter().enumerate() {
                if matches!(action, UiAction::Exit) && cfg!(target_os = "ios") {
                    continue;
                }
                let enabled = index != 1 || any_game_save_exists(store);
                let (normal, hover) = psd_title_asset_paths(locale, index);
                let normal = assets.load(normal);
                let hover = assets.load(hover);
                let [x, y, w, h] = psd_title_button_box(locale, index);
                let mut button = stage.spawn((Button, action, TitleMenuMotion::default(),
                    TitleImageButton { normal: normal.clone(), hover: hover.clone() },
                    ImageNode { color: Color::WHITE.with_alpha(if enabled {1.0} else {0.45}),
                        ..ImageNode::new(normal) },
                    Node { position_type: PositionType::Absolute,
                        left: px(x * UNITY_UI_SCALE), top: px(y * UNITY_UI_SCALE),
                        width: px(w * UNITY_UI_SCALE), height: px(h * UNITY_UI_SCALE), ..default() },
                    BackgroundColor(Color::NONE)));
                if !enabled { button.insert(DisabledButton); }
                button.with_children(|parent| title_effects::spawn_menu_layers(parent, hover, locale, index));
                // The PSD has no Traditional Chinese or Cyrillic artwork. Reuse
                // its decoration with real localized text instead of Chinese PNGs.
                let labels = match locale {
                    Locale::TraditionalChinese => Some(["開始遊戲", "讀取進度", "鑑賞室", "設定", "結束遊戲"]),
                    Locale::MongolianCyrillic => Some(["Шинэ тоглоом", "Тоглоом ачаалах", "Цуглуулга", "Тохиргоо", "Гарах"]),
                    Locale::English => Some([crate::english::ui("新游戏"), crate::english::ui("继续"),
                        crate::english::ui("鉴赏室"), crate::english::ui("设置"), crate::english::ui("退出")]),
                    Locale::Russian => Some([crate::russian::ui("新游戏"), crate::russian::ui("继续"),
                        crate::russian::ui("鉴赏室"), crate::russian::ui("设置"), crate::russian::ui("退出")]),
                    _ => None,
                };
                if let Some(labels) = labels {
                    button.with_child((Text::new(labels[index]), TextFont {
                        font: font.clone(), font_size: 36.0 * UNITY_UI_SCALE, ..default()
                    }, TextColor(Color::srgb(0.22,0.14,0.06)), Node {
                        position_type: PositionType::Absolute, left: px(172.0 * UNITY_UI_SCALE),
                        top: px(24.0 * UNITY_UI_SCALE), width: px(342.0 * UNITY_UI_SCALE),
                        ..default()
                    }, Pickable::IGNORE));
                }
            }
        });
        title_test_menu_button(root, &font, &chinese_font, locale);
    });
}

fn title_test_menu_button(
    parent: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    chinese_font: &Handle<Font>,
    locale: Locale,
) {
    if !crate::build_mode::test_menu_enabled() {
        return;
    }
    parent
        .spawn((
            Button,
            UiAction::TitleTestMenu,
            Node {
                position_type: PositionType::Absolute,
                right: px(24),
                bottom: px(20),
                width: px(if locale == Locale::Mongolian {
                    190
                } else {
                    220
                }),
                height: px(44),
                padding: UiRect::axes(px(14), px(8)),
                border: UiRect::all(px(1)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(8),
                ..default()
            },
            BackgroundColor(Color::srgba(0.13, 0.09, 0.055, 0.82)),
            BorderColor::all(Color::srgba(0.87, 0.69, 0.40, 0.9)),
        ))
        .with_children(|button| {
            if locale == Locale::Mongolian {
                button.spawn((
                    Text::new("ᠰᠢᠯᠭᠠᠯᠲᠠ"),
                    TextFont {
                        font: font.clone(),
                        font_size: 19.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                    Pickable::IGNORE,
                ));
                button.spawn((
                    Text::new("测试菜单"),
                    TextFont {
                        font: chinese_font.clone(),
                        font_size: 17.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                    Pickable::IGNORE,
                ));
            } else {
                button.spawn((
                    Text::new(ui(locale, "测试菜单", "テストメニュー", "")),
                    TextFont {
                        font: font.clone(),
                        font_size: 19.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                    Pickable::IGNORE,
                ));
            }
        });
}

fn title_mongolian_button(
    parent: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    chinese_font: &Handle<Font>,
    label: &str,
    chinese: &str,
    action: UiAction,
) {
    let (latin_prefix, mongolian_label) = split_mongolian_latin_prefix(label);
    parent
        .spawn((
            Button,
            action,
            Node {
                width: px(104),
                height: percent(100),
                padding: UiRect::all(px(10)),
                border: UiRect::all(px(2)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.12, 0.27, 0.82)),
            BorderColor::all(Color::srgba(0.72, 0.84, 1.0, 0.9)),
        ))
        .with_children(|button| {
            button
                .spawn((Node {
                    width: percent(100),
                    height: px(272),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip(),
                    ..default()
                },))
                .with_children(|label_area| {
                    if let Some(prefix) = latin_prefix {
                        label_area.spawn((
                            Text::new(prefix),
                            TextFont {
                                font: chinese_font.clone(),
                                font_size: 22.0,
                                ..default()
                            },
                            TextColor(Color::WHITE),
                            TextLayout::new_with_justify(Justify::Center),
                            Node {
                                width: percent(100),
                                height: px(30),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            Pickable::IGNORE,
                        ));
                    }
                    label_area
                        .spawn((Node {
                            width: percent(100),
                            height: px(if latin_prefix.is_some() { 234 } else { 264 }),
                            flex_direction: FlexDirection::Row,
                            column_gap: px(3),
                            justify_content: JustifyContent::Center,
                            overflow: Overflow::clip(),
                            ..default()
                        },))
                        .with_children(|columns| {
                            spawn_mongolian_columns(
                                columns,
                                font,
                                mongolian_label,
                                24.0,
                                Color::WHITE,
                                18,
                                if latin_prefix.is_some() { 234.0 } else { 264.0 },
                                29.0,
                            );
                        });
                });
            button.spawn((
                Text::new(chinese),
                TextFont {
                    font: chinese_font.clone(),
                    font_size: 17.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                TextLayout::new_with_justify(Justify::Center),
                Node {
                    width: percent(100),
                    height: px(24),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ));
        });
}

fn split_mongolian_latin_prefix(label: &str) -> (Option<&str>, &str) {
    if let Some(rest) = label.strip_prefix("CG") {
        (Some("CG"), rest.trim_start())
    } else {
        (None, label)
    }
}

fn cyrillic_title_assets(index: &str) -> (String, String) {
    (format!("assets/ui/title-mn-cyrl-{index}.png"),
     format!("assets/ui/title-mn-cyrl-{index}-hover.png"))
}

fn title_image_button_at(
    parent: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    locale: Locale,
    action: UiAction,
    index: &str,
    enabled: bool,
    unity_top: f32,
    unity_height: f32,
) {
    if locale == Locale::TraditionalChinese {
        let label = match index {
            "21" => "開始遊戲", "22" => "讀取進度", "gallery" => "鑑賞室",
            "23" => "設定", "24" => "結束遊戲", _ => "返回",
        };
        let mut button = parent.spawn((Button, action, Node {
            position_type: PositionType::Absolute,
            top: percent(100.0 * unity_top * UNITY_UI_SCALE / GAME_REFERENCE_HEIGHT),
            width: px(338.0 * UNITY_UI_SCALE), height: px(unity_height * UNITY_UI_SCALE),
            align_items: AlignItems::Center, justify_content: JustifyContent::Center,
            border: UiRect::all(px(1.0)), border_radius: BorderRadius::all(px(8)), ..default()
        }, BackgroundColor(PAPER.with_alpha(0.94)), BorderColor::all(BLUE)));
        if !enabled { button.insert(DisabledButton); }
        button.with_child((Text::new(label), TextFont { font: assets.load(FONT), font_size: 27.0, ..default() },
            TextColor(BLUE.with_alpha(if enabled { 1.0 } else { 0.45 })), Pickable::IGNORE));
        return;
    }
    let prefix = if locale == Locale::Japanese {
        "JPA"
    } else {
        "A"
    };
    let (normal, hover) = if locale == Locale::MongolianCyrillic {
        cyrillic_title_assets(index)
    } else if index == "gallery" {
        if locale == Locale::Japanese {
            (
                "assets/ui/JPA45-1.png".to_string(),
                "assets/ui/JPA45.png".to_string(),
            )
        } else {
            (
                "assets/ui/title-gallery-cn.png".to_string(),
                "assets/ui/title-gallery-cn-hover-r60.png".to_string(),
            )
        }
    } else {
        (
            format!("assets/ui/{prefix}{index}-1.png"),
            format!("assets/ui/{prefix}{index}.png"),
        )
    };
    let normal_image = assets.load(normal);
    let hover_image = assets.load(hover);
    let mut image = ImageNode::new(normal_image.clone());
    if !enabled {
        image.color = Color::WHITE.with_alpha(0.588_235_3);
    }
    let mut button = parent.spawn((
        Button,
        action,
        TitleImageButton {
            normal: normal_image,
            hover: hover_image,
        },
        image,
        Node {
            position_type: PositionType::Absolute,
            // Track the vertically stretched title artwork on tall/short
            // viewports without stretching the button image itself.
            top: percent(100.0 * unity_top * UNITY_UI_SCALE / GAME_REFERENCE_HEIGHT),
            width: px(338.0 * UNITY_UI_SCALE),
            height: px(unity_height * UNITY_UI_SCALE),
            ..default()
        },
    ));
    if !enabled {
        button.insert(DisabledButton);
    }
}


fn sync_dialogue_writing_mode(
    mut commands: Commands, assets: Res<AssetServer>, session: Res<Session>, prefs: Res<Preferences>,
    mut panels: Query<(Entity, &mut DialogueWritingMode), With<DialoguePanel>>,
    mut raster: ResMut<MongolianRasterState>,
) {
    let vertical = session.locale == Locale::Mongolian;
    for (entity, mut mode) in &mut panels {
        if mode.0 == vertical { continue; }
        mode.0 = vertical;
        // Rebuild only the printer's presentation tree, never spawn_game:
        // the latter advances scripts and clears rollback history.
        commands.entity(entity).despawn_children().with_children(|panel| {
            spawn_dialogue_contents(panel, &assets, session.locale, &prefs);
        });
        // Old nodes keep image handles until deferred despawning is applied.
        raster.images.clear();
        raster.key.clear();
    }
}

fn spawn_dialogue_contents(panel: &mut ChildSpawnerCommands, assets: &AssetServer, locale: Locale, prefs: &Preferences) {
    spawn_dialogue_frame_artwork(panel, assets);
    let story_font = assets.load(dialogue_font(locale));
                if locale == Locale::Mongolian {
                    panel
                        .spawn((
                            SpeakerPanel,
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(-(MONGOLIAN_NAME_PANEL_WIDTH + MONGOLIAN_NAME_PANEL_GAP)),
                                top: px(0.0),
                                width: px(MONGOLIAN_NAME_PANEL_WIDTH),
                                height: px(DIALOGUE_PANEL_HEIGHT),
                                ..default()
                            },
                        ))
                        .with_children(|nameplate| {
                        // Reuse the same A2 nameplate as horizontal languages.
                        // Rotate only the artwork; Mongolian text stays upright.
                        // Nine-slicing changes the plain middle's length, not
                        // the aspect ratio of the corner ornaments.
                        nameplate.spawn((
                            MongolianNameFrame,
                            ImageNode {
                                image_mode: speaker_frame_mode(MONGOLIAN_NAME_PANEL_WIDTH / UNITY_UI_SCALE),
                                ..ImageNode::new(assets.load("assets/ui/A2.png"))
                            },
                            Node {
                                position_type: PositionType::Absolute,
                                left: px((MONGOLIAN_NAME_PANEL_WIDTH - DIALOGUE_PANEL_HEIGHT) * 0.5),
                                top: px((DIALOGUE_PANEL_HEIGHT - MONGOLIAN_NAME_PANEL_WIDTH) * 0.5),
                                width: px(DIALOGUE_PANEL_HEIGHT),
                                height: px(MONGOLIAN_NAME_PANEL_WIDTH),
                                ..default()
                            },
                            UiTransform { rotation: Rot2::degrees(90.0), ..UiTransform::IDENTITY },
                            Pickable::IGNORE,
                        ));
                        nameplate.spawn((
                            MongolianSpeakerRoot,
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(8.0),
                                top: px((DIALOGUE_PANEL_HEIGHT - MONGOLIAN_SPEAKER_COLUMN_HEIGHT) * 0.5),
                                width: px(MONGOLIAN_NAME_PANEL_WIDTH - 16.0),
                                height: px(MONGOLIAN_SPEAKER_COLUMN_HEIGHT),
                                flex_direction: FlexDirection::Row,
                                justify_content: JustifyContent::Center,
                                overflow: Overflow::clip(),
                                ..default()
                            },
                        ));
                        });
                    panel.spawn((
                        MongolianBodyRoot,
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(MONGOLIAN_BODY_INSET),
                            right: px(MONGOLIAN_BODY_INSET),
                            top: px(29.8 * UNITY_UI_SCALE),
                            height: px(MONGOLIAN_DIALOGUE_COLUMN_HEIGHT),
                            flex_direction: FlexDirection::Row,
                            column_gap: px(MONGOLIAN_BODY_GAP),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                    ));
                } else {
                    panel
                        .spawn((
                            SpeakerPanel,
                            ImageNode {
                                image_mode: speaker_frame_mode(110.0),
                                ..ImageNode::new(assets.load("assets/ui/A2.png"))
                            },
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(0),
                                top: px(-110.0 * UNITY_UI_SCALE),
                                width: px(446.0 * UNITY_UI_SCALE),
                                height: px(110.0 * UNITY_UI_SCALE),
                                ..default()
                            },
                        ))
                        .with_children(|nameplate| {
                        nameplate.spawn((
                            SpeakerText,
                            DialogueText,
                            Text::new(""),
                            TextFont {
                                font: story_font.clone(),
                                font_size: speaker_font_size(prefs.font_size_index)
                                    * UNITY_UI_SCALE,
                                ..default()
                            },
                            TextColor(Color::srgb(0.149, 0.333, 0.608)),
                            TextShadow {
                                offset: Vec2::new(1.5 * UNITY_UI_SCALE, 1.5 * UNITY_UI_SCALE),
                                color: Color::linear_rgba(0.0, 0.0, 0.0, 0.784_313_74),
                            },
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(43.2 * UNITY_UI_SCALE),
                                top: px(24.1 * UNITY_UI_SCALE),
                                width: px(357.4 * UNITY_UI_SCALE),
                                height: px(63.0 * UNITY_UI_SCALE),
                                overflow: Overflow::clip(),
                                ..default()
                            },
                        ));
                        nameplate.spawn((
                            SpeakerRuby, DialogueText, Text::new(""),
                            TextFont { font: story_font.clone(), font_size: 18.0 * UNITY_UI_SCALE, ..default() },
                            TextColor(Color::srgb(0.149, 0.333, 0.608)),
                            TextLayout { justify: Justify::Center, ..TextLayout::new_with_no_wrap() },
                            Node {
                                position_type: PositionType::Absolute,
                                // Move the reading close to the name ink, not the top frame.
                                left: px(43.2 * UNITY_UI_SCALE), top: px(14.0 * UNITY_UI_SCALE),
                                width: px(357.4 * UNITY_UI_SCALE), height: px(25.0 * UNITY_UI_SCALE),
                                overflow: Overflow::clip(), display: Display::None, ..default()
                            },
                            Pickable::IGNORE,
                        ));
                        });
                    panel.spawn((
                        BodyText,
                        DialogueText,
                        Text::new(""),
                        TextFont {
                            font: story_font.clone(),
                            font_size: body_font_size(prefs.font_size_index) * UNITY_UI_SCALE,
                            ..default()
                        },
                        TextColor(Color::srgb(0.149, 0.333, 0.608)),
                        TextShadow {
                            offset: Vec2::new(1.5 * UNITY_UI_SCALE, 1.5 * UNITY_UI_SCALE),
                            color: Color::linear_rgba(0.0, 0.0, 0.0, 0.784_313_74),
                        },
                        TextLayout::new_with_justify(Justify::Left),
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(108.0 * UNITY_UI_SCALE),
                            right: px(dialogue_body_insets(locale).1),
                            top: px(63.6 * UNITY_UI_SCALE),
                            height: px(240.0 * UNITY_UI_SCALE),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                    ));
                }
}

fn initialize_story_presentation(session: &mut Session, library: &GameLibrary) {
    // A loaded choice checkpoint has no dialogue text. It is already waiting
    // for input; advancing here would silently fall through to the first branch.
    if session.text.is_empty() && session.choices.is_empty() && !session.finished {
        session.advance(library);
    }
}

fn spawn_game(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut session: ResMut<Session>,
    library: Res<GameLibrary>,
    store: Res<SaveStore>,
    prefs: Res<Preferences>,
    mut rollback: ResMut<RollbackHistory>,
) {
    // Load handlers already restored the matching rollback timeline.
    if let Ok(script) = std::env::var("MN_ADV_START_SCRIPT") {
        *session = Session::new(session.locale, &script);
        rollback.snapshots.clear();
    }
    initialize_story_presentation(&mut session, &library);

    #[cfg(any(debug_assertions, feature = "test-menu"))]
    if let Ok(id) = std::env::var("MN_ADV_SMOKE_ACHIEVEMENT") {
        session
            .unlocked
            .insert(format!("Achievement/{}", id.trim()));
    }
    if let Some(advances) = std::env::var("MN_ADV_SMOKE_ADVANCES")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
    {
        let stop_at_choice = std::env::var_os("MN_ADV_SMOKE_STOP_AT_CHOICE").is_some();
        for _ in 0..advances {
            session.wait_remaining = 0.0;
            if session.choices.is_empty() {
                push_rollback_snapshot(&mut rollback, &session);
                session.advance(&library);
            } else if stop_at_choice {
                break;
            } else {
                push_rollback_snapshot(&mut rollback, &session);
                session.choose(0, &library);
            }
            if session.finished || session.pending_iap_gate.is_some() {
                break;
            }
        }
    }
    if std::env::var_os("MN_ADV_TRACE_STATE").is_some() {
        eprintln!(
            "MN_ADV_STATE script={:?} ip={} speaker={:?} text={:?} bgm={:?} pending_bgm={:?} pending_sfx={:?} choices={:?}",
            session.script_name,
            session.ip,
            session.speaker,
            session.text,
            session.bgm,
            session.pending_bgm,
            session.pending_sfx_events,
            session.choices,
        );
    }
    if std::env::var_os("MN_ADV_SMOKE_AUTO").is_some() {
        session.auto = true;
    }
    if std::env::var_os("MN_ADV_SMOKE_SKIP").is_some() {
        session.skip = true;
    }
    let smoke_rollback = std::env::var_os("MN_ADV_SMOKE_ROLLBACK").is_some()
        && rollback
            .snapshots
            .pop_back()
            .map(|restored| *session = restored)
            .is_some();
    commands.insert_resource(Rendered::default());
    commands
        .spawn((
            GameRoot,
            Node {
                width: percent(100),
                height: percent(100),
                position_type: PositionType::Absolute,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::BLACK),
        ))
        .with_children(|root| {
            root.spawn((
                PreviousBackground,
                ImageNode::default(),
                Node {
                    width: percent(100),
                    height: percent(100),
                    position_type: PositionType::Absolute,
                    ..default()
                },
            ));
            root.spawn((
                ChapterTitleOverlay,
                Node {
                    width: percent(100),
                    height: percent(100),
                    position_type: PositionType::Absolute,
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(Color::WHITE),
                Pickable::IGNORE,
            ))
            .with_children(|overlay| {
                overlay.spawn((
                    ChapterTitleStage,
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0),
                        top: px(0),
                        width: px(GAME_REFERENCE_WIDTH),
                        height: px(GAME_REFERENCE_HEIGHT),
                        ..default()
                    },
                    Pickable::IGNORE,
                ));
            });
            root.spawn((
                GameBackground,
                ImageNode::default(),
                Node {
                    width: percent(100),
                    height: percent(100),
                    position_type: PositionType::Absolute,
                    ..default()
                },
            ));
            root.spawn((
                ActorLayer,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: px(GAME_REFERENCE_WIDTH),
                    height: px(GAME_REFERENCE_HEIGHT),
                    ..default()
                },
            ));
            // dialogue click surface and panel
            root.spawn((
                Button,
                InvisibleButton,
                UiAction::Advance,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                BackgroundColor(Color::NONE),
            ));
            root.spawn((
                DialoguePanel,
                DialogueWritingMode(session.locale == Locale::Mongolian),
                // Artwork is a cropped child: the outer rectangular rails are
                // excluded without resizing the ornament, paper or text layout.
                Node {
                    position_type: PositionType::Absolute,
                    // Keep the prefab's fixed 16:9 size; animate_scene only
                    // re-centers it when the viewport aspect ratio changes.
                    left: px(dialogue_panel_geometry(session.locale, GAME_REFERENCE_WIDTH, session.speaker.as_deref()).0),
                    bottom: px(11.0 * UNITY_UI_SCALE),
                    width: px(dialogue_panel_geometry(session.locale, GAME_REFERENCE_WIDTH, session.speaker.as_deref()).1),
                    height: px(DIALOGUE_PANEL_HEIGHT),
                    ..default()
                },
                BackgroundColor(Color::NONE),
            ))
            .with_children(|panel| {
                spawn_dialogue_contents(panel, &assets, session.locale, &prefs);
            });
            // Runtime dump from the current Dialogue.prefab at 1920x1080.
            root.spawn((
                GameControlPanel,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Auto,
                    // Keep the toolbar's right edge aligned with the centered
                    // dialogue frame at every viewport width.
                    right: px(DIALOGUE_PANEL_SIDE_MARGIN),
                    bottom: px(TOOLBAR_BOTTOM),
                    width: px(1058.0 * UNITY_UI_SCALE),
                    height: px(TOOLBAR_HEIGHT),
                    flex_direction: FlexDirection::Row,
                    ..default()
                },
            ))
            .with_children(|bar| {
                for spec in GAME_CONTROL_ACTIONS {
                    let enabled =
                        !matches!(spec.action, UiAction::QuickLoad) || store.exists("quick");
                    control_button(bar, &assets, spec, enabled);
                }
            });
            root.spawn((
                ChoiceRoot,
                RenderedChoices::default(),
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(24),
                    right: percent(24),
                    top: percent(28),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(15.0 * UNITY_UI_SCALE),
                    ..default()
                },
            ));
        });
    if std::env::var_os("MN_ADV_OPEN_SETTINGS").is_some() {
        spawn_title_settings(
            &mut commands,
            &assets,
            &session,
            &prefs,
            smoke_settings_tab(),
        );
    } else if std::env::var_os("MN_ADV_OPEN_SAVE").is_some() {
        spawn_slots(
            &mut commands,
            &assets,
            SaveLoadMode::Save,
            0,
            &store,
            session.locale,
        );
    } else if std::env::var_os("MN_ADV_OPEN_LOAD").is_some() {
        spawn_slots(
            &mut commands,
            &assets,
            SaveLoadMode::Load,
            0,
            &store,
            session.locale,
        );
    } else if std::env::var_os("MN_ADV_OPEN_BACKLOG").is_some() {
        spawn_backlog(&mut commands, &assets, &session, &rollback);
    } else if std::env::var_os("MN_ADV_OPEN_PAUSE").is_some() {
        session.paused = true;
        spawn_pause(&mut commands, &assets, session.locale);
    }
    if smoke_rollback {
        spawn_rollback_indicator(&mut commands, &assets);
    }
    if std::env::var_os("MN_ADV_SKIP_SCENE_TRANSITION").is_none() {
        spawn_scene_transition(&mut commands, SCENE_TRANSITION_DURATION);
    }
}

fn control_button(
    p: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    spec: GameControlSpec,
    enabled: bool,
) {
    let quick_load = matches!(spec.action, UiAction::QuickLoad);
    // Fractional scaling can round either side of every adjacent image to a
    // different physical pixel. Overlap every internal seam while preserving
    // the original total toolbar extent (the extra width is cancelled by the
    // matching negative left margin).
    let seam_overlap = control_seam_overlap(spec.action);
    let normal_image = assets.load(spec.normal);
    let hover_image = assets.load(spec.hover);
    let mut button = p.spawn((
        Button,
        ControlButton,
        spec.action,
        ControlImageButton {
            toggle: spec.toggle,
            active: false,
        },
        TitleImageButton {
            normal: normal_image.clone(),
            hover: hover_image,
        },
        ImageNode::new(normal_image).with_mode(NodeImageMode::Stretch),
        Node {
            width: px(spec.width * UNITY_UI_SCALE + seam_overlap),
            height: percent(100),
            flex_grow: 0.0,
            flex_shrink: 0.0,
            margin: UiRect::left(px(-seam_overlap)),
            ..default()
        },
        BackgroundColor(Color::NONE),
    ));
    if !enabled {
        button.insert(DisabledButton);
    }
    if quick_load {
        button.insert(QuickLoadControl);
    }
}

fn control_seam_overlap(action: UiAction) -> f32 {
    if matches!(action, UiAction::OpenTips) {
        0.0
    } else {
        2.0 * UNITY_UI_SCALE
    }
}

fn apply_save_availability(
    mut commands: Commands,
    mut changes: MessageReader<QuickSaveAvailabilityChanged>,
    buttons: Query<(Entity, Option<&DisabledButton>), With<QuickLoadControl>>,
    mut images: Query<&mut ImageNode, With<QuickLoadControl>>,
) {
    let Some(enabled) = changes.read().last().map(|change| change.0) else {
        return;
    };
    for (entity, disabled) in &buttons {
        if enabled && disabled.is_some() {
            commands.entity(entity).remove::<DisabledButton>();
        } else if !enabled && disabled.is_none() {
            commands.entity(entity).insert(DisabledButton);
        }
    }
    for mut image in &mut images {
        image.color = control_image_tint(false, !enabled);
    }
}

fn button_visuals(
    mut q: Query<
        (
            &Interaction,
            Option<&TitleImageButton>,
            Option<&ControlImageButton>,
            Option<&ChoiceButton>,
            Option<&ControlButton>,
            Option<&ConfirmationButton>,
            Option<&InvisibleButton>,
            Option<&DisabledButton>,
            Option<&PaginationButton>,
            Option<&ImageOnlyButton>,
            Option<&SaveLoadSlotButton>,
            Option<&BgmGalleryRow>,
            Option<&mut ImageNode>,
            Option<&mut BackgroundColor>,
        ),
        (
            Changed<Interaction>,
            With<Button>,
            Without<TitleMenuMotion>,
            Without<mongolian_tips::StyledButton>,
            Without<PaywallButtonStyle>,
        ),
    >,
) {
    for (
        interaction,
        title,
        control_image,
        choice,
        control,
        confirmation,
        invisible,
        disabled,
        pagination,
        image_only,
        save_slot,
        bgm_row,
        mut image,
        color,
    ) in &mut q
    {
        if let Some(image) = image.as_deref_mut() {
            if let Some(pagination) = pagination {
                image.color = pagination_button_color(*interaction, pagination.enabled);
            } else if let Some(spec) = title {
                image.image = if disabled.is_none()
                    && matches!(*interaction, Interaction::Hovered | Interaction::Pressed)
                {
                    spec.hover.clone()
                } else {
                    spec.normal.clone()
                };
                image.color = if let Some(control_image) = control_image {
                    control_image_tint(control_image.active, disabled.is_some())
                } else {
                    Color::WHITE.with_alpha(if disabled.is_some() { 0.588_235_3 } else { 1.0 })
                };
            } else if let Some(choice) = choice {
                image.color = if choice.vertical { vertical_choice_color(*interaction) } else { choice_frame_color(*interaction) };
            }
        }
        if let Some(mut color) = color {
            if let Some(row) = bgm_row {
                color.0 = bgm_gallery_row_color(*interaction, row.active);
            } else if disabled.is_some() {
                color.0 = Color::NONE;
            } else if choice.is_some() && image.is_none() {
                color.0 = vertical_choice_color(*interaction);
            } else if title.is_none() {
                color.0 = button_background_color(
                    *interaction,
                    confirmation.is_some(),
                    control.is_some(),
                    invisible.is_some()
                        || choice.is_some()
                        || pagination.is_some()
                        || image_only.is_some()
                        || save_slot.is_some(),
                    color.0,
                );
            }
        }
    }
}

fn pressed_image_button_visuals(
    mut commands: Commands,
    mut buttons: Query<
        (
            Entity,
            &Interaction,
            Option<&DisabledButton>,
            Option<&PressedImageTint>,
            &mut ImageNode,
        ),
        (
            Changed<Interaction>,
            With<Button>,
            Without<ChoiceButton>,
            Without<TitleMenuMotion>,
            Without<PaywallButtonStyle>,
        ),
    >,
) {
    for (entity, interaction, disabled, pressed_tint, mut image) in &mut buttons {
        if disabled.is_none() && *interaction == Interaction::Pressed {
            if pressed_tint.is_none() {
                commands
                    .entity(entity)
                    .insert(PressedImageTint(image.color));
            }
            image.color = darken_button_image(image.color);
        } else if let Some(resting) = pressed_tint {
            // Restore the exact color, including the reduced alpha used by
            // locked gallery/list entries.
            image.color = resting.0;
            commands.entity(entity).remove::<PressedImageTint>();
        }
    }
}

fn darken_button_image(color: Color) -> Color {
    const PRESSED_BRIGHTNESS: f32 = 0.78;
    let color = color.to_srgba();
    Color::srgba(
        color.red * PRESSED_BRIGHTNESS,
        color.green * PRESSED_BRIGHTNESS,
        color.blue * PRESSED_BRIGHTNESS,
        color.alpha,
    )
}

fn bgm_gallery_row_color(interaction: Interaction, active: bool) -> Color {
    match interaction {
        Interaction::None if active => Color::srgb(0.76, 0.84, 0.95),
        Interaction::None => Color::srgb(0.96, 0.97, 0.99),
        Interaction::Hovered => Color::srgb(0.85, 0.90, 0.97),
        Interaction::Pressed => Color::srgb(0.66, 0.76, 0.90),
    }
}

fn animate_save_slot_opacity(
    time: Res<Time>,
    mut slots: Query<(&Interaction, &Children, &mut SaveSlotFade), With<SaveLoadSlotButton>>,
    mut images: Query<&mut ImageNode, With<SaveSlotImage>>,
) {
    for (interaction, children, mut fade) in &mut slots {
        let target = save_slot_opacity(*interaction);
        let step = time.delta_secs() / 0.3;
        fade.opacity = if fade.opacity < target {
            (fade.opacity + step).min(target)
        } else {
            (fade.opacity - step).max(target)
        };
        for child in children.iter() {
            if let Ok(mut image) = images.get_mut(child) {
                image.color = Color::WHITE.with_alpha(fade.opacity);
            }
        }
    }
}

fn save_slot_opacity(interaction: Interaction) -> f32 {
    match interaction {
        Interaction::None => 0.75,
        Interaction::Hovered => 1.0,
        Interaction::Pressed => 0.78,
    }
}

fn pagination_button_color(_interaction: Interaction, _enabled: bool) -> Color {
    // These customized buttons use Unity Selectable transition=None; disabled
    // only blocks input and does not tint the A14/A15 artwork.
    Color::WHITE
}

fn button_background_color(
    interaction: Interaction,
    confirmation: bool,
    control: bool,
    invisible: bool,
    current: Color,
) -> Color {
    if invisible {
        return Color::NONE;
    }
    if confirmation {
        return match interaction {
            Interaction::None => Color::srgba(0.0, 0.0, 0.0, 0.392_156_87),
            Interaction::Hovered => Color::srgba(0.0, 0.0, 0.0, 0.745_098_05),
            Interaction::Pressed => Color::BLACK,
        };
    }
    if control {
        return match interaction {
            Interaction::None => Color::NONE,
            Interaction::Hovered => Color::srgba(0.0, 0.0, 0.0, 0.392),
            Interaction::Pressed => Color::srgba(0.0, 0.0, 0.0, 0.784),
        };
    }
    match interaction {
        Interaction::Hovered => Color::srgba(0.08, 0.28, 0.58, 0.94),
        Interaction::Pressed => Color::srgba(0.03, 0.12, 0.3, 1.),
        Interaction::None => current.with_alpha(if current.alpha() < 0.2 {
            current.alpha()
        } else {
            0.78
        }),
    }
}

fn mongolian_columns(source: &str, max_chars: usize) -> Vec<String> {
    if max_chars == 0 { return Vec::new(); }
    mongolian_line_break::wrap(source, |text| text.chars().count() <= max_chars)
}

fn is_legacy_pua_text(source: &str) -> bool {
    source
        .chars()
        .any(|character| ('\u{e000}'..='\u{f8ff}').contains(&character))
}

/// Mirrors Unity's `MongolianTextReorder.ReorderColumnsByWidth`, except the
/// returned columns stay in visual left-to-right order because Bevy renders
/// each rotated column as a separate UI node instead of rotating one multiline
/// text block.
#[cfg(test)]
fn mongolian_columns_by_width(
    source: &str,
    font_size: f32,
    max_width: f32,
    fallback_max_chars: usize,
) -> Vec<String> {
    if source.is_empty() || max_width <= 0.0 {
        return Vec::new();
    }
    let bytes = if is_legacy_pua_text(source) {
        MONGOLIAN_DIALOGUE_FONT_BYTES()
    } else {
        MONGOLIAN_UI_FONT_BYTES()
    };
    mongolian_columns_by_width_for_font(source, font_size, max_width, fallback_max_chars, bytes)
}

fn mongolian_columns_by_width_for_font(
    source: &str,
    font_size: f32,
    max_width: f32,
    fallback_max_chars: usize,
    bytes: &[u8],
) -> Vec<String> {
    if source.is_empty() || max_width <= 0.0 { return Vec::new(); }
    if ttf_parser::Face::parse(bytes, 0).is_err() {
        return mongolian_columns(source, fallback_max_chars);
    }
    mongolian_line_break::wrap(source, |text| {
        mongolian_text_ink_metrics(text, font_size, bytes).is_some_and(|metrics| {
            metrics.ink_min_px >= -MONGOLIAN_COLUMN_INK_TOP_PADDING
                && metrics.ink_max_px <= max_width
        })
    })
}

#[derive(Clone, Copy, Debug, Default)]
struct MongolianInkMetrics {
    advance_px: f32,
    ink_min_px: f32,
    ink_max_px: f32,
    ink_length_px: f32,
    glyph_count: usize,
}

// FE16 is a presentation-form question mark. The supplied face contains a
// boxed placeholder for it. Use the real question-mark glyph when measuring
// and rasterizing, without rewriting the reviewed dialogue or save text.
fn mongolian_shaping_source(source: &str) -> std::borrow::Cow<'_, str> {
    if source.contains('\u{fe16}') { source.replace('\u{fe16}', "?").into() }
    else { source.into() }
}

// Some imported PUA faces expose only NBSP. Reuse that blank glyph for
// ordinary/narrow spaces instead of making measurement fail for a whole line.
fn mongolian_font_glyph(face: &ttf_parser::Face<'_>, character: char) -> Option<ttf_parser::GlyphId> {
    face.glyph_index(character).or_else(|| {
        if matches!(character, ' ' | '\u{00a0}' | '\u{202f}') {
            face.glyph_index('\u{00a0}').or_else(||face.glyph_index(' '))
        } else {None}
    })
}

/// Shapes the complete string and measures the actual glyph outlines.  This is
/// deliberately the same OpenType-aware operation used by modern text engines:
/// standard Unicode Mongolian changes glyphs according to its neighbours, while
/// the legacy LegacyPUA PUA remains one-to-one.  After the UI rotates the line by
/// 90 degrees, these horizontal X measurements are its exact vertical lengths.
fn mongolian_text_ink_metrics(
    source: &str,
    font_size: f32,
    bytes: &[u8],
) -> Option<MongolianInkMetrics> {
    if source.is_empty() {
        return Some(MongolianInkMetrics::default());
    }
    let face = ttf_parser::Face::parse(bytes, 0).ok()?;
    let units_per_em = f32::from(face.units_per_em()).max(1.0);
    let scale = font_size / units_per_em;

    // Legacy LegacyTips text is already encoded as final presentation glyphs.  Its
    // exact outline positions can be accumulated directly, which keeps the
    // per-character typewriter animation inexpensive even on WebAssembly.
    if is_legacy_pua_text(source) || face.glyph_index(' ').is_none() {
        let mut pen_x = 0_i32;
        let mut ink_min = 0_i32;
        let mut ink_max = 0_i32;
        let mut has_ink = false;
        let mut glyph_count = 0;
        for character in source.chars() {
            let glyph = mongolian_font_glyph(&face, character)?;
            if let Some(bounds) = face.glyph_bounding_box(glyph) {
                let left = pen_x + i32::from(bounds.x_min);
                let right = pen_x + i32::from(bounds.x_max);
                if has_ink {
                    ink_min = ink_min.min(left);
                    ink_max = ink_max.max(right);
                } else {
                    ink_min = left;
                    ink_max = right;
                    has_ink = true;
                }
            }
            pen_x += i32::from(face.glyph_hor_advance(glyph).unwrap_or(face.units_per_em()));
            glyph_count += 1;
        }
        if !has_ink {
            ink_max = pen_x;
        }
        return Some(MongolianInkMetrics {
            advance_px: pen_x as f32 * scale,
            ink_min_px: ink_min as f32 * scale,
            ink_max_px: ink_max as f32 * scale,
            ink_length_px: (ink_max - ink_min).max(0) as f32 * scale,
            glyph_count,
        });
    }

    let font = harfrust::FontRef::new(bytes).ok()?;
    let shaper_data = harfrust::ShaperData::new(&font);
    let shaper = shaper_data.shaper(&font).build();
    let mut buffer = harfrust::UnicodeBuffer::new();
    buffer.push_str(&mongolian_shaping_source(source));
    buffer.guess_segment_properties();
    let shaped = shaper.shape(buffer, &[]);
    let mut pen_x = 0_i32;
    let mut ink_min = 0_i32;
    let mut ink_max = 0_i32;
    let mut has_ink = false;
    for (info, position) in shaped.glyph_infos().iter().zip(shaped.glyph_positions()) {
        if let Some(bounds) = face.glyph_bounding_box(ttf_parser::GlyphId(info.glyph_id as u16)) {
            let left = pen_x + position.x_offset + i32::from(bounds.x_min);
            let right = pen_x + position.x_offset + i32::from(bounds.x_max);
            if has_ink {
                ink_min = ink_min.min(left);
                ink_max = ink_max.max(right);
            } else {
                ink_min = left;
                ink_max = right;
                has_ink = true;
            }
        }
        pen_x += position.x_advance;
    }
    if !has_ink {
        ink_min = 0;
        ink_max = pen_x;
    }
    Some(MongolianInkMetrics {
        advance_px: pen_x as f32 * scale,
        ink_min_px: ink_min as f32 * scale,
        ink_max_px: ink_max as f32 * scale,
        ink_length_px: (ink_max - ink_min).max(0) as f32 * scale,
        glyph_count: shaped.len(),
    })
}

#[derive(Clone, Copy)]
struct RasterGlyph {
    id: ttf_parser::GlyphId,
    x: i32,
    y: i32,
}

struct VerticalGlyphPath<'a> {
    path: &'a mut PathBuilder,
    glyph_x: f32,
    glyph_y: f32,
    ink_x_min: f32,
    ink_y_min: f32,
    scale: f32,
    padding: f32,
}

fn vertical_glyph_point(
    x: f32,
    y: f32,
    glyph_x: f32,
    glyph_y: f32,
    ink_x_min: f32,
    ink_y_min: f32,
    scale: f32,
    padding: f32,
) -> (f32, f32) {
    // Match the clockwise text matrix emitted by Word for NotoSansMongolian:
    // the horizontal advance runs from top to bottom, while the font's
    // positive Y axis points to the right.  Using `ink_y_max - y` here mirrors
    // every glyph horizontally even though the column order remains correct.
    (
        (y + glyph_y - ink_y_min) * scale + padding,
        (x + glyph_x - ink_x_min) * scale + padding,
    )
}

impl VerticalGlyphPath<'_> {
    fn point(&self, x: f32, y: f32) -> (f32, f32) {
        vertical_glyph_point(
            x,
            y,
            self.glyph_x,
            self.glyph_y,
            self.ink_x_min,
            self.ink_y_min,
            self.scale,
            self.padding,
        )
    }
}

impl ttf_parser::OutlineBuilder for VerticalGlyphPath<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        let (x, y) = self.point(x, y);
        self.path.move_to(x, y);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let (x, y) = self.point(x, y);
        self.path.line_to(x, y);
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (x1, y1) = self.point(x1, y1);
        let (x, y) = self.point(x, y);
        self.path.quad_to(x1, y1, x, y);
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (x1, y1) = self.point(x1, y1);
        let (x2, y2) = self.point(x2, y2);
        let (x, y) = self.point(x, y);
        self.path.cubic_to(x1, y1, x2, y2, x, y);
    }

    fn close(&mut self) {
        self.path.close();
    }
}

/// Rasterize a complete shaped column as one vector path. Bevy's normal text
/// renderer stores every glyph in a separate atlas cell; after rotating the
/// run, independently antialiased cell edges can leave faint horizontal seams
/// in Mongolian's continuous stem. Filling the union once removes those joins.
pub(crate) fn rasterize_mongolian_column(source: &str, font_size: f32) -> Option<(Image, Vec2)> {
    let bytes=if is_legacy_pua_text(source) {MONGOLIAN_DIALOGUE_FONT_BYTES()} else {MONGOLIAN_WHITE_FONT_BYTES()};
    rasterize_mongolian_column_for_font(source,font_size,bytes,0.)
}

/// Shared dialogue/glossary glyph-union renderer. Extra advance is allowed
/// only at ordinary word spaces; glyph outlines and intra-word joins stay intact.
fn rasterize_mongolian_column_for_font(source: &str, font_size: f32, bytes: &[u8], extra_space_px: f32) -> Option<(Image, Vec2)> {
    let supersample: u32 = 4;
    const PADDING:f32=2.;
    let face = ttf_parser::Face::parse(bytes, 0).ok()?;
    let mut glyphs = Vec::new();
    let mut pen_x = 0_i32;
    let extra_units=(extra_space_px.max(0.) * f32::from(face.units_per_em()) / font_size).round() as i32;

    if is_legacy_pua_text(source) || face.glyph_index(' ').is_none() {
        for character in source.chars() {
            let id = mongolian_font_glyph(&face, character)?;
            glyphs.push(RasterGlyph { id, x: pen_x, y: 0 });
            pen_x += i32::from(face.glyph_hor_advance(id).unwrap_or(face.units_per_em()));
            if character==' ' {pen_x+=extra_units;}
        }
    } else {
        let font = harfrust::FontRef::new(bytes).ok()?;
        let shaper_data = harfrust::ShaperData::new(&font);
        let shaper = shaper_data.shaper(&font).build();
        let mut buffer = harfrust::UnicodeBuffer::new();
        buffer.push_str(&mongolian_shaping_source(source));
        buffer.guess_segment_properties();
        let shaped = shaper.shape(buffer, &[]);
        for (info, position) in shaped.glyph_infos().iter().zip(shaped.glyph_positions()) {
            glyphs.push(RasterGlyph {
                id: ttf_parser::GlyphId(info.glyph_id as u16),
                x: pen_x + position.x_offset,
                y: position.y_offset,
            });
            pen_x += position.x_advance;
            if source[info.cluster as usize..].chars().next()==Some(' ') {pen_x+=extra_units;}
        }
    }

    let mut ink_x_min = i32::MAX;
    let mut ink_x_max = i32::MIN;
    let mut ink_y_min = i32::MAX;
    let mut ink_y_max = i32::MIN;
    for glyph in &glyphs {
        let Some(bounds) = face.glyph_bounding_box(glyph.id) else {
            continue;
        };
        ink_x_min = ink_x_min.min(glyph.x + i32::from(bounds.x_min));
        ink_x_max = ink_x_max.max(glyph.x + i32::from(bounds.x_max));
        ink_y_min = ink_y_min.min(glyph.y + i32::from(bounds.y_min));
        ink_y_max = ink_y_max.max(glyph.y + i32::from(bounds.y_max));
    }
    if ink_x_min > ink_x_max || ink_y_min > ink_y_max {
        return None;
    }

    let scale = font_size / f32::from(face.units_per_em());
    let width = (((ink_y_max - ink_y_min) as f32 * scale) + PADDING * 2.0)
        .ceil()
        .max(1.0) as u32;
    let height = (((ink_x_max - ink_x_min) as f32 * scale) + PADDING * 2.0)
        .ceil()
        .max(1.0) as u32;
    let mut builder = PathBuilder::new();
    for glyph in glyphs {
        let mut outline = VerticalGlyphPath {
            path: &mut builder,
            glyph_x: glyph.x as f32,
            glyph_y: glyph.y as f32,
            ink_x_min: ink_x_min as f32,
            ink_y_min: ink_y_min as f32,
            scale: scale * supersample as f32,
            padding: PADDING * supersample as f32,
        };
        face.outline_glyph(glyph.id, &mut outline);
    }
    let path = builder.finish()?;
    let mut pixmap = Pixmap::new(width * supersample, height * supersample)?;
    let mut paint = Paint::default();
    paint.set_color_rgba8(255, 255, 255, 255);
    paint.anti_alias = true;
    pixmap.fill_path(
        &path,
        &paint,
        FillRule::Winding,
        Transform::identity(),
        None,
    );

    // Downsample the completed union instead of the individual glyphs. Output
    // straight-alpha white because tiny-skia stores premultiplied pixels.
    let source_pixels = pixmap.data();
    let source_width = width * supersample;
    let mut rgba = vec![0_u8; (width * height * 4) as usize];
    for y in 0..height {
        for x in 0..width {
            let mut alpha = 0_u32;
            for sample_y in 0..supersample {
                for sample_x in 0..supersample {
                    let source_index =
                        (((y * supersample + sample_y) * source_width + x * supersample + sample_x)
                            * 4
                            + 3) as usize;
                    alpha += u32::from(source_pixels[source_index]);
                }
            }
            let alpha = (alpha / (supersample * supersample)) as u8;
            let target = ((y * width + x) * 4) as usize;
            rgba[target..target + 4].copy_from_slice(&[255, 255, 255, alpha]);
        }
    }
    let image = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba,
        TextureFormat::Rgba8UnormSrgb,
        // Keep the CPU-side asset as well as the extracted GPU copy.  The
        // dialogue reveal updates these same handles in place; RENDER_WORLD
        // alone drops them from `Assets<Image>` after extraction, so the next
        // glyph update would leave a missing-texture placeholder behind.
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    Some((image, Vec2::new(width as f32, height as f32)))
}

/// A missing localization retains its authored source text. Keep CJK runs
/// upright in the existing Chinese face instead of shaping .notdef boxes in
/// Mongolian White. Pagination and typewriter reveal share this same plan.
#[derive(Debug, PartialEq)]
struct DialogueColumn {
    source: String,
    cjk: bool,
}

fn dialogue_cjk_character(ch: char) -> bool {
    matches!(ch, '\u{2e80}'..='\u{9fff}' | '\u{f900}'..='\u{faff}'
        | '\u{ff01}'..='\u{ffef}' | '\u{20000}'..='\u{323af}')
}

fn dialogue_neutral_character(ch: char) -> bool {
    // These brackets are present in Mongolian White and occur around Mongolian
    // titles. Treating them as Han runs split `title》\u{202f}suffix` even when
    // the shared wrapper correctly kept the no-break space. CJK paragraphs
    // still render their punctuation upright in the CJK run.
    ch.is_whitespace() || ch.is_ascii_punctuation()
        || matches!(ch, '〈' | '〉' | '《' | '》' | '「' | '」' | '『' | '』' | '【' | '】')
}

#[cfg(test)]
fn mongolian_dialogue_columns(source: &str) -> Vec<DialogueColumn> {
    dialogue_columns_at_height(source, MONGOLIAN_DIALOGUE_COLUMN_HEIGHT)
}

fn dialogue_columns_at_height(source: &str, height: f32) -> Vec<DialogueColumn> {
    let usable = mongolian_column_usable_height(height);
    let mut columns = Vec::new();
    for line in source.split('\n') {
        let chars: Vec<_> = line.chars().collect();
        let first_script = chars.iter().find(|ch| !dialogue_neutral_character(**ch))
            .is_some_and(|ch| dialogue_cjk_character(*ch));
        let mut cjk = first_script;
        let mut run = String::new();
        let mut append = |run: &str, cjk: bool| {
            if run.is_empty() { return; }
            if cjk {
                let chars: Vec<_> = run.chars().collect();
                let capacity = (usable / 27.).floor().max(1.) as usize;
                for chunk in chars.chunks(capacity) {
                    columns.push(DialogueColumn { source: chunk.iter().collect(), cjk: true });
                }
            } else {
                let bytes = if is_legacy_pua_text(run) { MONGOLIAN_DIALOGUE_FONT_BYTES() }
                    else { MONGOLIAN_WHITE_FONT_BYTES() };
                let mut wrapped = mongolian_columns_by_width_for_font(run, 27., usable,
                    MONGOLIAN_CHARS_PER_COLUMN, bytes);
                // A script switch is not a word-space deletion. Keep authored
                // edge spaces when a Mongolian run meets an upright CJK run,
                // including partially revealed mixed-script dialogue.
                let edge_space = |ch: char| matches!(ch, ' ' | '\t' | '\r');
                if let Some(first) = wrapped.first_mut() {
                    first.insert_str(0, &run[..run.len() - run.trim_start_matches(edge_space).len()]);
                }
                if let Some(last) = wrapped.last_mut() {
                    last.push_str(&run[run.trim_end_matches(edge_space).len()..]);
                }
                columns.extend(wrapped.into_iter().map(|source| DialogueColumn { source, cjk: false }));
            }
        };
        for ch in chars {
            // Neutral punctuation stays with its surrounding script, including
            // the Mongolian suffix following a closing book-title bracket.
            let next = if dialogue_neutral_character(ch) { cjk }
                else { dialogue_cjk_character(ch) };
            if next != cjk { append(&run, cjk); run.clear(); cjk = next; }
            run.push(ch);
        }
        append(&run, cjk);
    }
    columns
}

#[cfg(test)]
fn mongolian_dialogue_pages(source: &str) -> Vec<String> {
    dialogue_pages_for_layout(source, MONGOLIAN_DIALOGUE_COLUMN_HEIGHT, mongolian_body_capacity(None))
}

fn dialogue_pages_for_layout(source: &str, height: f32, capacity: usize) -> Vec<String> {
    if source.is_empty() { return vec![String::new()]; }
    let columns = dialogue_columns_at_height(source, height);
    if columns.is_empty() { return vec![source.to_string()]; }
    columns.chunks(capacity.max(1))
        // Explicit column boundaries survive the render/reveal pass unchanged.
        .map(|page| page.iter().map(|column| column.source.as_str()).collect::<Vec<_>>().join("\n"))
        .collect()
}

fn spawn_mongolian_columns(
    parent: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    source: &str,
    font_size: f32,
    color: Color,
    max_chars: usize,
    column_height: f32,
    column_width: f32,
) {
    let metric_font = if is_legacy_pua_text(source) {
        MONGOLIAN_DIALOGUE_FONT_BYTES()
    } else {
        MONGOLIAN_UI_FONT_BYTES()
    };
    spawn_mongolian_columns_for_font(
        parent,
        font,
        source,
        font_size,
        color,
        max_chars,
        column_height,
        column_width,
        metric_font,
    );
}

#[allow(clippy::too_many_arguments)]
fn spawn_mongolian_columns_for_font(
    parent: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    source: &str,
    font_size: f32,
    color: Color,
    max_chars: usize,
    column_height: f32,
    column_width: f32,
    metric_font: &[u8],
) {
    let text_box_width = mongolian_column_usable_height(column_height);
    let columns = mongolian_columns_by_width_for_font(
        source,
        font_size,
        text_box_width,
        max_chars,
        metric_font,
    );
    spawn_prepared_mongolian_columns(parent, font, &columns, font_size, color, column_height, column_width, metric_font);
}

#[allow(clippy::too_many_arguments)]
fn spawn_prepared_mongolian_columns(
    parent: &mut ChildSpawnerCommands, font: &Handle<Font>, columns: &[String],
    font_size: f32, color: Color, column_height: f32, column_width: f32, metric_font: &[u8],
) {
    let text_box_width = mongolian_column_usable_height(column_height);
    for column in columns {
        // A single Mongolian word must never be cut in half.  If one word is
        // genuinely taller than the available column, scale just that column
        // enough to contain its measured ink instead of clipping the last glyph.
        let measured = mongolian_text_ink_metrics(&column, font_size, metric_font);
        let fitted_font_size = measured
            .filter(|metrics| metrics.ink_max_px > text_box_width)
            .map(|metrics| font_size * text_box_width / metrics.ink_max_px.max(1.0))
            .unwrap_or(font_size);
        parent
            .spawn((Node {
                width: px(column_width),
                min_width: px(column_width),
                height: px(column_height),
                position_type: PositionType::Relative,
                ..default()
            },))
            .with_child((
                DialogueText,
                    Text::new(column.clone()),
                TextFont {
                    font: font.clone(),
                    font_size: fitted_font_size,
                    ..default()
                },
                TextColor(color),
                TextLayout::new_with_no_wrap(),
                Node {
                    position_type: PositionType::Absolute,
                    left: px((column_width - text_box_width) * 0.5),
                    top: px((column_height - column_width) * 0.5),
                    width: px(text_box_width),
                    height: px(column_width),
                    ..default()
                },
                UiTransform {
                    // Bevy applies UI translation after rotation.  The larger
                    // bottom reserve is therefore represented by an upward Y
                    // shift, while the text box itself remains geometrically
                    // centered before rotation.
                    translation: Val2::px(0.0, mongolian_column_vertical_offset()),
                    rotation: Rot2::degrees(90.0),
                    ..UiTransform::IDENTITY
                },
            ));
    }
}

fn clear_mongolian_raster_images(images: &mut Assets<Image>, state: &mut MongolianRasterState) {
    for handle in state.images.drain(..) {
        images.remove(handle.id());
    }
    state.key.clear();
}

const VERTICAL_LETTER_PAPER: &str = "assets/ui/letter-vertical.png";
const LETTER_COLUMN_HEIGHT: f32 = GAME_REFERENCE_HEIGHT * 0.72;

// Keep the shared CG ID and saved path. Only the displayed paper changes
// when a player switches between vertical Mongolian and horizontal locales.
fn is_letter(session: &Session) -> bool {
    matches!(session.background.as_deref(),
        Some("Assets/GameCG/stage3/letter.png" | "Assets/GameCG/stage3/letter.webp"))
}

fn displayed_background(session: &Session) -> Option<&str> {
    if session.locale == Locale::Mongolian && is_letter(session) {
        Some(VERTICAL_LETTER_PAPER)
    } else {
        session.background.as_deref()
    }
}

fn reading_letter(session: &Session) -> bool {
    session.printer.eq_ignore_ascii_case("Fullscreen") && is_letter(session)
}

fn story_ink(session: &Session) -> Color {
    if reading_letter(session) {
        Color::srgb_u8(59, 39, 25)
    } else {
        dialogue_text_color(session.printer.eq_ignore_ascii_case("Fullscreen"))
    }
}

fn story_column_height(session: &Session) -> f32 {
    if reading_letter(session) { LETTER_COLUMN_HEIGHT } else { MONGOLIAN_DIALOGUE_COLUMN_HEIGHT }
}

fn sync_letter_columns(session: Res<Session>, mut roots: Query<&mut Node, With<MongolianBodyRoot>>) {
    let ruled = session.locale == Locale::Mongolian && reading_letter(&session);
    for mut node in &mut roots {
        if (node.display == Display::Grid) == ruled { continue; }
        if ruled {
            // 18 bays inside a 2.6% border. Leave two bays on either side
            // and center each of the 14 text columns between the printed rules.
            let inset = percent(2.6 + (100.0 - 5.2) * 2.0 / 18.0);
            node.display = Display::Grid;
            node.grid_template_columns = vec![RepeatedGridTrack::fr(LETTER_TEXT_COLUMNS as u16, 1.0)];
            node.justify_items = JustifyItems::Center;
            node.column_gap = px(0.);
            node.left = inset;
            node.right = inset;
            node.top = percent(14);
            node.height = px(LETTER_COLUMN_HEIGHT);
        } else {
            node.display = Display::Flex;
            node.grid_template_columns.clear();
            node.justify_items = JustifyItems::Default;
            node.column_gap = px(MONGOLIAN_BODY_GAP);
            node.left = px(MONGOLIAN_BODY_INSET);
            node.right = px(MONGOLIAN_BODY_INSET);
            node.top = px(29.8 * UNITY_UI_SCALE);
            node.height = px(MONGOLIAN_DIALOGUE_COLUMN_HEIGHT);
        }
    }
}

fn dialogue_text_color(fullscreen: bool) -> Color {
    if fullscreen {
        Color::WHITE
    } else {
        Color::srgb(0.149, 0.333, 0.608)
    }
}

fn rebuild_seamless_mongolian_dialogue(
    commands: &mut Commands,
    root: Entity,
    source: &str,
    fallback_font: Handle<Font>,
    color: Color,
    column_height: f32,
    images: &mut Assets<Image>,
    state: &mut MongolianRasterState,
) {
    let text_box_height = mongolian_column_usable_height(column_height);
    let columns = dialogue_columns_at_height(source, column_height);
    let mut rendered = Vec::with_capacity(columns.len());
    let mut image_count = 0;
    for column in columns {
        if column.cjk {
            rendered.push((None, Vec2::ZERO, Some(column.source)));
            continue;
        }
        let metric_font = if is_legacy_pua_text(&column.source) { MONGOLIAN_DIALOGUE_FONT_BYTES() }
            else { MONGOLIAN_WHITE_FONT_BYTES() };
        let fitted_font_size = mongolian_text_ink_metrics(&column.source, 27.0, metric_font)
            .filter(|metrics| metrics.ink_max_px > text_box_height)
            .map(|metrics| 27.0 * text_box_height / metrics.ink_max_px.max(1.0))
            .unwrap_or(27.0);
        let Some((image, size)) = rasterize_mongolian_column(&column.source, fitted_font_size) else {
            continue;
        };
        // Fallback text has no texture: index only the live raster assets so a
        // mixed-script reveal cannot retain stale or mismatched image handles.
        let index = image_count;
        image_count += 1;
        let handle = if let Some(handle) = state.images.get(index).cloned() {
            if let Some(existing) = images.get_mut(handle.id()) {
                // Mutating the existing asset is the canonical Bevy path and
                // emits `AssetEvent::Modified` without briefly invalidating
                // the handle in the render world.
                *existing = image;
                handle
            } else {
                // Be defensive if a backend has already released the main-
                // world copy: replace the stale handle instead of repeatedly
                // drawing Bevy's missing-texture placeholder.
                let handle = images.add(image);
                state.images[index] = handle.clone();
                handle
            }
        } else {
            let handle = images.add(image);
            state.images.push(handle.clone());
            handle
        };
        rendered.push((Some(handle), size, None));
    }
    while state.images.len() > image_count {
        if let Some(handle) = state.images.pop() {
            images.remove(handle.id());
        }
    }
    commands
        .entity(root)
        .despawn_children()
        .with_children(|parent| {
            for (handle, size, fallback) in rendered {
                parent
                    .spawn((Node {
                        width: px(MONGOLIAN_COLUMN_WIDTH),
                        min_width: px(MONGOLIAN_COLUMN_WIDTH),
                        height: px(column_height),
                        position_type: PositionType::Relative,
                        ..default()
                    },))
                    .with_children(|column| {
                        if let Some(source) = fallback {
                            for (index, ch) in source.chars().enumerate() {
                                column.spawn((Text::new(ch.to_string()),
                                    TextFont { font: fallback_font.clone(), font_size: 27., ..default() },
                                    TextColor(color), TextLayout::new_with_justify(Justify::Center),
                                    Node { position_type: PositionType::Absolute, left: px(0.),
                                        top: px(MONGOLIAN_COLUMN_INK_TOP_PADDING + index as f32 * 27.),
                                        width: px(MONGOLIAN_COLUMN_WIDTH), height: px(27.), ..default() },
                                    Pickable::IGNORE));
                            }
                            return;
                        }
                        column.spawn((
                        // The seamless glyph texture is a white alpha mask;
                        // tint it like ordinary dialogue without reshaping it.
                        ImageNode {
                            color,
                            ..ImageNode::new(handle.expect("rasterized column"))
                        },
                        Node {
                            position_type: PositionType::Absolute,
                            left: px((MONGOLIAN_COLUMN_WIDTH - size.x) * 0.5),
                            top: px(MONGOLIAN_COLUMN_INK_TOP_PADDING),
                            width: px(size.x),
                            height: px(size.y),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ));
                    });
            }
        });
}

fn mongolian_name_uses_mongolian_font(source: &str) -> bool {
    is_legacy_pua_text(source) || source.chars().any(|ch| ('\u{1800}'..='\u{18af}').contains(&ch))
}

// Center the actual shaped ink, not a rotated font's asymmetric line box.
// The same seamless vector rasterizer is already used by dialogue text.
fn rebuild_centered_mongolian_name(
    commands: &mut Commands, root: Entity, source: &str, images: &mut Assets<Image>, fallback_font: Handle<Font>,
) {
    // Untranslated incidental speakers retain their original names. Neither
    // Mongolian face contains Han glyphs; use upright CJK type rather than
    // rasterizing .notdef boxes or inventing a Mongolian translation.
    if !mongolian_name_uses_mongolian_font(source) {
        let characters: Vec<_> = source.chars().filter(|ch| !ch.is_whitespace()).map(|ch| ch.to_string()).collect();
        let font_size = (MONGOLIAN_SPEAKER_COLUMN_HEIGHT / (characters.len().max(1) as f32 * 1.3)).min(25.0);
        let text = characters.join("\n");
        commands.entity(root).despawn_children().with_children(|parent| {
            parent.spawn((Node {
                width: px(MONGOLIAN_COLUMN_WIDTH), min_width: px(MONGOLIAN_COLUMN_WIDTH),
                height: px(MONGOLIAN_SPEAKER_COLUMN_HEIGHT),
                align_items: AlignItems::Center, justify_content: JustifyContent::Center,
                ..default()
            },)).with_child((
                DialogueText, Text::new(text),
                TextFont { font: fallback_font, font_size, ..default() },
                TextColor(dialogue_text_color(false)),
                TextLayout { justify: Justify::Center, ..TextLayout::new_with_no_wrap() },
                Pickable::IGNORE,
            ));
        });
        return;
    }
    let bytes = if is_legacy_pua_text(source) { MONGOLIAN_DIALOGUE_FONT_BYTES() } else { MONGOLIAN_WHITE_FONT_BYTES() };
    let usable = mongolian_column_usable_height(MONGOLIAN_SPEAKER_COLUMN_HEIGHT);
    // Keep all reviewed spaces (including suffix controls); only explicit
    // line separators become ordinary spaces in this single-column surface.
    let column = source.replace("\r\n", " ").replace(['\r', '\n'], " ");
    let fitted = mongolian_text_ink_metrics(&column, 25.0, bytes)
        .map(|m| 25.0 * (usable / m.ink_length_px.max(1.0)).min(1.0)).unwrap_or(25.0);
    let rendered = rasterize_mongolian_column(&column, fitted)
        .map(|(image, size)| (images.add(image), size));
    commands.entity(root).despawn_children().with_children(|parent| {
        for (handle, size) in rendered {
            parent.spawn((Node {
                width: px(MONGOLIAN_COLUMN_WIDTH), min_width: px(MONGOLIAN_COLUMN_WIDTH),
                height: px(MONGOLIAN_SPEAKER_COLUMN_HEIGHT), position_type: PositionType::Relative,
                ..default()
            },)).with_child((
                ImageNode { color: dialogue_text_color(false), ..ImageNode::new(handle) },
                Node {
                    position_type: PositionType::Absolute,
                    left: px((MONGOLIAN_COLUMN_WIDTH - size.x) * 0.5),
                    top: px((MONGOLIAN_SPEAKER_COLUMN_HEIGHT - size.y) * 0.5),
                    width: px(size.x), height: px(size.y), ..default()
                }, Pickable::IGNORE,
            ));
        }
    });
}

fn rebuild_mongolian_columns(
    commands: &mut Commands,
    root: Entity,
    font: Handle<Font>,
    source: String,
    font_size: f32,
    color: Color,
    max_chars: usize,
    column_height: f32,
    column_width: f32,
) {
    commands
        .entity(root)
        .despawn_children()
        .with_children(move |parent| {
            spawn_mongolian_columns(
                parent,
                &font,
                &source,
                font_size,
                color,
                max_chars,
                column_height,
                column_width,
            );
        });
}

#[allow(clippy::too_many_arguments)]
fn handle_actions(
    mut commands: Commands,
    mut q: Query<
        (
            Entity,
            &Interaction,
            &UiAction,
            Option<&DisabledButton>,
            Option<&ButtonPressArmed>,
        ),
        (Changed<Interaction>, With<Button>),
    >,
    mut next: ResMut<NextState<AppState>>,
    mut session: ResMut<Session>,
    library: Res<GameLibrary>,
    store: Res<SaveStore>,
    assets: Res<AssetServer>,
    mut settings_ui: SettingsUiQueries,
    title: Query<Entity, With<TitleRoot>>,
    title_audio: Query<Entity, With<TitleAudio>>,
    state: Res<State<AppState>>,
    bgm: Query<Entity, With<BgmEntity>>,
    mut prefs: ResMut<Preferences>,
    mut reveal: ResMut<TextReveal>,
    mut rollback: ResMut<RollbackHistory>,
    mut text_fonts: Query<(&mut TextFont, Option<&DialogueText>)>,
) {
    // A captured glossary scrollbar owns the entire gesture, including its
    // release. Do not arm a button merely crossed by that mouse/finger.
    if settings_ui.scrollbar.as_ref().is_some_and(|bar| bar.is_active())
        || settings_ui.native_settings_drag.as_ref().is_some_and(|drag| drag.is_active())
        || settings_ui.horizontal_drag.released_drag
        || (settings_ui.horizontal_drag.pointer.is_some() && settings_ui.horizontal_drag.dragged) {
        for (entity, _, _, _, armed) in &mut q {
            if armed.is_some() { commands.entity(entity).remove::<ButtonPressArmed>(); }
        }
        for _ in settings_ui.gallery_actions.read() {}
        for _ in settings_ui.controller_actions.read() {}
        return;
    }
    // Bevy's built-in UI focus system prefers the last mouse position over a
    // concurrent touch position. On hybrid devices (and browser automation)
    // that makes a tap press the button under the stale mouse cursor instead
    // of the button under the finger. Hit-test released touches directly so
    // touch input always uses its own coordinates.
    // The full-screen modal is an input boundary, not merely a painted panel.
    // UI focus may still mark a title button behind an empty part of it as
    // Pressed/Hovered. Reject those ordinary mouse/synthetic-touch actions too.
    let top_modal = settings_ui.modal_nodes.iter()
        .max_by_key(|(_, node)| node.stack_index()).map(|(entity, _)| entity);
    let touch = settings_ui.touches.iter_just_released().next();
    let touch_just_released = touch.is_some();
    let window_scale = settings_ui
        .primary_window
        .single()
        .map(Window::scale_factor)
        .unwrap_or(1.0);
    let touch_action = touch.and_then(|touch| {
        let point = settings_ui.primary_window.single()
            .map(|window| mongolian_tips::canvas_pointer(window, touch.position() * window_scale))
            .unwrap_or(touch.position() * window_scale);
        // Several modal roots can coexist (for example the test menu remains
        // behind the all-tips browser). Only the visually topmost modal may
        // receive the released touch; accepting any modal ancestor lets a
        // drag release activate a hidden button in an older modal.
        settings_ui
            .touch_buttons
            .iter()
            .filter(|(entity, _, node, transform, disabled, visibility)| {
                let inside_modal = if let Some(top_modal) = top_modal {
                    let mut current = *entity;
                    loop {
                        if current == top_modal {
                            break true;
                        }
                        let Ok(parent) = settings_ui.parents.get(current) else {
                            break false;
                        };
                        current = parent.0;
                    }
                } else {
                    true
                };
                inside_modal
                    && disabled.is_none()
                    && visibility.is_none_or(|visibility| visibility.get())
                    && node.contains_point(**transform, point)
            })
            .max_by_key(|(_, _, node, _, _, _)| node.stack_index())
            .map(|(_, action, _, _, _, _)| *action)
    });
    let mut actions = touch_action.into_iter().collect::<Vec<_>>();
    for (entity, interaction, action, disabled, armed) in &mut q {
        let inside_modal = top_modal.is_none_or(|root| {
            let mut current = entity;
            loop {
                if current == root { break true; }
                let Ok(parent) = settings_ui.parents.get(current) else { break false; };
                current = parent.0;
            }
        });
        if !inside_modal {
            if armed.is_some() { commands.entity(entity).remove::<ButtonPressArmed>(); }
            continue;
        }
        match *interaction {
            Interaction::Pressed if disabled.is_none() => {
                if armed.is_none() {
                    commands.entity(entity).insert(ButtonPressArmed);
                }
            }
            Interaction::Hovered
                if disabled.is_none() && armed.is_some() && !touch_just_released =>
            {
                actions.push(*action);
                commands.entity(entity).remove::<ButtonPressArmed>();
            }
            Interaction::None | Interaction::Hovered if armed.is_some() => {
                commands.entity(entity).remove::<ButtonPressArmed>();
            }
            _ => {}
        }
    }
    actions.extend(settings_ui.gallery_actions.read().map(|request| request.0));
    let controller_action = settings_ui.controller_actions.read().fold(None, |first, request| first.or(Some(request.0)));
    if actions.is_empty() { actions.extend(controller_action); }

    for action in actions {
        if !crate::build_mode::test_menu_enabled()
            && matches!(action, UiAction::TitleTestMenu | UiAction::OpenAllTips | UiAction::TestChapter(_)) {
            continue;
        }
        match action {
            UiAction::Pause => {
                if *state.get() == AppState::Playing && settings_ui.modal.is_empty() {
                    session.paused = true;
                    spawn_pause(&mut commands, &assets, session.locale);
                }
            }
            UiAction::ToggleDialogue => {
                if *state.get() == AppState::Playing && settings_ui.modal.is_empty()
                    && session.choices.is_empty() && !session.holding_clean_cg(&library)
                    && !session.inspecting_cg(&library) {
                    session.printer_visible = !session.printer_visible;
                }
            }
            UiAction::NewGame => {
                settings_ui.tips_test.0 = false;
                rollback.snapshots.clear();
                *session = Session::new(session.locale, "Stage1");
                next.set(AppState::Playing)
            }
            UiAction::Continue => {
                for entity in &settings_ui.modal {
                    commands.entity(entity).despawn();
                }
                if let Some(mode) = title_continue_mode(&store, &prefs) {
                    spawn_slots(&mut commands, &assets, mode, 0, &store, session.locale);
                }
            }
            UiAction::TitleTestMenu => {
                settings_ui.tips_test.0 = false;
                mark_all_story_read(&mut prefs, &library, session.locale);
                store.save_preferences(&prefs);
                for entity in &settings_ui.modal {
                    commands.entity(entity).despawn();
                }
                spawn_test_menu(&mut commands, &assets, session.locale, &library);
            }
            UiAction::OpenAllTips => {
                settings_ui.tips_test.0 = true;
                for entity in &settings_ui.modal {
                    commands.entity(entity).despawn();
                }
                let mut preview = if *state.get() == AppState::Title {
                    store.load("quick").unwrap_or_else(|_| session.clone())
                } else {
                    session.clone()
                };
                preview.locale = session.locale;
                unlock_all_tips(&mut preview, &library);
                spawn_tips_gallery(&mut commands, &assets, &library, &preview, 0);
            }
            UiAction::TestChapter(name) => {
                mark_all_story_read(&mut prefs, &library, session.locale);
                store.save_preferences(&prefs);
                rollback.snapshots.clear();
                let locale = session.locale;
                *session = Session::new(locale, name);
                session.advance(&library);
                next.set(AppState::Playing);
                for entity in &settings_ui.modal {
                    commands.entity(entity).despawn();
                }
            }
            UiAction::TitleSettings => {
                for e in &settings_ui.modal {
                    commands.entity(e).despawn();
                }
                spawn_title_settings(&mut commands, &assets, &session, &prefs, SettingsTab::Basic)
            }
            UiAction::TitleCg => {
                *settings_ui.native_gallery = default();
                let saved = gallery_session(state.get(), &store, &session, &prefs);
                spawn_cg_gallery(&mut commands, &assets, &library, &saved, settings_ui.native_gallery.cg_page)
            }
            UiAction::TitleBgm => {
                *settings_ui.native_gallery = default();
                let saved = gallery_session(state.get(), &store, &session, &prefs);
                spawn_bgm_gallery(&mut commands, &assets, &library, &saved, settings_ui.native_gallery.selected, settings_ui.native_gallery.bgm_page)
            }
            UiAction::GalleryTab(mode) => {
                for entity in &settings_ui.modal {
                    commands.entity(entity).despawn();
                }
                let saved = gallery_session(state.get(), &store, &session, &prefs);
                match mode {
                    GalleryMode::Cg => {
                        settings_ui.native_gallery.selected = None;
                        for entity in &bgm {
                            commands.entity(entity).despawn();
                        }
                        #[cfg(target_arch = "wasm32")]
                        stop_web_bgm();
                        if *state.get() == AppState::Title && title_audio.is_empty() {
                            spawn_title_audio(&mut commands, &assets, &prefs);
                        }
                        spawn_cg_gallery(&mut commands, &assets, &library, &saved, settings_ui.native_gallery.cg_page)
                    }
                    GalleryMode::Bgm => {
                        spawn_bgm_gallery(&mut commands, &assets, &library, &saved, settings_ui.native_gallery.selected, settings_ui.native_gallery.bgm_page)
                    }
                }
            }
            UiAction::NativeGalleryPage(mode, page) => {
                if session.locale != Locale::Mongolian { continue; }
                let saved = gallery_session(state.get(), &store, &session, &prefs);
                for entity in &settings_ui.modal { commands.entity(entity).despawn(); }
                match mode {
                    GalleryMode::Cg => {
                        settings_ui.native_gallery.cg_page = page;
                        spawn_cg_gallery(&mut commands, &assets, &library, &saved, page);
                    }
                    GalleryMode::Bgm => {
                        settings_ui.native_gallery.bgm_page = page;
                        spawn_bgm_gallery(&mut commands, &assets, &library, &saved,
                            settings_ui.native_gallery.selected, page);
                    }
                }
            }
            UiAction::ViewCg(index) => {
                let saved = gallery_session(state.get(), &store, &session, &prefs);
                let entries = sorted_cg_entries(&library);
                if let Some((id, path, _)) = entries.get(index)
                    && cg_is_unlocked(&saved, &library, id)
                {
                    for entity in &settings_ui.modal {
                        commands.entity(entity).despawn();
                    }
                    spawn_cg_viewer(&mut commands, &assets, path);
                }
            }
            UiAction::TipsPage(page) => {
                for entity in &settings_ui.modal {
                    commands.entity(entity).despawn();
                }
                let mut saved = if *state.get() == AppState::Title {
                    store.load("quick").unwrap_or_else(|_| session.clone())
                } else {
                    session.clone()
                };
                if *state.get() == AppState::Title {
                    saved.locale = session.locale;
                }
                if settings_ui.tips_test.0 {
                    unlock_all_tips(&mut saved, &library);
                }
                spawn_tips_gallery(&mut commands, &assets, &library, &saved, page)
            }
            UiAction::MongolianTipsScroll(direction) => {
                commands.write_message(mongolian_tips::ScrollRequest(direction));
            }
            UiAction::ViewTip(index, page) => {
                if index != usize::MAX {
                    let mut saved = if *state.get() == AppState::Title {
                        store.load("quick").unwrap_or_else(|_| session.clone())
                    } else {
                        session.clone()
                    };
                    if *state.get() == AppState::Title {
                        saved.locale = session.locale;
                    }
                    if settings_ui.tips_test.0 {
                        unlock_all_tips(&mut saved, &library);
                    }
                    if saved.locale != Locale::Mongolian
                        && let Ok(stage) = settings_ui.tips_stage.single()
                    {
                        // Selection only replaces the right pane. Keep the list,
                        // exact scroll offset, thumb and layout alive across clicks.
                        for entity in &settings_ui.tips_detail {
                            commands.entity(entity).despawn();
                        }
                        commands.entity(stage).with_children(|root| {
                            spawn_standard_tip_content(root, &assets, &library, &saved, index);
                        });
                    } else {
                        for entity in &settings_ui.modal {
                            commands.entity(entity).despawn();
                        }
                        spawn_tip_detail(&mut commands, &assets, &library, &saved, index, page);
                    }
                }
            }
            UiAction::ExitCredits => {
                next.set(AppState::Title);
            }
            UiAction::Exit => {
                #[cfg(not(target_os = "ios"))]
                commands.write_message(AppExit::Success);
            }
            UiAction::Advance => {
                if session.finished && settings_ui.modal.is_empty() {
                    if session.script_name.eq_ignore_ascii_case("stage3") && !crate::build_mode::is_demo() {
                        next.set(AppState::Credits);
                    } else if should_prompt_demo_store(
                        crate::build_mode::is_demo(),
                        crate::build_mode::external_store_url_enabled(),
                        crate::build_mode::project_store_url(),
                    ) {
                        session.paused = true;
                        spawn_confirmation(
                            &mut commands,
                            &assets,
                            session.locale,
                            ConfirmationAction::OpenStoreUrl,
                            ConfirmationReturn::Title,
                        );
                    } else {
                        next.set(AppState::Title);
                    }
                    continue;
                }
                if settings_ui.modal.is_empty() && !session.paused && !session.choices.len().gt(&0)
                {
                    if !session.printer_visible {
                        resume_hidden_frame(&mut session, &library);
                    } else if !reveal.complete() {
                        reveal.visible = reveal.total();
                    } else if reveal.next_page() {
                        // Continue the same long Mongolian line on its next
                        // panel before advancing the mn-adv instruction.
                    } else {
                        if mark_current_read(&mut prefs, &session) {
                            store.save_preferences(&prefs);
                        }
                        push_rollback_snapshot(&mut rollback, &session);
                        session.advance(&library);
                        autosave_line(&store, &session, &rollback);
                    }
                }
            }
            UiAction::Choice(i) => {
                if mark_current_read(&mut prefs, &session) {
                    store.save_preferences(&prefs);
                }
                push_rollback_snapshot(&mut rollback, &session);
                session.choose(i, &library);
                autosave_line(&store, &session, &rollback);
            }
            UiAction::Auto => toggle_playback_control(&mut session, ControlToggle::Auto),
            UiAction::Skip => toggle_playback_control(&mut session, ControlToggle::Skip),
            UiAction::QuickSave => {
                if rotate_quick_save(&store, &session_with_rollback(&session, &rollback)).is_ok() {
                    commands.write_message(QuickSaveAvailabilityChanged(true));
                    prefs.last_save_was_quick = true;
                    store.save_preferences(&prefs);
                    commands.write_message(ToastRequest::info(ui(
                        session.locale,
                        "快速保存完成",
                        "クイックセーブしました",
                        "ᠲᠦᠷᠭᠡᠨ ᠬᠠᠳᠠᠭᠠᠯᠠᠪᠠ",
                    )));
                } else {
                    commands.write_message(ToastRequest::error(ui(
                        session.locale,
                        "快速保存失败",
                        "クイックセーブに失敗しました",
                        "ᠲᠦᠷᠭᠡᠨ ᠬᠠᠳᠠᠭᠠᠯᠠᠵᠤ ᠴᠢᠳᠠᠭᠰᠠᠨ ᠦᠭᠡᠢ",
                    )));
                }
            }
            UiAction::QuickLoad | UiAction::QuickLoadSlot(_) => {
                let key = match action {
                    UiAction::QuickLoadSlot(index) => quick_save_key(index),
                    _ => quick_save_key(1),
                };
                if let Ok(mut loaded) = store.load(&key) {
                    if !prepare_loaded_english_locale(&mut loaded, prefs.locale, &library) {
                        commands.write_message(ToastRequest::error(ui(prefs.locale, "读取失败", "ロードに失敗しました", "LOAD FAILED")));
                        continue;
                    }
                    restore_saved_rollback(&mut rollback, &mut loaded, prefs.locale, &library);
                    loaded.paused = false;
                    // UI language is a global preference in mn-adv; loading
                    // a save made under another locale must not replace it.
                    loaded.locale = prefs.locale;
                    refresh_saved_localized_speakers(&mut loaded, &library);
                    loaded.repair_missing_background(&library);
                    loaded.restore_audio_after_load(&library);
                    *session = loaded;
                    let ui_font = assets.load(ui_font(session.locale));
                    let story_font = assets.load(dialogue_font(session.locale));
                    for (mut text_font, dialogue) in &mut text_fonts {
                        text_font.font = if dialogue.is_some() {
                            story_font.clone()
                        } else {
                            ui_font.clone()
                        };
                    }
                    for e in &settings_ui.modal {
                        commands.entity(e).despawn();
                    }
                    if load_enters_playing_from(*state.get()) {
                        next.set(AppState::Playing);
                    } else {
                        spawn_loading_overlay(
                            &mut commands,
                            &assets,
                            SCENE_TRANSITION_DURATION,
                            false,
                        );
                    }
                    commands.write_message(ToastRequest::info(ui(
                        session.locale,
                        "快速读取完成",
                        "クイックロードしました",
                        "ᠲᠦᠷᠭᠡᠨ ᠠᠴᠢᠶᠠᠯᠠᠪᠠ",
                    )));
                } else {
                    commands.write_message(ToastRequest::warning(ui(
                        session.locale,
                        "没有可读取的快速存档",
                        "クイックセーブがありません",
                        "ᠲᠦᠷᠭᠡᠨ ᠬᠠᠳᠠᠭᠠᠯᠤᠭᠰᠠᠨ ᠹᠠᠢᠯ ᠦᠭᠡᠢ",
                    )));
                }
            }
            UiAction::SaveMenu => {
                for e in &settings_ui.modal {
                    commands.entity(e).despawn();
                }
                spawn_slots(
                    &mut commands,
                    &assets,
                    SaveLoadMode::Save,
                    0,
                    &store,
                    session.locale,
                )
            }
            UiAction::LoadMenu => {
                for e in &settings_ui.modal {
                    commands.entity(e).despawn();
                }
                spawn_slots(
                    &mut commands,
                    &assets,
                    SaveLoadMode::Load,
                    0,
                    &store,
                    session.locale,
                )
            }
            UiAction::QuickLoadMenu => {
                for e in &settings_ui.modal {
                    commands.entity(e).despawn();
                }
                spawn_slots(
                    &mut commands,
                    &assets,
                    SaveLoadMode::QuickLoad,
                    0,
                    &store,
                    session.locale,
                )
            }
            UiAction::SaveLoadPage(mode, page) => {
                for e in &settings_ui.modal {
                    commands.entity(e).despawn();
                }
                spawn_slots(&mut commands, &assets, mode, page, &store, session.locale)
            }
            UiAction::Backlog => {
                for e in &settings_ui.modal {
                    commands.entity(e).despawn();
                }
                spawn_backlog(&mut commands, &assets, &session, &rollback)
            }
            UiAction::RollbackToHistory(history_len) => {
                let Some(position) = rollback_snapshot_position(&rollback, history_len) else {
                    continue;
                };
                rollback.snapshots.truncate(position + 1);
                let Some(restored) = rollback.snapshots.pop_back() else {
                    continue;
                };
                restore_rollback_session(&mut session, restored, &library);
                for entity in &settings_ui.modal {
                    commands.entity(entity).despawn();
                }
                spawn_rollback_indicator(&mut commands, &assets);
            }
            UiAction::OpenTips => {
                settings_ui.tips_test.0 = false;
                for entity in &settings_ui.modal {
                    commands.entity(entity).despawn();
                }
                spawn_tips_gallery(&mut commands, &assets, &library, &session, 0)
            }
            UiAction::CloseModal => {
                settings_ui.tips_test.0 = false;
                session.paused = false;
                for e in &settings_ui.modal {
                    commands.entity(e).despawn();
                }
                if session.pending_iap_gate.take().is_some() && *state.get() == AppState::Playing {
                    next.set(AppState::Title);
                    continue;
                }
                if *state.get() == AppState::Title {
                    for entity in &bgm {
                        commands.entity(entity).despawn();
                    }
                    #[cfg(target_arch = "wasm32")]
                    stop_web_bgm();
                    if title_audio.is_empty() {
                        spawn_title_audio(&mut commands, &assets, &prefs);
                    }
                }
            }
            UiAction::DismissPaywall => {
                settings_ui.tips_test.0 = false;
                session.pending_iap_gate = None;
                session.paused = false;
                for e in &settings_ui.modal {
                    commands.entity(e).despawn();
                }
                if *state.get() == AppState::Playing {
                    next.set(AppState::Title);
                }
            }
            UiAction::PurchaseProduct(product_id) => {
                if crate::build_mode::iap_paywall_enabled() && !settings_ui.iap.busy {
                    settings_ui.iap.request_purchase(product_id);
                }
            }
            UiAction::RestorePurchases => {
                if crate::build_mode::iap_paywall_enabled() && !settings_ui.iap.busy {
                    settings_ui.iap.request_restore();
                }
            }
            UiAction::SettingsTab(tab) => {
                for e in &settings_ui.modal {
                    commands.entity(e).despawn();
                }
                spawn_title_settings(&mut commands, &assets, &session, &prefs, tab);
            }
            UiAction::ToTitle => {
                for entity in &settings_ui.modal {
                    commands.entity(entity).despawn();
                }
                spawn_confirmation(
                    &mut commands,
                    &assets,
                    session.locale,
                    ConfirmationAction::ToTitle,
                    ConfirmationReturn::Gameplay,
                );
            }
            UiAction::Confirm(action) => {
                for entity in &settings_ui.modal {
                    commands.entity(entity).despawn();
                }
                match action {
                    ConfirmationAction::ToTitle => {
                        session.paused = false;
                        next.set(AppState::Title);
                    }
                    ConfirmationAction::OpenStoreUrl => {
                        let _ = crate::build_mode::open_external_url(
                            crate::build_mode::project_store_url(),
                        );
                        session.paused = false;
                        next.set(AppState::Title);
                    }
                    ConfirmationAction::OverwriteSave { slot, page } => {
                        let paused = session.paused;
                        session.paused = false;
                        let saved = store.save(&format!("slot{slot}"), &session_with_rollback(&session, &rollback)).is_ok();
                        if saved {
                            prefs.last_save_was_quick = false;
                            store.save_preferences(&prefs);
                        }
                        session.paused = paused;
                        spawn_slots(
                            &mut commands,
                            &assets,
                            SaveLoadMode::Save,
                            page,
                            &store,
                            session.locale,
                        );
                        commands.write_message(save_toast(session.locale, saved));
                    }
                }
            }
            UiAction::CancelConfirmation(return_to) => {
                for entity in &settings_ui.modal {
                    commands.entity(entity).despawn();
                }
                match return_to {
                    ConfirmationReturn::Gameplay => session.paused = false,
                    ConfirmationReturn::Title => {
                        session.paused = false;
                        next.set(AppState::Title);
                    }
                    ConfirmationReturn::SavePage(page) => spawn_slots(
                        &mut commands,
                        &assets,
                        SaveLoadMode::Save,
                        page,
                        &store,
                        session.locale,
                    ),
                }
            }
            UiAction::Save(i) => {
                for e in &settings_ui.modal {
                    commands.entity(e).despawn();
                }
                let page = manual_save_page(i);
                if store.load(&format!("slot{i}")).is_ok() {
                    spawn_confirmation(
                        &mut commands,
                        &assets,
                        session.locale,
                        ConfirmationAction::OverwriteSave { slot: i, page },
                        ConfirmationReturn::SavePage(page),
                    );
                } else {
                    let paused = session.paused;
                    session.paused = false;
                    let saved = store.save(&format!("slot{i}"), &session_with_rollback(&session, &rollback)).is_ok();
                    if saved {
                        prefs.last_save_was_quick = false;
                        store.save_preferences(&prefs);
                    }
                    session.paused = paused;
                    spawn_slots(
                        &mut commands,
                        &assets,
                        SaveLoadMode::Save,
                        page,
                        &store,
                        session.locale,
                    );
                    commands.write_message(save_toast(session.locale, saved));
                }
            }
            UiAction::Load(i) => {
                if let Ok(mut loaded) = store.load(&format!("slot{i}")) {
                    if !prepare_loaded_english_locale(&mut loaded, prefs.locale, &library) {
                        commands.write_message(ToastRequest::error(ui(prefs.locale, "读取失败", "ロードに失敗しました", "LOAD FAILED")));
                        continue;
                    }
                    restore_saved_rollback(&mut rollback, &mut loaded, prefs.locale, &library);
                    loaded.paused = false;
                    loaded.locale = prefs.locale;
                    refresh_saved_localized_speakers(&mut loaded, &library);
                    loaded.repair_missing_background(&library);
                    loaded.restore_audio_after_load(&library);
                    *session = loaded;
                    let ui_font = assets.load(ui_font(session.locale));
                    let story_font = assets.load(dialogue_font(session.locale));
                    for (mut text_font, dialogue) in &mut text_fonts {
                        text_font.font = if dialogue.is_some() {
                            story_font.clone()
                        } else {
                            ui_font.clone()
                        };
                    }
                    for e in &settings_ui.modal {
                        commands.entity(e).despawn();
                    }
                    if load_enters_playing_from(*state.get()) {
                        next.set(AppState::Playing);
                    } else {
                        spawn_loading_overlay(
                            &mut commands,
                            &assets,
                            SCENE_TRANSITION_DURATION,
                            false,
                        );
                    }
                    commands.write_message(ToastRequest::info(ui(
                        session.locale,
                        "读取完成",
                        "ロードしました",
                        "ᠠᠴᠢᠶᠠᠯᠠᠪᠠ",
                    )));
                } else {
                    commands.write_message(ToastRequest::error(ui(
                        session.locale,
                        "读取失败",
                        "ロードに失敗しました",
                        "ᠠᠴᠢᠶᠠᠯᠠᠵᠤ ᠴᠢᠳᠠᠭᠰᠠᠨ ᠦᠭᠡᠢ",
                    )));
                }
            }
            UiAction::ToggleSettingsDropdown(dropdown) => {
                if !crate::build_mode::live2d_settings_enabled()
                    && dropdown == SettingsDropdown::Live2d
                {
                    continue;
                }
                if !crate::build_mode::desktop_display_settings_enabled()
                    && matches!(
                        dropdown,
                        SettingsDropdown::WindowMode
                            | SettingsDropdown::Resolution
                            | SettingsDropdown::Quality
                    )
                {
                    continue;
                }
                let already_open = settings_ui
                    .settings_dropdown
                    .iter()
                    .any(|(_, open)| open.0 == dropdown);
                for (entity, _) in &settings_ui.settings_dropdown {
                    commands.entity(entity).despawn();
                }
                if !already_open
                    && let Ok(root) = settings_ui
                        .settings_stage
                        .single()
                        .or_else(|_| settings_ui.modal.single())
                {
                    spawn_settings_dropdown(
                        &mut commands,
                        root,
                        &assets,
                        session.locale,
                        &prefs,
                        dropdown,
                    );
                }
            }
            UiAction::ChangeLocale | UiAction::SelectLocale(_) => {
                let selected = match action {
                    UiAction::SelectLocale(locale) => locale,
                    _ => session.locale.next(),
                };
                for (entity, _) in &settings_ui.settings_dropdown {
                    commands.entity(entity).despawn();
                }
                if selected == session.locale {
                    continue;
                }
                if !session.switch_locale(selected, &library) { continue; }
                for snapshot in &mut rollback.snapshots {
                    snapshot.switch_locale(selected, &library);
                }
                prefs.locale = session.locale;
                prefs.locale_selected = true;
                prefs.locale_default_version = CURRENT_LOCALE_DEFAULT_VERSION;
                store.save_preferences(&prefs);
                let ui_font = assets.load(ui_font(session.locale));
                let story_font = assets.load(dialogue_font(session.locale));
                for (mut text_font, dialogue) in &mut text_fonts {
                    text_font.font = if dialogue.is_some() {
                        story_font.clone()
                    } else {
                        ui_font.clone()
                    };
                }
                for e in &settings_ui.modal {
                    commands.entity(e).despawn();
                }
                if *state.get() == AppState::Title {
                    for e in &title {
                        commands.entity(e).despawn();
                    }
                    spawn_title_content(&mut commands, &assets, &prefs, &store);
                }
                spawn_title_settings(&mut commands, &assets, &session, &prefs, SettingsTab::Basic);
            }
            UiAction::TextSpeed(direction) => {
                prefs.text_speed = stepped(prefs.text_speed, direction, 20.0, 120.0, 10.0);
                refresh_settings(
                    &mut commands,
                    &assets,
                    &settings_ui.modal,
                    &session,
                    &prefs,
                    &store,
                    SettingsTab::Text,
                );
            }
            UiAction::AutoDelay(direction) => {
                prefs.auto_delay = stepped(prefs.auto_delay, direction, 0.5, 5.0, 0.5);
                refresh_settings(
                    &mut commands,
                    &assets,
                    &settings_ui.modal,
                    &session,
                    &prefs,
                    &store,
                    SettingsTab::Text,
                );
            }
            UiAction::MasterVolume(direction) => {
                prefs.master_volume = stepped(prefs.master_volume, direction, 0.0, 1.0, 0.1);
                refresh_settings(
                    &mut commands,
                    &assets,
                    &settings_ui.modal,
                    &session,
                    &prefs,
                    &store,
                    SettingsTab::Sound,
                );
            }
            UiAction::BgmVolume(direction) => {
                prefs.bgm_volume = stepped(prefs.bgm_volume, direction, 0.0, 1.0, 0.1);
                refresh_settings(
                    &mut commands,
                    &assets,
                    &settings_ui.modal,
                    &session,
                    &prefs,
                    &store,
                    SettingsTab::Sound,
                );
            }
            UiAction::SfxVolume(direction) => {
                prefs.sfx_volume = stepped(prefs.sfx_volume, direction, 0.0, 1.0, 0.1);
                refresh_settings(
                    &mut commands,
                    &assets,
                    &settings_ui.modal,
                    &session,
                    &prefs,
                    &store,
                    SettingsTab::Sound,
                );
            }
            UiAction::ToggleFullscreen => {
                if !crate::build_mode::desktop_display_settings_enabled() {
                    continue;
                }
                prefs.fullscreen = !prefs.fullscreen;
                refresh_settings(
                    &mut commands,
                    &assets,
                    &settings_ui.modal,
                    &session,
                    &prefs,
                    &store,
                    SettingsTab::Basic,
                );
            }
            UiAction::SetFullscreen(fullscreen) => {
                for (entity, _) in &settings_ui.settings_dropdown {
                    commands.entity(entity).despawn();
                }
                if !crate::build_mode::desktop_display_settings_enabled()
                    || prefs.fullscreen == fullscreen
                {
                    continue;
                }
                prefs.fullscreen = fullscreen;
                refresh_settings(
                    &mut commands,
                    &assets,
                    &settings_ui.modal,
                    &session,
                    &prefs,
                    &store,
                    SettingsTab::Basic,
                );
            }
            UiAction::SetResolution(index) => {
                for (entity, _) in &settings_ui.settings_dropdown {
                    commands.entity(entity).despawn();
                }
                let index = index.min(RESOLUTIONS.len() - 1);
                if !crate::build_mode::desktop_display_settings_enabled()
                    || prefs.resolution_index == index
                {
                    continue;
                }
                prefs.resolution_index = index;
                refresh_settings(
                    &mut commands,
                    &assets,
                    &settings_ui.modal,
                    &session,
                    &prefs,
                    &store,
                    SettingsTab::Basic,
                );
            }
            UiAction::SetQuality(index) => {
                for (entity, _) in &settings_ui.settings_dropdown {
                    commands.entity(entity).despawn();
                }
                let index = index.min(5);
                if !crate::build_mode::desktop_display_settings_enabled()
                    || prefs.quality_index == index
                {
                    continue;
                }
                prefs.quality_index = index;
                refresh_settings(
                    &mut commands,
                    &assets,
                    &settings_ui.modal,
                    &session,
                    &prefs,
                    &store,
                    SettingsTab::Basic,
                );
            }
            UiAction::SetLive2d(enabled) => {
                if !crate::build_mode::live2d_settings_enabled() {
                    for (entity, _) in &settings_ui.settings_dropdown {
                        commands.entity(entity).despawn();
                    }
                    continue;
                }
                if prefs.live2d_enabled == enabled {
                    for (entity, _) in &settings_ui.settings_dropdown {
                        commands.entity(entity).despawn();
                    }
                    continue;
                }
                prefs.live2d_enabled = enabled;
                refresh_settings(&mut commands, &assets, &settings_ui.modal,
                    &session, &prefs, &store, SettingsTab::Basic);
            }
            UiAction::SetSkipMode(skip_mode) => {
                for (entity, _) in &settings_ui.settings_dropdown {
                    commands.entity(entity).despawn();
                }
                if prefs.skip_mode == skip_mode {
                    continue;
                }
                prefs.skip_mode = skip_mode;
                refresh_settings(
                    &mut commands,
                    &assets,
                    &settings_ui.modal,
                    &session,
                    &prefs,
                    &store,
                    SettingsTab::Text,
                );
            }
            UiAction::SetFontSize(index) => {
                for (entity, _) in &settings_ui.settings_dropdown {
                    commands.entity(entity).despawn();
                }
                let index = index.min(3);
                if prefs.font_size_index == index {
                    continue;
                }
                prefs.font_size_index = index;
                refresh_settings(
                    &mut commands,
                    &assets,
                    &settings_ui.modal,
                    &session,
                    &prefs,
                    &store,
                    SettingsTab::Text,
                );
            }
            UiAction::SetControllerGlyphs(style) => {
                for (entity, _) in &settings_ui.settings_dropdown {
                    commands.entity(entity).despawn();
                }
                if prefs.controller_glyphs == style {
                    continue;
                }
                prefs.controller_glyphs = style;
                refresh_settings(
                    &mut commands,
                    &assets,
                    &settings_ui.modal,
                    &session,
                    &prefs,
                    &store,
                    SettingsTab::Controller,
                );
            }
            UiAction::SetControllerConfirm(mode) => {
                for (entity, _) in &settings_ui.settings_dropdown {
                    commands.entity(entity).despawn();
                }
                if prefs.controller_confirm == mode {
                    continue;
                }
                prefs.controller_confirm = mode;
                refresh_settings(
                    &mut commands,
                    &assets,
                    &settings_ui.modal,
                    &session,
                    &prefs,
                    &store,
                    SettingsTab::Controller,
                );
            }
            UiAction::SetControllerPrompts(enabled) => {
                for (entity, _) in &settings_ui.settings_dropdown {
                    commands.entity(entity).despawn();
                }
                if prefs.controller_prompts_enabled == enabled {
                    continue;
                }
                prefs.controller_prompts_enabled = enabled;
                refresh_settings(
                    &mut commands,
                    &assets,
                    &settings_ui.modal,
                    &session,
                    &prefs,
                    &store,
                    SettingsTab::Controller,
                );
            }
            UiAction::SetTvSafeZone(zone) => {
                for (entity, _) in &settings_ui.settings_dropdown {
                    commands.entity(entity).despawn();
                }
                if prefs.tv_safe_zone == zone {
                    continue;
                }
                prefs.tv_safe_zone = zone;
                refresh_settings(
                    &mut commands,
                    &assets,
                    &settings_ui.modal,
                    &session,
                    &prefs,
                    &store,
                    SettingsTab::Controller,
                );
            }
            UiAction::PreviewBgm(i) => {
                let saved = gallery_session(state.get(), &store, &session, &prefs);
                let tracks = sorted_bgm_tracks(&library, session.locale);
                let Some((id, path, _)) = tracks.get(i) else { continue; };
                if path.is_empty() || !bgm_is_unlocked(&saved, &library, id) { continue; }
                settings_ui.native_gallery.selected = Some(i);
                settings_ui.native_gallery.bgm_page = i / mongolian_gallery::MUSIC_PER_PAGE;
                for entity in &title_audio {
                    commands.entity(entity).despawn();
                }
                #[cfg(target_arch = "wasm32")]
                stop_web_title_audio();
                for e in &bgm {
                    commands.entity(e).despawn();
                }
                #[cfg(target_arch = "wasm32")]
                {
                    play_web_bgm(path, prefs.master_volume * prefs.bgm_volume);
                    commands.spawn(BgmEntity {
                        path: path.clone(),
                        fade_elapsed: 0.0,
                        fade_duration: 0.0,
                        fading_out: false,
                    });
                }
                #[cfg(not(target_arch = "wasm32"))]
                commands.spawn((
                    BgmEntity {
                        path: path.clone(),
                        fade_elapsed: 0.0,
                        fade_duration: 0.0,
                        fading_out: false,
                    },
                    AudioPlayer::new(assets.load(path.clone())),
                    PlaybackSettings {
                        volume: Volume::Linear(prefs.master_volume * prefs.bgm_volume),
                        ..PlaybackSettings::LOOP
                    },
                ));
                for entity in &settings_ui.modal {
                    commands.entity(entity).despawn();
                }
                // Redraw with the same merged unlocks that authorized playback.
                spawn_bgm_gallery(&mut commands, &assets, &library, &saved, Some(i), settings_ui.native_gallery.bgm_page);
            }
        }
    }
}

fn keyboard_input(
    keys: Res<ButtonInput<KeyCode>>,
    controller: Res<controller::ControllerState>,
    mut session: ResMut<Session>,
    library: Res<GameLibrary>,
    store: Res<SaveStore>,
    mut commands: Commands,
    assets: Res<AssetServer>,
    modal: Query<Entity, With<ModalRoot>>,
    state: Res<State<AppState>>,
    mut next: ResMut<NextState<AppState>>,
    mut reveal: ResMut<TextReveal>,
    mut held_skip: ResMut<HeldSkip>,
    mut rollback: ResMut<RollbackHistory>,
    mut prefs: ResMut<Preferences>,
) {
    if *state.get() != AppState::Playing {
        return;
    }
    let fast_forward_pressed = key_pressed(&keys, &FAST_FORWARD_KEYS) || controller.held_skip;
    if fast_forward_pressed && held_skip.restore.is_none() && modal.is_empty() && !session.paused {
        held_skip.restore = Some(session.skip);
        session.skip = true;
    } else if !fast_forward_pressed && let Some(restore) = held_skip.restore.take() {
        session.skip = restore;
    }

    if key_just_pressed(&keys, &PAUSE_KEYS) {
        if modal.is_empty() {
            session.paused = true;
            spawn_pause(&mut commands, &assets, session.locale)
        } else {
            session.paused = false;
            for e in &modal {
                commands.entity(e).despawn();
            }
        }
        return;
    }

    if keys.just_pressed(KeyCode::KeyA) && modal.is_empty() && !session.paused {
        session.auto = !session.auto;
    }
    if keys.just_pressed(KeyCode::Tab)
        && modal.is_empty()
        && !session.paused
        && held_skip.restore.is_none()
    {
        session.skip = !session.skip;
    }
    if keys.just_pressed(KeyCode::KeyL) && modal.is_empty() && !session.paused {
        spawn_backlog(&mut commands, &assets, &session, &rollback);
        return;
    }
    if key_just_pressed(&keys, &CONTINUE_KEYS) {
        if modal.is_empty() && session.choices.is_empty() {
            if !session.printer_visible {
                resume_hidden_frame(&mut session, &library);
            } else if !reveal.complete() {
                reveal.visible = reveal.total();
            } else if reveal.next_page() {
                // Continue the current long Mongolian line first.
            } else {
                if mark_current_read(&mut prefs, &session) {
                    store.save_preferences(&prefs);
                }
                push_rollback_snapshot(&mut rollback, &session);
                session.advance(&library);
                autosave_line(&store, &session, &rollback);
            }
        }
    }
    if keys.just_pressed(KeyCode::KeyS) && keys.pressed(KeyCode::ControlLeft) {
        let _ = store.save("slot1", &session_with_rollback(&session, &rollback));
        prefs.last_save_was_quick = false;
        store.save_preferences(&prefs);
    }
    if session.finished && key_just_pressed(&keys, &CONTINUE_KEYS) {
        next.set(AppState::Title)
    }
}

fn key_just_pressed(keys: &ButtonInput<KeyCode>, bindings: &[KeyCode]) -> bool {
    bindings.iter().any(|key| keys.just_pressed(*key))
}

fn key_pressed(keys: &ButtonInput<KeyCode>, bindings: &[KeyCode]) -> bool {
    bindings.iter().any(|key| keys.pressed(*key))
}

// Keep browser storage bounded (18 rolling quick slots), without serializing
// the growing backlog once per snapshot or nesting prior save timelines.
const SAVED_ROLLBACK_CAPACITY: usize = 64;

fn autosave_line(store: &SaveStore, session: &Session, history: &RollbackHistory) {
    // @save rotates the previous slot in sync_command_save this same frame.
    // Don't first overwrite it with a duplicate carrying pending_save=true.
    if !session.pending_save {
        let _ = store.save("quick", &session_with_rollback(session, history));
    }
}

fn session_with_rollback(session: &Session, history: &RollbackHistory) -> Session {
    let mut saved = session.clone();
    saved.saved_rollback = history.snapshots.iter().rev()
        .take(SAVED_ROLLBACK_CAPACITY).collect::<Vec<_>>().into_iter().rev()
        .map(|snapshot| {
            let mut state = snapshot.clone();
            let history_len = state.history.len();
            let shared_history = history_len <= session.history.len()
                && state.history.iter().zip(&session.history)
                    .all(|(a, b)| a.speaker == b.speaker && a.text == b.text);
            if shared_history { state.history.clear(); }
            state.saved_rollback.clear();
            state.pending_bgm = None;
            state.pending_sfx = None;
            state.pending_sfx_events.clear();
            state.pending_tip_notifications.clear();
            state.pending_save = false;
            crate::model::SavedRollback { state: Box::new(state), history_len, shared_history }
        }).collect();
    saved
}

fn refresh_saved_localized_speakers(saved: &mut Session, library: &GameLibrary) {
    if matches!(saved.locale, Locale::Mongolian | Locale::Japanese | Locale::English | Locale::Russian) {
        // Old saves cached the untranslated Chinese actor ID as their display
        // name. Refresh only that name, never replay a line or alter choices.
        // Already translated names are not actor IDs and remain unchanged.
        saved.speaker = saved.speaker.as_deref().map(|name| library.speaker_name(saved.locale, name));
    }
    if saved.locale == Locale::Japanese {
        // Backlog entries cache display names too. Do not translate dialogue,
        // replay a command, or change the source speaker IDs in the scripts.
        for line in &mut saved.history {
            line.speaker = line.speaker.as_deref().map(|name| library.speaker_name(saved.locale, name));
        }
    }
}

/// Translate the currently displayed line/choices on cross-language loading,
/// and reject later-chapter saves in the English-only-first-chapter preview.
/// Existing non-English load behavior is deliberately unchanged.
fn prepare_loaded_english_locale(saved: &mut Session, locale: Locale, library: &GameLibrary) -> bool {
    if !locale.uses_reviewed_chapter() && !saved.locale.uses_reviewed_chapter() { return true; }
    library.script(locale, &saved.script_name).is_some() && saved.switch_locale(locale, library)
}

fn restore_saved_rollback(history: &mut RollbackHistory, saved: &mut Session, locale: Locale, library: &GameLibrary) {
    history.snapshots.clear();
    let entries = std::mem::take(&mut saved.saved_rollback);
    for entry in entries.into_iter().rev().take(SAVED_ROLLBACK_CAPACITY).collect::<Vec<_>>().into_iter().rev() {
        if entry.shared_history && entry.history_len > saved.history.len() { continue; }
        let mut snapshot = *entry.state;
        snapshot.saved_rollback.clear();
        if entry.shared_history { snapshot.history = saved.history[..entry.history_len].to_vec(); }
        if !snapshot.switch_locale(locale, library) { continue; }
        refresh_saved_localized_speakers(&mut snapshot, library);
        history.snapshots.push_back(snapshot);
    }
}

fn push_rollback_snapshot(history: &mut RollbackHistory, session: &Session) {
    if history.snapshots.len() >= ROLLBACK_CAPACITY {
        history.snapshots.pop_front();
    }
    let mut snapshot = session.clone();
    snapshot.saved_rollback.clear();
    snapshot.pending_tip_notifications.clear();
    history.snapshots.push_back(snapshot);
}

fn current_read_position(session: &Session) -> Option<String> {
    (!session.text.is_empty() && !session.finished).then(|| {
        format!(
            "{}:{}",
            session.script_name.to_ascii_lowercase(),
            session.ip
        )
    })
}

fn legacy_read_position(session: &Session) -> Option<String> {
    (!session.text.is_empty() && !session.finished)
        .then(|| format!("{}:{}", session.script_name, session.ip))
}

fn mark_all_story_read(prefs: &mut Preferences, library: &GameLibrary, locale: Locale) -> usize {
    let positions = library.all_read_positions(locale);
    let count = positions.len();
    prefs.read_positions.extend(positions);
    count
}

fn can_skip_current(prefs: &Preferences, session: &Session) -> bool {
    prefs.skip_mode == SkipMode::Everything
        || current_read_position(session)
            .is_some_and(|position| prefs.read_positions.contains(&position))
        || legacy_read_position(session)
            .is_some_and(|position| prefs.read_positions.contains(&position))
}

fn mark_current_read(prefs: &mut Preferences, session: &Session) -> bool {
    current_read_position(session).is_some_and(|position| prefs.read_positions.insert(position))
}

fn rollback_snapshot_position(history: &RollbackHistory, history_len: usize) -> Option<usize> {
    history
        .snapshots
        .iter()
        .rposition(|snapshot| snapshot.history.len() == history_len)
}

fn gameplay_wheel_input(
    mut wheel: MessageReader<MouseWheel>,
    state: Res<State<AppState>>,
    modal: Query<Entity, With<ModalRoot>>,
    mut commands: Commands,
    assets: Res<AssetServer>,
    library: Res<GameLibrary>,
    store: Res<SaveStore>,
    mut session: ResMut<Session>,
    mut reveal: ResMut<TextReveal>,
    mut history: ResMut<RollbackHistory>,
    mut prefs: ResMut<Preferences>,
    indicators: Query<Entity, With<RollbackIndicator>>,
) {
    let delta = wheel
        .read()
        .map(|event| match event.unit {
            MouseScrollUnit::Line => event.y,
            MouseScrollUnit::Pixel => event.y / 16.0,
        })
        .sum::<f32>();
    if delta == 0.0
        || *state.get() != AppState::Playing
        || !modal.is_empty()
        || session.paused
        || !session.choices.is_empty()
    {
        return;
    }
    if delta > 0.0 {
        let Some(restored) = history.snapshots.pop_back() else {
            return;
        };
        restore_rollback_session(&mut session, restored, &library);
        for entity in &indicators {
            commands.entity(entity).despawn();
        }
        spawn_rollback_indicator(&mut commands, &assets);
    } else if !session.printer_visible {
        resume_hidden_frame(&mut session, &library);
    } else if !reveal.complete() {
        reveal.visible = reveal.total();
    } else if reveal.next_page() {
        // Mouse-wheel advance follows the same per-line pagination as clicks.
    } else {
        if mark_current_read(&mut prefs, &session) {
            store.save_preferences(&prefs);
        }
        push_rollback_snapshot(&mut history, &session);
        session.advance(&library);
        autosave_line(&store, &session, &history);
    }
}

fn restore_rollback_session(session: &mut Session, mut restored: Session, library: &GameLibrary) {
    let auto = session.auto;
    let skip = session.skip;
    let current_bgm = session.bgm.clone();
    restored.auto = auto;
    restored.skip = skip;
    restored.paused = false;
    restored.pending_sfx = None;
    restored.pending_sfx_events.clear();
    restored.repair_missing_background(library);
    restored.pending_bgm = None;
    restored.pending_save = false;
    restored.pending_iap_gate = None;
    restored.pending_tip_notifications.clear();
    if restored.bgm != current_bgm {
        restored.restore_audio_after_load(library);
    }
    *session = restored;
}

fn spawn_rollback_indicator(commands: &mut Commands, assets: &AssetServer) {
    let duration = if std::env::var_os("MN_ADV_SMOKE_ROLLBACK").is_some() {
        5.0
    } else {
        0.5
    };
    commands.spawn((
        RollbackIndicator(Timer::from_seconds(duration, TimerMode::Once)),
        ImageNode::new(assets.load("assets/ui/icons/rollback.png")),
        Node {
            position_type: PositionType::Absolute,
            left: percent(50),
            top: percent(50),
            width: px(184.0 * UNITY_UI_SCALE),
            height: px(184.0 * UNITY_UI_SCALE),
            margin: UiRect::new(
                px(-92.0 * UNITY_UI_SCALE),
                px(0),
                px(-92.0 * UNITY_UI_SCALE),
                px(0),
            ),
            ..default()
        },
        GlobalZIndex(9),
        Pickable::IGNORE,
    ));
}

fn animate_rollback_indicator(
    mut commands: Commands,
    time: Res<Time>,
    mut indicators: Query<(Entity, &mut RollbackIndicator, &mut ImageNode)>,
) {
    for (entity, mut indicator, mut image) in &mut indicators {
        indicator.0.tick(time.delta());
        let remaining = 1.0 - indicator.0.fraction();
        image.color = Color::WHITE.with_alpha((remaining / 0.3).clamp(0.0, 1.0));
        if indicator.0.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

// Explicit script positions reserve their space before automatic placement.
// This must not depend on which character was removed/reinserted first.
fn stage_actor_centers(actors: &[crate::model::ActorState]) -> Vec<f32> {
    let is_prop = |actor: &crate::model::ActorState| actor.id.eq_ignore_ascii_case("guanggao");
    let count = actors.iter().filter(|a| !is_prop(a)).count();
    let slots: &[f32] = match count { 0 | 1 => &[50.0], 2 => &[29.0, 71.0], _ => &[21.0, 50.0, 79.0] };
    let mut occupied: Vec<f32> = actors.iter().filter(|a| !is_prop(a))
        .filter_map(|a| a.position.map(|p| p[0])).collect();
    actors.iter().map(|actor| {
        if let Some(position) = actor.position { return position[0]; }
        if is_prop(actor) { return 50.0; }
        let mut best = slots[0];
        let mut distance = -1.0_f32;
        for &slot in slots {
            let gap = occupied.iter().map(|x| (slot - x).abs()).fold(f32::INFINITY, f32::min);
            if gap >= 28.0 { best = slot; break; }
            if gap > distance { best = slot; distance = gap; }
        }
        occupied.push(best);
        best
    }).collect()
}

fn stage_actor_origin(position: Option<[f32; 2]>, center: f32, width: f32, is_prop: bool) -> (f32, f32) {
    // Unity CharactersConfiguration uses Pivot=(0.5, 0) and SceneOrigin.y=0:
    // portrait bottoms sit on the scene floor, not 13% above it. That old lift
    // exposed the cut edge through the translucent dialogue paper. Floating
    // guanggao props retain their existing top-aligned presentation.
    let bottom = if is_prop { 13.0 } else { 0.0 };
    let [x, y] = position.unwrap_or([center, 0.0]);
    (x - width * 0.5, bottom + y)
}

fn prop_card_layout(appearance: &str, position: Option<[f32; 2]>, scale: f32) -> (Option<[f32; 2]>, f32) {
    // Stage 5 and legacy saves still specify the old portrait-format ad.
    // Render its replacement in the same slot as the other 801x496 cards.
    if appearance.eq_ignore_ascii_case("yan") && position == Some([46., 30.]) {
        (Some([50., -10.]), 0.72)
    } else {
        (position, scale)
    }
}

// Match the apparent head sizes of the tightly cropped uniform and the
// wider, padded shaman artwork. Apply only at render time so script zooms
// and restored saves use the same floor anchor and never compound the fit.
fn portrait_fit(id: &str) -> f32 {
    if id.eq_ignore_ascii_case("zhaba") {
        1.085
    } else if id.eq_ignore_ascii_case("xiba") {
        0.915
    } else if id.eq_ignore_ascii_case("wu") {
        0.92
    } else if id.eq_ignore_ascii_case("biligema") {
        1.14
    } else if id.eq_ignore_ascii_case("daniang") {
        0.84
    } else if id.eq_ignore_ascii_case("daye") {
        0.82
    } else if id.eq_ignore_ascii_case("changkea") {
        0.88
    } else {
        1.0
    }
}

// The two 259x398 regulars include much more torso than the 960x1079
// busts. Crop below the floor so zooming them in preserves headroom.
fn teahouse_fit(id: &str) -> (f32, f32) {
    if id.eq_ignore_ascii_case("changkeb") || id.eq_ignore_ascii_case("changkec") {
        (1.48, -53.0)
    } else if id.eq_ignore_ascii_case("xinke") {
        (0.91, 0.0)
    } else {
        (1.0, 0.0)
    }
}

fn stage_actor_slot(scale: f32, is_prop: bool) -> Vec2 {
    // A floor-anchored portrait must use the full reference-height envelope.
    // Keeping the legacy 42x80 slot after removing its 13% lift sinks faces
    // behind the nameplate. Fit uniformly inside 50x100 instead; never stretch
    // artwork and do not enlarge floating in-story props with the characters.
    (if is_prop { Vec2::new(42.0, 80.0) } else { Vec2::new(50.0, 100.0) }) * scale
}

fn actor_stage_top(viewport_height: f32, zoomed_height: f32) -> f32 {
    // Keep the reference stage's floor at the viewport bottom on tall windows,
    // too; uniform sizing and camera zoom about the stage centre are unchanged.
    viewport_height - GAME_REFERENCE_HEIGHT + (GAME_REFERENCE_HEIGHT - zoomed_height) * 0.5
}

#[derive(Component)]
struct LakePig;

fn sync_lake_pig(
    mut commands: Commands, assets: Res<AssetServer>, rendered: Res<Rendered>,
    backgrounds: Query<(Entity, &ImageNode), With<GameBackground>>,
    mut pigs: Query<(Entity, &mut ImageNode), (With<LakePig>, Without<GameBackground>)>,
) {
    let Ok((background, image)) = backgrounds.single() else { return; };
    if let Ok((entity, mut pig)) = pigs.single_mut() {
        if !rendered.lake_pig_visible {
            commands.entity(entity).despawn();
        } else if pig.color != image.color {
            pig.color = image.color;
        }
    } else if rendered.lake_pig_visible {
        // Pin the 480x360 transparent patch to the shore, including on
        // ultrawide screens where the portrait stage is not the viewport.
        commands.entity(background).with_child((
            LakePig, Pickable::IGNORE,
            ImageNode { color: image.color, ..ImageNode::new(assets.load("assets/ui/lake-pig.png")) },
            Node { position_type: PositionType::Absolute,
                right: px(0), top: percent(100.0 / 3.0),
                width: percent(25), height: percent(100.0 / 3.0), ..default() },
        ));
    }
}

#[derive(Component)]
struct LanternTag {
    turn: f32,
    reduced: bool,
}

fn sync_lantern_tag(
    mut commands: Commands, assets: Res<AssetServer>, time: Res<Time>,
    rendered: Res<Rendered>, session: Res<Session>, library: Res<GameLibrary>,
    backgrounds: Query<(Entity, &ImageNode), With<GameBackground>>,
    mut tags: Query<(Entity, &mut ImageNode, &mut LanternTag), Without<GameBackground>>,
) {
    if !rendered.background.as_deref().is_some_and(|p| library.background("CG/old_lantern") == Some(p)) {
        for (entity, _, _) in &mut tags { commands.entity(entity).despawn(); }
        return;
    }
    let Ok((background, image)) = backgrounds.single() else { return; };
    let target = if session.lantern_inscription_visible(&library) { 1.0_f32 } else { 0.0 };
    // Each of the 5x3 cells includes the courtyard behind the turning strip.
    // The front is baked into the CG, including for the gallery and asset load.
    let cell = |turn: f32| {
        let index = (turn * 14.0).round() as u32;
        let x = (index % 5) as f32 * 160.0;
        let y = (index / 5) as f32 * 320.0;
        Rect::new(x, y, x + 160.0, y + 320.0)
    };
    if let Ok((_, mut patch, mut tag)) = tags.single_mut() {
        if tag.turn != target {
            let step = if tag.reduced { 1.0 } else { time.delta_secs() / 0.48 };
            tag.turn = target.clamp(tag.turn - step, tag.turn + step);
            patch.rect = Some(cell(tag.turn));
        }
        let color = if tag.turn == 0.0 { Color::NONE } else { image.color };
        if patch.color != color { patch.color = color; }
    } else {
        commands.entity(background).with_child((
            LanternTag { turn: target, reduced: chapter_title_fx::reduced_motion() },
            Pickable::IGNORE,
            ImageNode {
                color: if target == 0.0 { Color::NONE } else { image.color },
                rect: Some(cell(target)),
                ..ImageNode::new(assets.load("assets/ui/lantern-riddle.png"))
            },
            Node {
                position_type: PositionType::Absolute,
                left: percent(220.0 / 19.2), top: percent(460.0 / 10.8),
                width: percent(160.0 / 19.2), height: percent(320.0 / 10.8),
                ..default()
            },
        ));
    }
}

#[derive(Component)]
struct PigEscapeCaption;

const PIG_ESCAPE_LABEL: &str = "Failed to Catch the Pig!";

fn pig_escape_active(session: &Session, library: &GameLibrary) -> bool {
    session.background.as_deref().is_some_and(|path| library.background("gameover") == Some(path))
}

// Keep the result under the portraits, independent of dialogue and save history.
fn sync_pig_escape_caption(
    mut commands: Commands, assets: Res<AssetServer>, library: Res<GameLibrary>,
    session: Res<Session>, backgrounds: Query<Entity, With<GameBackground>>,
    captions: Query<Entity, With<PigEscapeCaption>>,
) {
    if !pig_escape_active(&session, &library) {
        for entity in &captions { commands.entity(entity).despawn(); }
        return;
    }
    if !captions.is_empty() { return; }
    let Ok(background) = backgrounds.single() else { return; };
    let font_size = cyrillic_label_font_size(PIG_ESCAPE_LABEL, GAME_REFERENCE_WIDTH * 0.365, 47.);
    commands.entity(background).with_children(|parent| {
        parent.spawn((PigEscapeCaption, Pickable::IGNORE, Node {
            position_type: PositionType::Absolute, left: percent(6.5), top: percent(52.5),
            width: percent(41), height: percent(16),
            justify_content: JustifyContent::Center, align_items: AlignItems::Center,
            ..default()
        })).with_child((
            Text::new(PIG_ESCAPE_LABEL),
            TextFont { font: assets.load(english_display_font(PIG_ESCAPE_LABEL)), font_size, ..default() },
            TextColor(BLUE), TextLayout::new_with_no_wrap(), Pickable::IGNORE,
        ));
    });
}

fn sync_visuals(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    library: Res<GameLibrary>,
    session: Res<Session>,
    mut rendered: ResMut<Rendered>,
    mut fx_clock: ResMut<chapter_title_fx::ChapterTitleFxClock>,
    mut backgrounds: Query<
        &mut ImageNode,
        (
            With<GameBackground>,
            Without<PreviousBackground>,
            Without<ActorImage>,
            Without<chapter_title_fx::ChapterTitleInkCloud>,
            Without<chapter_title_fx::ChapterTitleBrushReveal>,
        ),
    >,
    mut previous_backgrounds: Query<
        &mut ImageNode,
        (
            With<PreviousBackground>,
            Without<GameBackground>,
            Without<ActorImage>,
            Without<chapter_title_fx::ChapterTitleInkCloud>,
            Without<chapter_title_fx::ChapterTitleBrushReveal>,
        ),
    >,
    mut actors: Query<
        (Entity, &mut ActorImage, &mut ImageNode, &mut Node),
        (
            With<ActorImage>,
            Without<GameBackground>,
            Without<PreviousBackground>,
            Without<chapter_title_fx::ChapterTitleInkCloud>,
            Without<chapter_title_fx::ChapterTitleBrushReveal>,
        ),
    >,
    root: Query<Entity, With<ActorLayer>>,
    chapter_stages: Query<Entity, With<ChapterTitleStage>>,
) {
    let actor_key = session
        .actors
        .iter()
        .map(|a| {
            format!(
                "{}/{}:{}:{:?}:{:?}:{}:{:?}",
                a.id, a.appearance, a.tint_grey, a.tint_rgba, a.position, a.scale, a.look_right
            )
        })
        .collect::<Vec<_>>()
        .join("|");
    let next_chapter = crate::model::chapter_title_index(session.background.as_deref());
    let background = displayed_background(&session);
    if rendered.background.as_deref() != background {
        let prev_is_chapter =
            crate::model::chapter_title_index(rendered.background.as_deref()).is_some();
        let old_image = if prev_is_chapter {
            None
        } else {
            backgrounds.iter().next().map(|image| image.image.clone())
        };
        for mut previous in &mut previous_backgrounds {
            previous.image = old_image.clone().unwrap_or_default();
            previous.color = Color::WHITE;
        }
        for mut img in &mut backgrounds {
            if next_chapter.is_some() {
                img.image = Handle::default();
                img.color = Color::NONE;
            } else {
                img.image = background
                    .map(|p| assets.load(p.to_owned()))
                    .unwrap_or_default();
                img.color = Color::WHITE.with_alpha(0.0);
            }
        }
        rendered.chapter_title_leaving = prev_is_chapter && next_chapter.is_none();
        rendered.background_fade = 0.0;
        rendered.background_duration = session.background_duration.max(0.01);
        rendered.background_transition = session.background_transition.clone();
        rendered.background = background.map(str::to_owned);
    }
    if let Some(chapter_idx) = next_chapter
        && rendered.chapter_title_key != Some((chapter_idx, session.locale))
        && let Ok(stage_entity) = chapter_stages.single()
    {
        if rendered
            .chapter_title_key
            .is_none_or(|(prev_idx, _)| prev_idx != chapter_idx)
        {
            chapter_title_fx::reset(&mut fx_clock);
        }
        spawn_chapter_title_stage_children(
            &mut commands,
            stage_entity,
            &assets,
            &mut images,
            &fx_clock,
            chapter_idx,
            session.locale,
        );
        rendered.chapter_title_key = Some((chapter_idx, session.locale));
    }
    if rendered.camera_revision != session.camera_revision {
        rendered.camera_from = rendered.camera_current;
        rendered.camera_target = session.camera;
        rendered.camera_elapsed = 0.0;
        rendered.camera_duration = session.camera_duration.max(0.01);
        rendered.camera_revision = session.camera_revision;
    }
    let lake_pig_visible = session.lake_pig_visible(&library);
    if rendered.actors != actor_key || rendered.lake_pig_visible != lake_pig_visible {
        rendered.lake_pig_visible = lake_pig_visible;
        if let Ok(parent) = root.single() {
            let actor_centers = if lake_pig_visible && session.actors.len() == 2 {
                vec![19.0, 55.0]
            } else {
                stage_actor_centers(&session.actors)
            };
            let existing = actors
                .iter()
                .map(|(entity, actor, _, _)| (actor.id.clone(), entity))
                .collect::<Vec<_>>();
            let desired_ids = session
                .actors
                .iter()
                .map(|actor| actor.id.clone())
                .collect::<Vec<_>>();
            for (i, a) in session.actors.iter().enumerate() {
                if let Some(path) = library.character_pose(&a.id, &a.appearance) {
                    let is_prop = a.id.eq_ignore_ascii_case("guanggao");
                    let (position, scale) = if is_prop {
                        prop_card_layout(&a.appearance, a.position, a.scale)
                    } else {
                        (a.position, a.scale * portrait_fit(&a.id))
                    };
                    let (fit, offset) = teahouse_fit(&a.id);
                    let slot = stage_actor_slot(scale * fit, is_prop);
                    let width = slot.x;
                    let (left, bottom) = stage_actor_origin(
                        position, actor_centers[i], width, is_prop,
                    );
                    let bottom = bottom + offset * scale;
                    let base_color = if let Some([red, green, blue, alpha]) = a.tint_rgba {
                        Color::srgba(red, green, blue, alpha)
                    } else if a.tint_grey {
                        Color::srgb(0.5, 0.5, 0.5)
                    } else {
                        Color::WHITE
                    };
                    let height = slot.y;
                    let flip_x = a
                        .look_right
                        .is_some_and(|right| right != library.baked_look_right(&a.id));
                    if let Some((_, entity)) = existing.iter().find(|(id, _)| id == &a.id)
                        && let Ok((_, mut actor, mut image, _)) = actors.get_mut(*entity)
                    {
                        let appearance_changed = actor.appearance != a.appearance || actor.removing;
                        let state_changed = appearance_changed
                            || (actor.base_left - left).abs() > f32::EPSILON
                            || (actor.base_bottom - bottom).abs() > f32::EPSILON
                            || (actor.base_width - width).abs() > f32::EPSILON
                            || (actor.base_height - height).abs() > f32::EPSILON
                            || actor.base_color != base_color
                            || image.flip_x != flip_x;
                        if state_changed {
                            actor.start_left = actor.current_left;
                            actor.start_bottom = actor.current_bottom;
                            actor.start_width = actor.current_width;
                            actor.start_height = actor.current_height;
                            actor.start_color = actor.current_color;
                            actor.age = 0.0;
                        }
                        actor.appearance = a.appearance.clone();
                        actor.removing = false;
                        actor.base_left = left;
                        actor.base_bottom = bottom;
                        actor.base_width = width;
                        actor.base_height = height;
                        actor.base_color = base_color;
                        if appearance_changed {
                            actor.fade_in = true;
                            image.image = assets.load(path.to_string());
                        }
                        image.flip_x = flip_x;
                    } else {
                        commands.entity(parent).with_child((
                            // Restoring a save can reuse the prop node but respawn
                            // portraits later. Keep card borders above shoulders.
                            ZIndex(if is_prop { 1 } else { 0 }),
                            ActorImage {
                                id: a.id.clone(),
                                appearance: a.appearance.clone(),
                                start_left: left,
                                current_left: left,
                                base_left: left,
                                start_bottom: bottom,
                                current_bottom: bottom,
                                base_bottom: bottom,
                                start_width: width,
                                current_width: width,
                                base_width: width,
                                start_height: height,
                                current_height: height,
                                base_height: height,
                                age: 0.0,
                                start_color: base_color,
                                current_color: base_color,
                                base_color,
                                fade_in: true,
                                removing: false,
                            },
                            ImageNode {
                                image: assets.load(path.to_string()),
                                color: base_color.with_alpha(0.0),
                                flip_x,
                                ..default()
                            },
                            Node {
                                position_type: PositionType::Absolute,
                                left: percent(left),
                                bottom: percent(bottom),
                                width: percent(width),
                                height: percent(height),
                                ..default()
                            },
                        ));
                    }
                }
            }
            for (id, entity) in existing {
                if !desired_ids.iter().any(|desired| desired == &id) {
                    if let Ok((_, mut actor, _, _)) = actors.get_mut(entity)
                        && !actor.removing
                    {
                        actor.removing = true;
                        actor.fade_in = false;
                        actor.start_left = actor.current_left;
                        actor.base_left = actor.current_left;
                        actor.start_bottom = actor.current_bottom;
                        actor.base_bottom = actor.current_bottom;
                        actor.start_width = actor.current_width;
                        actor.base_width = actor.current_width;
                        actor.start_height = actor.current_height;
                        actor.base_height = actor.current_height;
                        actor.start_color = actor.current_color;
                        actor.base_color = actor.current_color;
                        actor.age = 0.0;
                    }
                }
            }
        }
        rendered.actors = actor_key;
    }
    rendered.revision = session.visual_revision;
}

fn sync_text(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut raster_assets: MongolianRasterAssets,
    session: Res<Session>,
    prefs: Res<Preferences>,
    mut speakers: Query<&mut Text, With<SpeakerText>>,
    mut bodies: Query<
        (&mut Text, &mut TextColor, &mut Node, &mut TextFont, Option<&mut TextShadow>),
        (
            With<BodyText>,
            Without<SpeakerText>,
            Without<DialoguePanel>,
            Without<SpeakerPanel>,
            Without<GameControlPanel>,
            Without<ChoiceRoot>,
        ),
    >,
    mongolian_speaker: Query<Entity, With<MongolianSpeakerRoot>>,
    mongolian_body: Query<(Entity, &ComputedNode), With<MongolianBodyRoot>>,
    mut choice_root: Query<
        (Entity, &mut Node, &mut RenderedChoices),
        (
            With<ChoiceRoot>,
            Without<DialoguePanel>,
            Without<SpeakerPanel>,
            Without<GameControlPanel>,
        ),
    >,
    choices: Query<Entity, With<ChoiceButton>>,
    mut panels: Query<
        (&mut Node, &mut BackgroundColor),
        (
            With<DialoguePanel>,
            Without<ChoiceRoot>,
            Without<SpeakerPanel>,
            Without<GameControlPanel>,
        ),
    >,
    mut speaker_panels: Query<
        &mut Node,
        (
            With<SpeakerPanel>,
            Without<DialoguePanel>,
            Without<ChoiceRoot>,
            Without<GameControlPanel>,
        ),
    >,
    mut panel_images: Query<&mut ImageNode, With<DialogueFrameArtwork>>,
    mut reveal: ResMut<TextReveal>,
) {
    let capacity = if session.locale != Locale::Mongolian {
        0
    } else if reading_letter(&session) {
        LETTER_TEXT_COLUMNS
    } else {
        mongolian_body_capacity(mongolian_body.single().ok().map(|(_, node)| node))
    };
    let width_changed = reveal.mongolian_capacity != capacity;
    if !session.is_changed() && !prefs.is_changed() && !width_changed {
        return;
    }
    for mut t in &mut speakers {
        **t = japanese_name_ruby(session.locale, session.speaker.as_deref().unwrap_or("")).0.to_string();
    }
    if let Ok(root) = mongolian_speaker.single() {
        rebuild_centered_mongolian_name(
            &mut commands,
            root,
            session.speaker.as_deref().unwrap_or_default(),
            &mut raster_assets.images,
            assets.load(dialogue_font(Locale::Chinese)),
        );
    }
    let new_line = reveal.revision != session.visual_revision || reveal.full_source != session.text
        || (reveal.mongolian_capacity == 0) != (capacity == 0)
        || (session.locale.uses_reviewed_chapter() && reveal.font_size_index != prefs.font_size_index);
    if new_line || width_changed {
        reveal.mongolian_capacity = capacity;
        raster_assets.state.key.clear();
        reveal.revision = session.visual_revision;
        reveal.font_size_index = prefs.font_size_index;
        reveal.full_source = session.text.clone();
        // The ink stage paints its own heading. Don't make the first click
        // finish an invisible typewriter (or page through a translated title).
        let pages = if crate::model::chapter_title_index(session.background.as_deref()).is_some() {
            Vec::new()
        } else if session.locale == Locale::Mongolian {
            dialogue_pages_for_layout(&session.text, story_column_height(&session), capacity)
        } else if session.locale.uses_reviewed_chapter() {
            let fullscreen = session.printer.eq_ignore_ascii_case("Fullscreen");
            let paginate = if session.locale == Locale::Russian { crate::russian::dialogue_pages }
                else { crate::english::dialogue_pages };
            paginate(&session.text,
                body_font_size(prefs.font_size_index) * UNITY_UI_SCALE,
                if fullscreen { GAME_REFERENCE_WIDTH * 0.68 } else { dialogue_body_width(session.locale) },
                if fullscreen { GAME_REFERENCE_HEIGHT * 0.56 } else { 240.0 * UNITY_UI_SCALE })
        } else {
            vec![session.text.clone()]
        };
        if new_line || pages.is_empty() {
            reveal.pages = pages;
            reveal.page = 0;
            reveal.source = reveal.pages.first().cloned().unwrap_or_default();
            reveal.visible = 0;
        } else {
            reveal.reflow_mongolian_pages(pages);
        }
    }
    let visible = reveal
        .source
        .chars()
        .take(reveal.visible)
        .collect::<String>();
    let fullscreen = session.printer.eq_ignore_ascii_case("Fullscreen");
    let letter = reading_letter(&session);
    for (mut text, mut text_color, mut node, mut text_font, shadow) in &mut bodies {
        **text = visible.clone();
        if session.locale.uses_reviewed_chapter() {
            text_font.font = assets.load(reviewed_display_font(session.locale, &session.text));
        }
        text_color.0 = story_ink(&session);
        if let Some(mut shadow) = shadow {
            shadow.color = if letter { Color::NONE } else { Color::linear_rgba(0., 0., 0., 0.784_313_74) };
        }
        if fullscreen {
            node.left = percent(16);
            node.right = percent(16);
            node.top = percent(22);
            node.height = percent(56);
        } else {
            let (left, right) = dialogue_body_insets(session.locale);
            node.left = px(left);
            node.right = px(right);
            node.top = px(57.6 * UNITY_UI_SCALE);
            node.height = px(240.0 * UNITY_UI_SCALE);
        }
    }
    if let Ok((root, _)) = mongolian_body.single() {
        let raster_key = format!(
            "{}:{}:{}",
            session.visual_revision, reveal.page, reveal.visible
        );
        // Several gameplay systems borrow `Session` mutably, so Bevy can mark
        // the resource changed even when the displayed line did not change.
        // Do not recreate UI nodes or invalidate their textures in that case.
        if raster_assets.state.key != raster_key {
            rebuild_seamless_mongolian_dialogue(
                &mut commands,
                root,
                &visible,
                assets.load(FONT),
                story_ink(&session),
                story_column_height(&session),
                &mut raster_assets.images,
                &mut raster_assets.state,
            );
            raster_assets.state.key = raster_key;
        }
    }
    for (mut node, mut color) in &mut panels {
        if fullscreen {
            node.left = px(0);
            node.right = Val::Auto;
            node.top = px(0);
            node.bottom = px(0);
            node.width = percent(100);
            node.height = percent(100);
            node.min_height = percent(100);
            node.padding = if letter { UiRect::ZERO } else { UiRect::axes(percent(16), percent(22)) };
            node.justify_content = JustifyContent::Center;
            color.0 = if letter { Color::NONE } else { Color::srgba(0.0, 0.0, 0.0, 0.78) };
        } else {
            node.left = px(dialogue_panel_geometry(session.locale, GAME_REFERENCE_WIDTH, session.speaker.as_deref()).0);
            node.right = Val::Auto;
            node.top = Val::Auto;
            node.bottom = px(17.0 * UNITY_UI_SCALE);
            node.width = px(dialogue_panel_geometry(session.locale, GAME_REFERENCE_WIDTH, session.speaker.as_deref()).1);
            node.min_height = px(0);
            node.height = px(DIALOGUE_PANEL_HEIGHT);
            node.padding = UiRect::ZERO;
            node.justify_content = JustifyContent::FlexStart;
            color.0 = Color::NONE;
        }
    }
    for mut image in &mut panel_images {
        image.color = if fullscreen {
            Color::NONE
        } else {
            Color::WHITE
        };
    }
    for mut node in &mut speaker_panels {
        node.display = if !fullscreen
            && session
                .speaker
                .as_deref()
                .is_some_and(|name| !name.is_empty())
        {
            Display::Flex
        } else {
            Display::None
        };
    }
    if let Ok((root, mut choice_layout, mut rendered_choices)) = choice_root.single_mut() {
        let key = choice_presentation_key(&session, &prefs);
        // A button must survive from pointer-down to pointer-up. Audio/timer
        // changes used to despawn it every frame, losing ButtonPressArmed.
        if rendered_choices.0.as_deref() == Some(key.as_str())
            && choices.iter().count() == session.choices.len() { return; }
        rendered_choices.0 = Some(key);
        for e in &choices { commands.entity(e).despawn(); }
        let vertical_choices = session.locale == Locale::Mongolian
            && session.choices.iter().any(|c| choice_uses_vertical_text(&c.text));
        let vertical_card_width = if vertical_choices {
            vertical_choice_group_width(session.choices.iter().map(|choice| choice.text.as_str()), prefs.font_size_index)
        } else { 0.0 };
        *choice_layout = choice_group_node(&session, vertical_choices);
        for (i, c) in session.choices.iter().enumerate() {
            let font = assets.load(if session.locale == Locale::Mongolian {
                mongolian_story_font(&c.text)
            } else {
                dialogue_font(session.locale)
            });
            let vertical_spec = vertical_choices.then(|| vertical_choice_layout(&c.text, prefs.font_size_index));
            let choice = commands
                .spawn((
                    ChoiceButton { vertical: vertical_choices },
                    Button,
                    UiAction::Choice(i),
                    Node {
                        width: if vertical_choices {
                            px(vertical_card_width)
                        } else {
                            percent(100)
                        },
                        height: if vertical_choices {
                            px(VERTICAL_CHOICE_HEIGHT)
                        } else {
                            Val::Auto
                        },
                        min_height: px(121.0 * UNITY_UI_SCALE),
                        flex_grow: 0.0,
                        flex_shrink: 0.0,
                        padding: if vertical_choices { UiRect::axes(px(22), px(36)) } else { UiRect::axes(px(38.0), px(12.0)) },
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                ))
                .id();
            if vertical_choices {
                commands.entity(choice).with_children(|parent| spawn_vertical_choice_frame(parent, &assets, vertical_card_width));
            } else {
                commands.entity(choice).insert(choice_frame_image(&assets));
            }
            commands.entity(root).add_child(choice);
            if vertical_choices && choice_uses_vertical_text(&c.text) {
                let spec = vertical_spec.as_ref().unwrap();
                commands.entity(choice).with_children(|button| {
                    button
                        .spawn((Node {
                            width: percent(100),
                            height: px(spec.body_height),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::Center,
                            column_gap: px(VERTICAL_CHOICE_COLUMN_GAP),
                            overflow: Overflow::clip(),
                            ..default()
                        },))
                        .with_children(|columns| {
                            spawn_prepared_mongolian_columns(
                                columns,
                                &font,
                                &spec.columns,
                                spec.font_size,
                                dialogue_text_color(false),
                                spec.body_height,
                                VERTICAL_CHOICE_COLUMN_WIDTH,
                                if is_legacy_pua_text(&c.text) { MONGOLIAN_DIALOGUE_FONT_BYTES() } else { MONGOLIAN_UI_FONT_BYTES() },
                            );
                        });
                });
            } else {
                commands.entity(choice).with_child((
                    ChoiceText,
                    DialogueText,
                    Text::new(c.text.clone()),
                    TextFont {
                        font: assets.load(horizontal_choice_font(session.locale, &c.text)),
                        font_size: choice_font_size(prefs.font_size_index) * UNITY_UI_SCALE,
                        ..default()
                    },
                    TextColor(Color::srgb(0.149, 0.333, 0.608)),
                    TextLayout::new_with_justify(Justify::Center),
                    Node { width: percent(100), min_width: px(0), ..default() },
                ));
            }
        }
    }
}
#[derive(Component)]
struct ChoiceButton { vertical: bool }

// Clicking to finish changes TextReveal, not Session. Synchronize the completed
// body independently of Session change detection, including the final glyph.
fn sync_completed_dialogue_text(
    reveal: Res<TextReveal>,
    mut bodies: Query<&mut Text, With<BodyText>>,
) {
    if !reveal.complete() { return; }
    for mut text in &mut bodies {
        if text.0 != reveal.source { text.0.clone_from(&reveal.source); }
    }
}

fn animate_text(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut raster_assets: MongolianRasterAssets,
    time: Res<Time>,
    prefs: Res<Preferences>,
    session: Res<Session>,
    mut reveal: ResMut<TextReveal>,
    mut bodies: Query<&mut Text, (With<BodyText>, Without<SpeakerText>)>,
    mongolian_body: Query<Entity, With<MongolianBodyRoot>>,
    mut carry: Local<f32>,
) {
    let total = reveal.total();
    if reveal.visible >= total {
        if session.locale == Locale::Mongolian && total > 0 {
            let key = format!(
                "{}:{}:{}",
                session.visual_revision, reveal.page, reveal.visible
            );
            if raster_assets.state.key != key
                && let Ok(root) = mongolian_body.single()
            {
                rebuild_seamless_mongolian_dialogue(
                    &mut commands,
                    root,
                    &reveal.source,
                    assets.load(FONT),
                    story_ink(&session),
                    story_column_height(&session),
                    &mut raster_assets.images,
                    &mut raster_assets.state,
                );
                raster_assets.state.key = key;
            }
        }
        return;
    }
    let previous_visible = reveal.visible;
    if session.skip && can_skip_current(&prefs, &session) {
        reveal.visible = total;
    } else {
        *carry += time.delta_secs() * prefs.text_speed.max(1.0);
        let step = carry.floor() as usize;
        *carry -= step as f32;
        reveal.visible = (reveal.visible + step).min(total);
    }
    if reveal.visible == previous_visible {
        return;
    }
    let visible = reveal
        .source
        .chars()
        .take(reveal.visible)
        .collect::<String>();
    for mut text in &mut bodies {
        **text = visible.clone();
    }
    if let Ok(root) = mongolian_body.single() {
        if session.locale == Locale::Mongolian {
            let key = format!(
                "{}:{}:{}",
                session.visual_revision, reveal.page, reveal.visible
            );
            rebuild_seamless_mongolian_dialogue(
                &mut commands,
                root,
                &visible,
                assets.load(FONT),
                story_ink(&session),
                story_column_height(&session),
                &mut raster_assets.images,
                &mut raster_assets.state,
            );
            raster_assets.state.key = key;
        } else {
            clear_mongolian_raster_images(&mut raster_assets.images, &mut raster_assets.state);
            rebuild_mongolian_columns(
                &mut commands,
                root,
                assets.load(dialogue_font(session.locale)),
                visible,
                27.0,
                Color::WHITE,
                MONGOLIAN_CHARS_PER_COLUMN,
                MONGOLIAN_DIALOGUE_COLUMN_HEIGHT,
                MONGOLIAN_COLUMN_WIDTH,
            );
        }
    }
}

fn sync_control_states(
    session: Res<Session>,
    mut buttons: Query<(
        &mut ControlImageButton,
        &mut ImageNode,
        Option<&DisabledButton>,
    )>,
) {
    if !session.is_changed() {
        return;
    }
    for (mut button, mut image, disabled) in &mut buttons {
        button.active = control_toggle_active(button.toggle, session.auto, session.skip);
        image.color = control_image_tint(button.active, disabled.is_some());
    }
}

fn toggle_playback_control(session: &mut Session, toggle: ControlToggle) {
    match toggle {
        ControlToggle::Auto => {
            session.auto = !session.auto;
            if session.auto {
                session.skip = false;
            }
        }
        ControlToggle::Skip => {
            session.skip = !session.skip;
            if session.skip {
                session.auto = false;
            }
        }
    }
}

fn control_image_tint(active: bool, _disabled: bool) -> Color {
    // The toolbar buttons are opaque slices of one continuous blue pill bar.
    // Lowering alpha on a disabled slice (e.g. Q.LOAD before first quick save)
    // punches a translucent rectangular hole through the pill and reveals the
    // scene behind it. Keep the pill opaque; DisabledButton still suppresses
    // hover/click until a quick save exists.
    if active {
        Color::srgb(0.82, 0.82, 0.82)
    } else {
        Color::WHITE
    }
}

fn control_toggle_active(toggle: Option<ControlToggle>, auto: bool, skip: bool) -> bool {
    match toggle {
        Some(ControlToggle::Auto) => auto,
        Some(ControlToggle::Skip) => skip,
        None => false,
    }
}

fn sync_audio(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut session: ResMut<Session>,
    mut bgm: Query<(Entity, &mut BgmEntity)>,
    prefs: Res<Preferences>,
) {
    // Do not mark Session changed by taking already-empty audio queues.
    if session.pending_bgm.is_none() && session.pending_sfx.is_none()
        && session.pending_sfx_events.is_empty() { return; }
    if let Some(path) = session.pending_bgm.take() {
        let already_playing = !path.is_empty()
            && bgm.iter().any(|(_, state)| !state.fading_out && state.path.eq_ignore_ascii_case(&path));
        if !already_playing {
            #[cfg(target_arch = "wasm32")]
            {
                for (entity, _) in &mut bgm {
                    commands.entity(entity).despawn();
                }
                if path.is_empty() {
                    stop_web_bgm();
                } else {
                    let fade = session.pending_bgm_fade.max(0.0);
                    play_web_bgm(&path, if fade > 0.0 { 0.0 } else { prefs.master_volume * prefs.bgm_volume });
                    commands.spawn(BgmEntity {
                        path,
                        fade_elapsed: 0.0,
                        fade_duration: fade,
                        fading_out: false,
                    });
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let fade = session.pending_bgm_fade.max(0.0);
                for (entity, mut state) in &mut bgm {
                    if fade > 0.0 {
                        state.fade_elapsed = 0.0;
                        state.fade_duration = fade;
                        state.fading_out = true;
                    } else {
                        commands.entity(entity).despawn();
                    }
                }
                if !path.is_empty() {
                    commands.spawn((
                        BgmEntity {
                            path: path.clone(),
                            fade_elapsed: 0.0,
                            fade_duration: fade,
                            fading_out: false,
                        },
                        AudioPlayer::new(assets.load(path)),
                        PlaybackSettings {
                            volume: Volume::Linear(
                                prefs.master_volume * prefs.bgm_volume * (fade == 0.0) as u8 as f32,
                            ),
                            ..PlaybackSettings::LOOP
                        },
                    ));
                }
            }
        }
    }
    let mut events = std::mem::take(&mut session.pending_sfx_events);
    if let Some(path) = session.pending_sfx.take() {
        events.push(PendingSfxEvent {
            path,
            volume: 1.0,
            delay: 0.0,
        });
    }
    for event in events {
        if event.delay > 0.0 {
            commands.spawn(SfxDelay {
                path: event.path,
                remaining: event.delay,
                volume: event.volume,
            });
        } else {
            commands.spawn((
                SfxEntity {
                    volume: event.volume,
                },
                AudioPlayer::new(assets.load(event.path)),
                PlaybackSettings {
                    volume: Volume::Linear(prefs.master_volume * prefs.sfx_volume * event.volume),
                    ..PlaybackSettings::DESPAWN
                },
            ));
        }
    }
}

fn start_delayed_sfx(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<AssetServer>,
    prefs: Res<Preferences>,
    mut delayed: Query<(Entity, &mut SfxDelay)>,
) {
    for (entity, mut event) in &mut delayed {
        event.remaining -= time.delta_secs();
        if event.remaining > 0.0 {
            continue;
        }
        commands.entity(entity).remove::<SfxDelay>().insert((
            SfxEntity {
                volume: event.volume,
            },
            AudioPlayer::new(assets.load(event.path.clone())),
            PlaybackSettings {
                volume: Volume::Linear(prefs.master_volume * prefs.sfx_volume * event.volume),
                ..PlaybackSettings::DESPAWN
            },
        ));
    }
}

fn animate_audio_fades(
    mut commands: Commands,
    time: Res<Time>,
    prefs: Res<Preferences>,
    mut bgm: Query<(Entity, &mut BgmEntity, Option<&mut AudioSink>)>,
) {
    for (entity, mut state, mut sink) in &mut bgm {
        state.fade_elapsed += time.delta_secs();
        let progress = if state.fade_duration <= 0.0 {
            1.0
        } else {
            (state.fade_elapsed / state.fade_duration).clamp(0.0, 1.0)
        };
        let factor = if state.fading_out {
            1.0 - progress
        } else {
            progress
        };
        let volume = prefs.master_volume * prefs.bgm_volume * factor;
        if let Some(ref mut sink) = sink { sink.set_volume(Volume::Linear(volume)); }
        #[cfg(target_arch = "wasm32")]
        if sink.is_none() && let Some(audio) = web_audio("game-bgm") {
            audio.set_volume(volume.clamp(0.0, 1.0) as f64);
        }
        if state.fading_out && progress >= 1.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn apply_preferences(
    mut commands: Commands,
    prefs: Res<Preferences>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    cameras: Query<Entity, With<Camera2d>>,
    mut sinks: Query<(
        &mut AudioSink,
        Option<&BgmEntity>,
        Option<&SfxEntity>,
        Option<&TitleAudio>,
    )>,
    mut dialogue_fonts: Query<
        (
            &mut TextFont,
            Option<&BodyText>,
            Option<&SpeakerText>,
            Option<&ChoiceText>,
        ),
        Or<(With<BodyText>, With<SpeakerText>, With<ChoiceText>)>,
    >,
) {
    if !prefs.is_changed() {
        return;
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    if let Ok(mut window) = windows.single_mut() {
        window.mode = if prefs.fullscreen {
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        } else {
            if let Some((width, height)) = crate::initial_window_size_override() {
                window.resolution.set(width as f32, height as f32);
            } else {
                let (width, height) = RESOLUTIONS[prefs.resolution_index.min(RESOLUTIONS.len() - 1)];
                // mn-adv reports resolution in physical pixels. Bevy's `set`
                // accepts logical pixels and would create a 2880x1620 surface on
                // a 150% DPI monitor for the Unity 1920x1080 selection.
                window.resolution.set_physical_resolution(width, height);
            }
            WindowMode::Windowed
        };
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    let msaa = Msaa::Off;
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    let msaa = if prefs.quality_index >= 4 {
        Msaa::Sample2
    } else {
        Msaa::Off
    };
    for camera in &cameras {
        commands.entity(camera).insert(msaa);
    }
    for (mut font, body, speaker, choice) in &mut dialogue_fonts {
        font.font_size = if body.is_some() {
            body_font_size(prefs.font_size_index)
        } else if speaker.is_some() {
            // The speaker fitter owns this size, including reviewed name readings.
            continue;
        } else if choice.is_some() {
            choice_font_size(prefs.font_size_index)
        } else {
            continue;
        } * UNITY_UI_SCALE;
    }
    for (mut sink, bgm, sfx, title) in &mut sinks {
        let channel = if bgm.is_some() {
            prefs.bgm_volume
        } else if let Some(sfx) = sfx {
            prefs.sfx_volume * sfx.volume
        } else if title.is_some() {
            1.0
        } else {
            continue;
        };
        sink.set_volume(Volume::Linear(prefs.master_volume * channel));
    }
    #[cfg(target_arch = "wasm32")]
    if web_title_audio()
        .as_ref()
        .is_some_and(|audio| audio.get_attribute("data-active").as_deref() == Some("true"))
    {
        play_web_title_audio(prefs.master_volume * prefs.bgm_volume);
    }
    #[cfg(target_arch = "wasm32")]
    if web_audio("game-bgm")
        .as_ref()
        .is_some_and(|audio| audio.get_attribute("data-active").as_deref() == Some("true"))
    {
        if let Some(audio) = web_audio("game-bgm") {
            audio.set_volume((prefs.master_volume * prefs.bgm_volume).clamp(0.0, 1.0) as f64);
        }
    }
}

fn dialogue_outline_width(physical_scale: f32) -> f32 {
    let scale = physical_scale.max(0.01);
    (7.0 * UNITY_UI_SCALE * scale).round().max(1.0) / scale
}

fn sync_ui_scale(
    windows: Query<&Window, With<PrimaryWindow>>,
    mut ui_scale: ResMut<UiScale>,
    prefs: Res<Preferences>,
    mut outlines: Query<&mut Node, With<DialogueOuterFrame>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let scale = ((window.width() / GAME_REFERENCE_WIDTH)
        .min(window.height() / GAME_REFERENCE_HEIGHT)
        * prefs.tv_safe_zone.factor())
        .max(0.25);
    if (ui_scale.0 - scale).abs() > 0.001 {
        ui_scale.0 = scale;
    }
    // Round in physical pixels, not independently on each side. Fractional
    // borders otherwise rasterize as 4px on top and 5px on bottom at 720p.
    let border = UiRect::all(px(dialogue_outline_width(ui_scale.0 * window.scale_factor())));
    for mut node in &mut outlines {
        if node.border != border { node.border = border; }
    }
}

fn sync_command_save(
    rollback: Res<RollbackHistory>,
    mut session: ResMut<Session>,
    store: Res<SaveStore>,
    mut prefs: ResMut<Preferences>,
    mut last_save: ResMut<LastCommandSaveSucceeded>,
    mut commands: Commands,
) {
    if session.pending_save {
        session.pending_save = false;
        if rotate_quick_save(&store, &session_with_rollback(&session, &rollback)).is_ok() {
            last_save.0 = Some(true);
            commands.write_message(QuickSaveAvailabilityChanged(true));
            prefs.last_save_was_quick = true;
            store.save_preferences(&prefs);
            commands.write_message(ToastRequest::info(ui(
                session.locale,
                "快速保存完成",
                "クイックセーブしました",
                "ᠲᠦᠷᠭᠡᠨ ᠬᠠᠳᠠᠭᠠᠯᠠᠪᠠ",
            )));
        } else {
            last_save.0 = Some(false);
            commands.write_message(ToastRequest::error(ui(
                session.locale,
                "快速保存失败",
                "クイックセーブに失敗しました",
                "ᠲᠦᠷᠭᠡᠨ ᠬᠠᠳᠠᠭᠠᠯᠠᠵᠤ ᠴᠢᠳᠠᠭᠰᠠᠨ ᠦᠭᠡᠢ",
            )));
        }
    }
}

fn sync_iap_gate(
    mut commands: Commands,
    assets: Res<AssetServer>,
    library: Res<GameLibrary>,
    mut session: ResMut<Session>,
    prefs: Res<Preferences>,
    iap: Res<crate::iap::IapService>,
    last_save: Res<LastCommandSaveSucceeded>,
    modals: Query<Entity, With<ModalRoot>>,
) {
    if !crate::build_mode::iap_paywall_enabled() {
        session.pending_iap_gate = None;
        return;
    }
    let Some(product_id) = session.pending_iap_gate.clone() else {
        return;
    };
    if prefs.owns_product(&product_id) {
        for entity in &modals {
            commands.entity(entity).despawn();
        }
        session.resume_past_iap_gate(&library);
        return;
    }
    if modals.is_empty() {
        session.paused = true;
        session.auto = false;
        session.skip = false;
        let live_price = iap.display_price(&product_id);
        spawn_paywall_modal(
            &mut commands,
            &assets,
            session.locale,
            &product_id,
            true,
            live_price.as_deref(),
            last_save.0 == Some(true),
        );
    }
}

fn poll_iap_outcomes(
    mut commands: Commands,
    mut iap: ResMut<crate::iap::IapService>,
    mut prefs: ResMut<Preferences>,
    store: Res<SaveStore>,
    mut session: ResMut<Session>,
    library: Res<GameLibrary>,
    modals: Query<Entity, With<ModalRoot>>,
) {
    use crate::iap::PurchaseOutcome;
    if !crate::build_mode::iap_paywall_enabled() {
        let _ = iap.drain_outcomes();
        return;
    }
    for outcome in iap.drain_outcomes() {
        match outcome {
            PurchaseOutcome::Purchased(sku) => {
                iap.manual_restore_pending = false;
                prefs.owned_products.insert(sku);
                store.save_preferences(&prefs);
                for entity in &modals {
                    commands.entity(entity).despawn();
                }
                commands.write_message(ToastRequest::info(iap_toast_copy(
                    session.locale,
                    IapToastKind::Purchased,
                )));
                if session
                    .pending_iap_gate
                    .as_deref()
                    .is_some_and(|req| prefs.owns_product(req))
                {
                    session.resume_past_iap_gate(&library);
                }
            }
            PurchaseOutcome::Restored(skus) => {
                let manual = iap.manual_restore_pending;
                iap.manual_restore_pending = false;
                let mut added = false;
                for sku in &skus {
                    added |= prefs.owned_products.insert(sku.clone());
                }
                if added {
                    store.save_preferences(&prefs);
                    commands.write_message(ToastRequest::info(iap_toast_copy(
                        session.locale,
                        IapToastKind::Restored,
                    )));
                } else if manual {
                    let kind = if skus.is_empty() {
                        IapToastKind::NothingToRestore
                    } else {
                        IapToastKind::Restored
                    };
                    commands.write_message(ToastRequest::info(iap_toast_copy(
                        session.locale,
                        kind,
                    )));
                }
                if session
                    .pending_iap_gate
                    .as_deref()
                    .is_some_and(|req| prefs.owns_product(req))
                {
                    for entity in &modals {
                        commands.entity(entity).despawn();
                    }
                    session.resume_past_iap_gate(&library);
                }
            }
            PurchaseOutcome::Cancelled(_) => {
                iap.manual_restore_pending = false;
                commands.write_message(ToastRequest::info(iap_toast_copy(
                    session.locale,
                    IapToastKind::Cancelled,
                )));
            }
            PurchaseOutcome::Unavailable(_) | PurchaseOutcome::Error(_) => {
                iap.manual_restore_pending = false;
                commands.write_message(ToastRequest::warning(iap_toast_copy(
                    session.locale,
                    IapToastKind::Unavailable,
                )));
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum IapToastKind {
    Purchased,
    Restored,
    NothingToRestore,
    Cancelled,
    Unavailable,
}

const fn mobile_store_name(is_ios: bool) -> &'static str {
    if is_ios {
        "App Store"
    } else {
        "Google Play"
    }
}

fn iap_unavailable_toast_copy(locale: Locale, is_ios: bool) -> &'static str {
    if is_ios {
        match locale {
            Locale::Japanese => "現在 App Store に接続できません。",
            Locale::TraditionalChinese => "目前無法連接 App Store 購買服務。",
            Locale::English => "App Store billing service is currently unavailable.",
            Locale::Russian => "Служба оплаты App Store сейчас недоступна.",
            _ => "当前无法连接 App Store 购买服务。",
        }
    } else {
        match locale {
            Locale::Japanese => "現在ストアに接続できません（Google Play Billing 未接続）。",
            Locale::TraditionalChinese => "目前無法連接購買服務（Google Play Billing 未連線）。",
            Locale::English => "Store billing service is currently unavailable.",
            Locale::Russian => "Служба оплаты магазина сейчас недоступна.",
            _ => "当前无法连接购买服务（Google Play Billing 未连接）。",
        }
    }
}

fn iap_toast_copy(locale: Locale, kind: IapToastKind) -> &'static str {
    if kind == IapToastKind::Unavailable {
        return iap_unavailable_toast_copy(locale, crate::build_mode::apple_store_iap_enabled());
    }
    match (locale, kind) {
        (Locale::Japanese, IapToastKind::Purchased) => "購入が完了しました。本編を解放しました。",
        (Locale::Japanese, IapToastKind::Restored) => "購入情報を復元しました。",
        (Locale::Japanese, IapToastKind::NothingToRestore) => "復元できる購入履歴が見つかりませんでした。",
        (Locale::Japanese, IapToastKind::Cancelled) => "購入がキャンセルされました。",
        (Locale::TraditionalChinese, IapToastKind::Purchased) => "購買成功，已解鎖後續內容！",
        (Locale::TraditionalChinese, IapToastKind::Restored) => "已恢復購買記錄。",
        (Locale::TraditionalChinese, IapToastKind::NothingToRestore) => "未找到可恢復的購買記錄。",
        (Locale::TraditionalChinese, IapToastKind::Cancelled) => "已取消購買。",
        (Locale::English, IapToastKind::Purchased) => "Purchase complete. Content unlocked!",
        (Locale::English, IapToastKind::Restored) => "Purchases restored.",
        (Locale::English, IapToastKind::NothingToRestore) => "No previous purchases found to restore.",
        (Locale::English, IapToastKind::Cancelled) => "Purchase cancelled.",
        (Locale::Russian, IapToastKind::Purchased) => "Покупка завершена. Контент разблокирован!",
        (Locale::Russian, IapToastKind::Restored) => "Покупки восстановлены.",
        (Locale::Russian, IapToastKind::NothingToRestore) => "Покупки для восстановления не найдены.",
        (Locale::Russian, IapToastKind::Cancelled) => "Покупка отменена.",
        (Locale::MongolianCyrillic, IapToastKind::NothingToRestore) => "Сэргээх худалдан авалт олдсонгүй.",
        (Locale::Mongolian, IapToastKind::NothingToRestore) => "ᠰᠡᠷᠭᠦᠭᠡᠬᠦ ᠬᠤᠳᠠᠯᠳᠤᠨ ᠠᠪᠤᠯᠲᠠ ᠣᠯᠳᠠᠭᠰᠠᠨ ᠦᠭᠡᠢ᠃",
        (_, IapToastKind::Purchased) => "购买成功，已解锁后续内容！",
        (_, IapToastKind::Restored) => "已恢复购买记录。",
        (_, IapToastKind::NothingToRestore) => "未找到可恢复的购买记录。",
        (_, IapToastKind::Cancelled) => "已取消购买。",
        (_, IapToastKind::Unavailable) => unreachable!(),
    }
}

fn session_achievement_ids(session: &Session) -> Vec<&str> {
    let mut ids = session
        .unlocked
        .iter()
        .filter_map(|unlocked| unlocked.strip_prefix("Achievement/"))
        .collect::<Vec<_>>();
    ids.sort_unstable();
    ids
}

fn tip_unlock_notice(locale: Locale, library: &GameLibrary, ids: &[String]) -> Option<ToastRequest> {
    let tips = ids.iter().filter_map(|id| library.tip(locale, id)).collect::<Vec<_>>();
    if tips.is_empty() { return None; }
    let names = tips.iter().take(2).map(|tip| {
        if locale == Locale::Mongolian {
            // Glossary titles are LegacyPUA text, not general UI Unicode.
            // Keep readable entry-number hints in the vertical notice.
            format!("No. {}", tip.id.parse::<usize>().unwrap_or_default())
        } else if locale == Locale::MongolianCyrillic && !library.tips.contains_key(&(locale, tip.id.clone())) {
            // Missing glossary translation: reuse a reviewed character name when
            // available, rather than invent a translation or display tofu.
            library.character_names.iter().find_map(|((lang, actor), name)| {
                (*lang == Locale::Chinese && name == &tip.title)
                    .then(|| library.character_names.get(&(locale, actor.clone())).cloned()).flatten()
            }).unwrap_or_else(|| tip.title.clone())
        } else { tip.title.clone() }
    }).collect::<Vec<_>>().join(if matches!(locale, Locale::Mongolian | Locale::MongolianCyrillic) { ", " } else { "、" });
    let prefix = match locale {
        Locale::Chinese => "词条已解锁：",
        // Reuse the existing glossary's reviewed "Unlocked" label; entry titles
        // are LegacyPUA text and are accessed through the numbered glossary.
        Locale::Mongolian => "ᠨᠡᠭᠡᠭᠡᠭᠰᠡᠨ",
        Locale::TraditionalChinese => "詞條已解鎖：",
        Locale::Japanese => "",
        Locale::MongolianCyrillic => "Тайлбар нээгдлээ: ",
        Locale::English => crate::english::ui("词条已解锁："),
        Locale::Russian => crate::russian::ui("词条已解锁："),
    };
    let extra = if tips.len() > 2 { format!(" (+{})", tips.len() - 2) } else { String::new() };
    let text = if locale == Locale::Japanese {
        let quoted = tips.iter().take(2).map(|tip| format!("「{}」", tip.title)).collect::<Vec<_>>().join("、");
        let rest = if tips.len() > 2 { format!("ほか{}件", tips.len() - 2) } else { String::new() };
        format!("用語集に{quoted}{rest}を追加しました")
    } else { format!("{prefix}{names}{extra}") };
    let mut request = ToastRequest::info(text);
    if locale == Locale::Mongolian {
        request.text = prefix.to_string();
        request.mongolian_entry_numbers = Some(format!("{names}{extra}"));
    }
    Some(request)
}

/// Keep the narrow native notice to one entry at a time. The shared toast
/// queue already waits for the active card to finish fading before showing the
/// next request. Other locales retain their existing compact batch messages.
fn tip_unlock_notices(locale: Locale, library: &GameLibrary, ids: &[String]) -> Vec<ToastRequest> {
    if locale != Locale::Mongolian {
        return tip_unlock_notice(locale, library, ids).into_iter().collect();
    }
    let mut seen = std::collections::HashSet::new();
    ids.iter().filter(|id| seen.insert(id.as_str()))
        .filter_map(|id| tip_unlock_notice(locale, library, std::slice::from_ref(id)))
        .collect()
}

fn sync_tip_notifications(
    mut session: ResMut<Session>, library: Res<GameLibrary>, mut commands: Commands,
) {
    if session.pending_tip_notifications.is_empty() || session.inspecting_cg(&library) { return; }
    let ids = std::mem::take(&mut session.pending_tip_notifications);
    for request in tip_unlock_notices(session.locale, &library, &ids) {
        commands.write_message(request);
    }
}

fn sync_achievements(
    session: Res<Session>,
    library: Res<GameLibrary>,
    mut prefs: ResMut<Preferences>,
    store: Res<SaveStore>,
    mut commands: Commands,
) {
    if !session.is_changed() {
        return;
    }
    let mut candidate_ids: Vec<&str> = session_achievement_ids(&session);
    let mut gallery_snapshot = session.clone();
    gallery_snapshot
        .unlocked
        .extend(prefs.unlocked_gallery.iter().cloned());
    if prefs.unlocked_achievements.contains("ACH_TRUE_ENDING")
        || candidate_ids.contains(&"ACH_TRUE_ENDING")
    {
        gallery_snapshot.unlocked.insert("CG/ep1_true_ending".into());
    }
    let cg_entries = sorted_cg_entries(&library);
    let unlocked_cgs = cg_entries
        .iter()
        .filter(|(id, _, _)| cg_is_unlocked(&gallery_snapshot, &library, id))
        .count();
    for id in achievement::cg_collection_achievements(unlocked_cgs, cg_entries.len()) {
        if !candidate_ids.contains(&id) {
            candidate_ids.push(id);
        }
    }
    let newly_unlocked = candidate_ids
        .into_iter()
        .filter(|id| !prefs.unlocked_achievements.contains(*id))
        .map(str::to_owned)
        .collect::<Vec<_>>();
    if newly_unlocked.is_empty() {
        return;
    }
    for id in &newly_unlocked {
        prefs.unlocked_achievements.insert(id.clone());
    }
    store.save_preferences(&prefs);
    for id in newly_unlocked {
        commands.write_message(ToastRequest::info(achievement::unlocked_message(
            session.locale,
            &id,
        )));
    }
}

fn gallery_session(
    state: &AppState,
    store: &SaveStore,
    session: &Session,
    prefs: &Preferences,
) -> Session {
    let mut saved = if *state == AppState::Title {
        store.load("quick").unwrap_or_else(|_| session.clone())
    } else {
        session.clone()
    };
    saved.locale = session.locale;
    saved.unlocked.extend(prefs.unlocked_gallery.iter().cloned());
    // Recover rewards for clears saved before the credits transition persisted them.
    let earned = |id: &str| prefs.unlocked_achievements.contains(id)
        || saved.unlocked.contains(&format!("Achievement/{id}"));
    let true_end = earned("ACH_TRUE_ENDING");
    if true_end || earned("ACH_EP1_CLEAR") || earned("ACH_NORMAL_ENDING") {
        saved.unlocked.insert("BGM/崇正学堂校歌".into());
    }
    if true_end {
        saved.unlocked.insert("CG/ep1_true_ending".into());
    }
    saved
}

fn sync_gallery_unlocks(
    session: Res<Session>,
    library: Res<GameLibrary>,
    mut prefs: ResMut<Preferences>,
    store: Res<SaveStore>,
) {
    if !session.is_changed() {
        return;
    }
    let mut changed = false;
    for id in &session.unlocked {
        let lower = id.trim_matches('"').replace('\\', "/").to_ascii_lowercase();
        if (lower.starts_with("cg/") || lower.starts_with("bgm/"))
            && library.unlock_is_enabled(id)
            && prefs.unlocked_gallery.insert(id.clone())
        {
            changed = true;
        }
    }
    if changed {
        store.save_preferences(&prefs);
    }
}

fn resume_hidden_frame(session: &mut Session, library: &GameLibrary) {
    if session.inspecting_cg(library) {
        session.wait_remaining = 0.0;
        session.advance(library);
    } else if !session.holding_clean_cg(library) {
        session.printer_visible = true;
    }
}

fn tick_runtime(
    time: Res<Time>,
    mut session: ResMut<Session>,
    library: Res<GameLibrary>,
    modal: Query<Entity, With<ModalRoot>>,
) {
    if session.paused || !modal.is_empty() || session.wait_remaining <= 0.0 {
        return;
    }
    if session.inspecting_cg(&library) {
        if session.skip {
            resume_hidden_frame(&mut session, &library);
            return;
        }
        if !session.auto { return; }
    }
    session.wait_remaining = (session.wait_remaining - time.delta_secs()).max(0.0);
    if session.wait_remaining == 0.0 {
        session.advance(&library);
    }
}

// Keep all framed props above the toolbar, including their legacy saved poses.
// Clamp the fitted lower edge, not the portrait layer or serialized coordinates.
fn prop_card_bottom_percent(bottom: f32, stage_floor: f32, stage_height: f32, viewport_height: f32) -> f32 {
    let safe_edge = viewport_height - TOOLBAR_BOTTOM - TOOLBAR_HEIGHT - 28.0 * UNITY_UI_SCALE;
    bottom.max((stage_floor - safe_edge) * 100.0 / stage_height.max(1.0))
}

// Fit the original image into the animated stage slot, never stretch its pixels.
// People keep their foot baseline; prop cards keep their top edge above the printer.
fn fitted_stage_image(slot: Vec2, source: Option<Vec2>, top_aligned: bool) -> (Vec2, Vec2) {
    let Some(source) = source.filter(|size| size.x > 0.0 && size.y > 0.0) else {
        return (slot, Vec2::ZERO);
    };
    let stage = Vec2::new(GAME_REFERENCE_WIDTH, GAME_REFERENCE_HEIGHT);
    let pixels = slot * stage / 100.0;
    let scale = (pixels.x / source.x).min(pixels.y / source.y);
    let fitted = source * scale / stage * 100.0;
    let inset = Vec2::new((slot.x - fitted.x) * 0.5,
        if top_aligned { slot.y - fitted.y } else { 0.0 });
    (fitted, inset)
}

#[allow(clippy::too_many_arguments)]
#[derive(SystemParam)]
struct ChapterTitleSceneQueries<'w, 's> {
    overlays: Query<
        'w,
        's,
        (&'static mut Node, &'static mut BackgroundColor),
        (
            With<ChapterTitleOverlay>,
            Without<ChapterTitleStage>,
            Without<chapter_title_fx::ChapterTitleInkCloud>,
            Without<chapter_title_fx::ChapterTitleBrushReveal>,
            Without<chapter_title_fx::ChapterTitleSideReveal>,
            Without<chapter_title_fx::ChapterTitleDividerReveal>,
            Without<chapter_title_fx::ChapterTitleMote>,
            Without<ActorLayer>,
            Without<GameBackground>,
            Without<PreviousBackground>,
            Without<ActorImage>,
            Without<DialoguePanel>,
            Without<GameControlPanel>,
        ),
    >,
    stages: Query<
        'w,
        's,
        &'static mut Node,
        (
            With<ChapterTitleStage>,
            Without<ChapterTitleOverlay>,
            Without<chapter_title_fx::ChapterTitleInkCloud>,
            Without<chapter_title_fx::ChapterTitleBrushReveal>,
            Without<chapter_title_fx::ChapterTitleSideReveal>,
            Without<chapter_title_fx::ChapterTitleDividerReveal>,
            Without<chapter_title_fx::ChapterTitleMote>,
            Without<ActorLayer>,
            Without<GameBackground>,
            Without<PreviousBackground>,
            Without<ActorImage>,
            Without<DialoguePanel>,
            Without<GameControlPanel>,
        ),
    >,
}

fn animate_scene(
    mut commands: Commands,
    library: Res<GameLibrary>,
    images: Res<Assets<Image>>,
    time: Res<Time>,
    session: Res<Session>,
    mut rendered: ResMut<Rendered>,
    ui_scale: Res<UiScale>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut backgrounds: Query<
        (&mut Node, &mut ImageNode),
        (
            With<GameBackground>,
            Without<PreviousBackground>,
            Without<ChapterTitleOverlay>,
            Without<ChapterTitleStage>,
            Without<chapter_title_fx::ChapterTitleInkCloud>,
            Without<chapter_title_fx::ChapterTitleBrushReveal>,
        ),
    >,
    mut previous_backgrounds: Query<
        (&mut Node, &mut ImageNode),
        (
            With<PreviousBackground>,
            Without<GameBackground>,
            Without<ActorImage>,
            Without<ActorLayer>,
            Without<DialoguePanel>,
            Without<ChapterTitleOverlay>,
            Without<ChapterTitleStage>,
            Without<chapter_title_fx::ChapterTitleInkCloud>,
            Without<chapter_title_fx::ChapterTitleBrushReveal>,
        ),
    >,
    mut actor_layers: Query<
        &mut Node,
        (
            With<ActorLayer>,
            Without<GameBackground>,
            Without<PreviousBackground>,
            Without<ActorImage>,
            Without<DialoguePanel>,
            Without<ChapterTitleOverlay>,
            Without<ChapterTitleStage>,
            Without<chapter_title_fx::ChapterTitleInkCloud>,
            Without<chapter_title_fx::ChapterTitleBrushReveal>,
            Without<chapter_title_fx::ChapterTitleSideReveal>,
            Without<chapter_title_fx::ChapterTitleDividerReveal>,
            Without<chapter_title_fx::ChapterTitleMote>,
        ),
    >,
    mut actors: Query<
        (Entity, &mut ActorImage, &mut Node, &mut ImageNode),
        (
            Without<ActorLayer>,
            Without<GameBackground>,
            Without<PreviousBackground>,
            Without<DialoguePanel>,
            Without<ChapterTitleOverlay>,
            Without<ChapterTitleStage>,
            Without<chapter_title_fx::ChapterTitleInkCloud>,
            Without<chapter_title_fx::ChapterTitleBrushReveal>,
        ),
    >,
    mut panels: Query<
        &mut Node,
        (
            With<DialoguePanel>,
            Without<ActorLayer>,
            Without<GameBackground>,
            Without<PreviousBackground>,
            Without<ActorImage>,
            Without<GameControlPanel>,
            Without<ChapterTitleOverlay>,
            Without<ChapterTitleStage>,
            Without<chapter_title_fx::ChapterTitleInkCloud>,
            Without<chapter_title_fx::ChapterTitleBrushReveal>,
            Without<chapter_title_fx::ChapterTitleSideReveal>,
            Without<chapter_title_fx::ChapterTitleDividerReveal>,
            Without<chapter_title_fx::ChapterTitleMote>,
        ),
    >,
    mut control_panels: Query<
        &mut Node,
        (
            With<GameControlPanel>,
            Without<DialoguePanel>,
            Without<ActorLayer>,
            Without<GameBackground>,
            Without<PreviousBackground>,
            Without<ActorImage>,
            Without<ChapterTitleOverlay>,
            Without<ChapterTitleStage>,
            Without<chapter_title_fx::ChapterTitleInkCloud>,
            Without<chapter_title_fx::ChapterTitleBrushReveal>,
            Without<chapter_title_fx::ChapterTitleSideReveal>,
            Without<chapter_title_fx::ChapterTitleDividerReveal>,
            Without<chapter_title_fx::ChapterTitleMote>,
        ),
    >,
    mut chapter_title: ChapterTitleSceneQueries,
) {
    let delta = time.delta_secs();
    rendered.background_fade =
        (rendered.background_fade + delta / rendered.background_duration.max(0.01)).min(1.0);

    rendered.camera_elapsed += delta;
    let t = (rendered.camera_elapsed / rendered.camera_duration.max(0.01)).clamp(0.0, 1.0);
    let t = t * t * (3.0 - 2.0 * t);
    rendered.camera_current = CameraState {
        offset_x: rendered.camera_from.offset_x
            + (rendered.camera_target.offset_x - rendered.camera_from.offset_x) * t,
        offset_y: rendered.camera_from.offset_y
            + (rendered.camera_target.offset_y - rendered.camera_from.offset_y) * t,
        zoom: rendered.camera_from.zoom
            + (rendered.camera_target.zoom - rendered.camera_from.zoom) * t,
    };

    if let Some(shake) = &session.shake
        && shake.serial != rendered.shake_serial
    {
        rendered.shake_serial = shake.serial;
        rendered.shake_elapsed = 0.0;
        rendered.shake_target = Some(shake.target.clone());
        rendered.shake_strength = shake.strength;
        rendered.shake_duration = shake.duration;
    }
    rendered.shake_elapsed += delta;
    let shake_progress = (rendered.shake_elapsed / rendered.shake_duration.max(0.01)).min(1.0);
    let pulse = if shake_progress < 1.0 {
        (rendered.shake_elapsed * std::f32::consts::TAU * 16.0).sin()
            * (1.0 - shake_progress)
            * rendered.shake_strength
            * 0.55
    } else {
        0.0
    };
    let camera_shake = matches!(rendered.shake_target, Some(ShakeTarget::Camera))
        .then_some(pulse)
        .unwrap_or(0.0);
    let background_shake = matches!(rendered.shake_target, Some(ShakeTarget::Background))
        .then_some(pulse)
        .unwrap_or(0.0);

    let camera = rendered.camera_current;
    let scale = (1.0 + camera.zoom).clamp(0.35, 2.5);
    let size = 100.0 * scale;
    let left = (100.0 - size) * 0.5 + camera.offset_x * 4.0 + camera_shake;
    let top = (100.0 - size) * 0.5 - camera.offset_y * 4.0 + camera_shake * 0.45;
    let background_alpha = if rendered
        .background_transition
        .eq_ignore_ascii_case("Pixelate")
    {
        (rendered.background_fade * 8.0).floor() / 8.0
    } else {
        rendered.background_fade
    };
    let ui_scale = ui_scale.0.max(0.001);
    let viewport = windows
        .single()
        .map(|window| Vec2::new(window.width() / ui_scale, window.height() / ui_scale))
        .unwrap_or(Vec2::new(GAME_REFERENCE_WIDTH, GAME_REFERENCE_HEIGHT));
    let active_chapter_title =
        crate::model::chapter_title_index(rendered.background.as_deref()).is_some();
    for (mut node, mut image) in &mut backgrounds {
        node.width = percent(size);
        node.height = percent(size);
        node.left = percent(left + background_shake);
        node.top = percent(top + background_shake * 0.45);
        image.color = if active_chapter_title {
            Color::NONE
        } else {
            image.color.with_alpha(background_alpha)
        };
    }
    for (mut node, mut image) in &mut previous_backgrounds {
        node.width = percent(size);
        node.height = percent(size);
        node.left = percent(left + background_shake);
        node.top = percent(top + background_shake * 0.45);
        image.color = image.color.with_alpha(1.0 - background_alpha);
    }
    let stage_left = (viewport.x - GAME_REFERENCE_WIDTH) * 0.5;
    let stage_top = actor_stage_top(viewport.y, GAME_REFERENCE_HEIGHT);
    for mut node in &mut chapter_title.stages {
        node.left = px(stage_left);
        node.top = px(stage_top);
        node.width = px(GAME_REFERENCE_WIDTH);
        node.height = px(GAME_REFERENCE_HEIGHT);
    }
    let chapter_alpha = if active_chapter_title {
        Some(background_alpha)
    } else if rendered.chapter_title_leaving && rendered.background_fade < 1.0 {
        Some(1.0)
    } else {
        rendered.chapter_title_leaving = false;
        None
    };
    // Tie the HUD to the actual overlay (including its outgoing fade), not
    // just the session key. The click surface is a separate sibling.
    let (panel_display, toolbar_display) = dialogue_displays(
        &session, chapter_alpha.is_some() || pig_escape_active(&session, &library),
    );
    for mut node in &mut panels {
        node.display = panel_display;
    }
    for mut node in &mut control_panels {
        node.display = toolbar_display;
    }
    for (mut node, mut bg) in &mut chapter_title.overlays {
        if let Some(alpha) = chapter_alpha {
            node.display = Display::Flex;
            *bg = BackgroundColor(Color::WHITE.with_alpha(alpha));
        } else {
            node.display = Display::None;
        }
    }
    // The background deliberately follows the full viewport. Characters instead
    // live on a horizontally centered, floor-aligned 16:9 reference stage so a wide or tall browser window
    // can only scale them uniformly, never stretch them on one axis.
    let actor_width = GAME_REFERENCE_WIDTH * scale;
    let actor_height = GAME_REFERENCE_HEIGHT * scale;
    let actor_left = (viewport.x - actor_width) * 0.5
        + (camera.offset_x * 4.0 + camera_shake) * GAME_REFERENCE_WIDTH / 100.0;
    let actor_top = actor_stage_top(viewport.y, actor_height)
        + (-camera.offset_y * 4.0 + camera_shake * 0.45) * GAME_REFERENCE_HEIGHT / 100.0;
    for mut node in &mut actor_layers {
        node.width = px(actor_width);
        node.height = px(actor_height);
        node.left = px(actor_left);
        node.top = px(actor_top);
    }
    for (entity, mut actor, mut node, mut image) in &mut actors {
        let actor_shake = match &rendered.shake_target {
            Some(ShakeTarget::Character(id)) if id.eq_ignore_ascii_case(&actor.id) => pulse,
            _ => 0.0,
        };
        actor.age += delta;
        let progress = (actor.age / 0.35).clamp(0.0, 1.0);
        let eased = progress * progress * (3.0 - 2.0 * progress);
        actor.current_left = lerp(actor.start_left, actor.base_left, eased);
        actor.current_bottom = lerp(actor.start_bottom, actor.base_bottom, eased);
        actor.current_width = lerp(actor.start_width, actor.base_width, eased);
        actor.current_height = lerp(actor.start_height, actor.base_height, eased);
        actor.current_color = lerp_color(actor.start_color, actor.base_color, eased);
        let source_size = images.get(&image.image).map(|image| image.size().as_vec2());
        let (image_size, inset) = fitted_stage_image(
            Vec2::new(actor.current_width, actor.current_height),
            source_size,
            actor.id.eq_ignore_ascii_case("guanggao"),
        );
        node.left = percent(actor.current_left + actor_shake + inset.x);
        let bottom = actor.current_bottom + inset.y;
        node.bottom = percent(if actor.id.eq_ignore_ascii_case("guanggao") {
            prop_card_bottom_percent(bottom, actor_top + actor_height, actor_height, viewport.y)
        } else {
            bottom
        });
        node.width = percent(image_size.x);
        node.height = percent(image_size.y);
        let tint_alpha = actor.current_color.to_srgba().alpha;
        let visibility = if actor.removing {
            1.0 - eased
        } else if actor.fade_in {
            eased
        } else {
            1.0
        };
        image.color = actor.current_color.with_alpha(tint_alpha * visibility);
        if progress >= 1.0 {
            actor.fade_in = false;
        }
        if actor.removing && progress >= 1.0 {
            commands.entity(entity).despawn();
        }
    }
    if !session.printer.eq_ignore_ascii_case("Fullscreen") {
        let dialogue_left = ((viewport.x - DIALOGUE_PANEL_WIDTH) * 0.5).max(0.0);
        let (body_left, body_width) = dialogue_panel_geometry(session.locale, viewport.x, session.speaker.as_deref());
        let printer_shake = matches!(rendered.shake_target, Some(ShakeTarget::Printer))
            .then_some(pulse * 0.25 * GAME_REFERENCE_WIDTH / 100.0)
            .unwrap_or(0.0);
        for mut node in &mut panels {
            node.left = px(body_left + printer_shake);
            node.right = Val::Auto;
            node.width = px(body_width);
        }
        for mut node in &mut control_panels {
            node.left = Val::Auto;
            node.right = px(dialogue_left);
        }
    }
}

fn dialogue_displays(session: &Session, chapter_overlay_visible: bool) -> (Display, Display) {
    if chapter_overlay_visible || !session.printer_visible {
        (Display::None, Display::None)
    } else if session.printer.eq_ignore_ascii_case("Fullscreen") {
        (Display::Flex, Display::None)
    } else {
        (Display::Flex, Display::Flex)
    }
}

fn lerp(from: f32, to: f32, amount: f32) -> f32 {
    from + (to - from) * amount
}

fn lerp_color(from: Color, to: Color, amount: f32) -> Color {
    let from = from.to_srgba();
    let to = to.to_srgba();
    Color::srgba(
        lerp(from.red, to.red, amount),
        lerp(from.green, to.green, amount),
        lerp(from.blue, to.blue, amount),
        lerp(from.alpha, to.alpha, amount),
    )
}

fn animate_title(
    time: Res<Time>,
    mut elapsed: Local<f32>,
    frames: Res<TitleFrames>,
    images: Res<Assets<Image>>,
    mut base: Query<&mut ImageNode, (With<TitleFrameBase>, Without<TitleFrameBlend>)>,
    mut blend: Query<&mut ImageNode, (With<TitleFrameBlend>, Without<TitleFrameBase>)>,
) {
    if frames.0.len() < 2 {
        return;
    }
    *elapsed += time.delta_secs();
    let phase = *elapsed * 4.0;
    let index = phase.floor() as usize % frames.0.len();
    let next = (index + 1) % frames.0.len();
    for mut image in &mut base {
        if images.contains(&frames.0[index]) {
            image.image = frames.0[index].clone();
        }
        image.color = Color::WHITE;
    }
    for mut image in &mut blend {
        if images.contains(&frames.0[next]) {
            image.image = frames.0[next].clone();
            image.color = Color::WHITE.with_alpha(phase.fract());
        } else {
            image.color = Color::WHITE.with_alpha(0.0);
        }
    }
}

fn auto_advance(
    time: Res<Time>,
    mut timer: ResMut<AutoTimer>,
    mut session: ResMut<Session>,
    library: Res<GameLibrary>,
    modal: Query<Entity, With<ModalRoot>>,
    mut prefs: ResMut<Preferences>,
    store: Res<SaveStore>,
    mut reveal: ResMut<TextReveal>,
    mut rollback: ResMut<RollbackHistory>,
) {
    if !modal.is_empty()
        || session.paused
        || session.wait_remaining > 0.0
        || !session.choices.is_empty()
        || !reveal.complete()
    {
        timer.0.reset();
        return;
    }
    let skipping = session.skip && can_skip_current(&prefs, &session);
    let delay = if skipping {
        0.08
    } else {
        prefs.auto_delay.max(0.1)
    };
    timer
        .0
        .set_duration(std::time::Duration::from_secs_f32(delay));
    if (session.auto || skipping) && timer.0.tick(time.delta()).just_finished() {
        if reveal.next_page() {
            timer.0.reset();
            return;
        }
        if mark_current_read(&mut prefs, &session) {
            store.save_preferences(&prefs);
        }
        push_rollback_snapshot(&mut rollback, &session);
        session.advance(&library)
    }
}

fn modal_shell(
    commands: &mut Commands,
    assets: &AssetServer,
    locale: Locale,
    title: &str,
    body: impl FnOnce(&mut ChildSpawnerCommands),
) {
    let font = assets.load(ui_font(locale));
    commands
        .spawn((
            ModalRoot,
            ImageNode::new(assets.load("assets/ui/A35.png")).with_mode(NodeImageMode::Stretch),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0., 0., 0., 0.72)),
            GlobalZIndex(50),
        ))
        .with_children(|shade| {
            shade
                .spawn((
                    Node {
                        width: px(GAME_REFERENCE_WIDTH * 0.68),
                        min_width: px(GAME_REFERENCE_WIDTH * 0.68),
                        max_width: px(GAME_REFERENCE_WIDTH * 0.68),
                        max_height: px(GAME_REFERENCE_HEIGHT * 0.86),
                        flex_shrink: 0.0,
                        padding: if locale == Locale::Mongolian {
                            // Keep the vertical return button in its own
                            // right-hand gutter instead of letting it cover the
                            // final save slot, chapter, track, or glossary card.
                            UiRect::new(px(96), px(104), px(28), px(28))
                        } else {
                            UiRect::all(px(32))
                        },
                        flex_direction: FlexDirection::Column,
                        row_gap: px(18),
                        border: UiRect::all(px(2)),
                        border_radius: BorderRadius::all(px(8)),
                        overflow: Overflow::clip_y(),
                        ..default()
                    },
                    BackgroundColor(PAPER),
                    BorderColor::all(BLUE),
                ))
                .with_children(|panel| {
                    if locale == Locale::Mongolian {
                        panel
                            .spawn((Node {
                                position_type: PositionType::Absolute,
                                left: px(24),
                                top: px(24),
                                width: px(64),
                                height: px(140),
                                flex_direction: FlexDirection::Row,
                                column_gap: px(3),
                                overflow: Overflow::clip(),
                                ..default()
                            },))
                            .with_children(|columns| {
                                spawn_mongolian_columns(
                                    columns, &font, title, 27.0, BLUE, 9, 130.0, 29.0,
                                );
                            });
                    } else {
                        panel.spawn((
                            Text::new(title),
                            TextFont {
                                font: font.clone(),
                                font_size: 36.,
                                ..default()
                            },
                            TextColor(BLUE),
                        ));
                    }
                    body(panel);
                    let mut close = panel.spawn((
                        Button,
                        UiAction::CloseModal,
                        if locale == Locale::Mongolian {
                            Node {
                                position_type: PositionType::Absolute,
                                right: px(20),
                                bottom: px(20),
                                width: px(72),
                                height: px(146),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..default()
                            }
                        } else {
                            Node {
                                align_self: AlignSelf::FlexEnd,
                                padding: UiRect::axes(px(24), px(10)),
                                ..default()
                            }
                        },
                        BackgroundColor(BLUE),
                    ));
                    if locale == Locale::Mongolian {
                        close.with_children(|button| {
                            button
                                .spawn((Node {
                                    width: px(38),
                                    height: px(104),
                                    flex_direction: FlexDirection::Row,
                                    overflow: Overflow::clip(),
                                    ..default()
                                },))
                                .with_children(|columns| {
                                    spawn_mongolian_columns(
                                        columns,
                                        &font,
                                        ui(locale, "返回", "戻る", MN_UI_BACK),
                                        22.0,
                                        Color::WHITE,
                                        8,
                                        100.0,
                                        27.0,
                                    );
                                });
                        });
                    } else {
                        close.with_child((
                            Text::new(ui(locale, "返回", "戻る", MN_UI_BACK)),
                            TextFont {
                                font: font.clone(),
                                font_size: 22.,
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    }
                });
        });
}

fn spawn_test_menu(
    commands: &mut Commands,
    assets: &AssetServer,
    locale: Locale,
    library: &GameLibrary,
) {
    if !crate::build_mode::test_menu_enabled() {
        return;
    }
    let font = assets.load(ui_font(locale));
    let chinese_font: Handle<Font> = assets.load(FONT);
    let tip_count = library.tips(locale).len();
    let read_count = library.all_read_positions(locale).len();
    modal_shell(
        commands,
        assets,
        locale,
        ui(locale, "测试菜单", "テストメニュー", "ᠰᠢᠯᠭᠠᠯᠲᠠ"),
        |panel| {
            panel.spawn((
                Text::new(if locale == Locale::TraditionalChinese {
                    format!("已將全部 {read_count} 段劇情標記為已讀；跳轉後可按住空白鍵快轉。")
                } else {
                    ui(
                        locale,
                        &format!("已将全部 {read_count} 条剧情标记为已读；跳转后可按住空格快进。"),
                        &format!("全 {read_count} 件を既読にしました。ジャンプ後はスペース長押しで早送りできます。"),
                        "ᠪᠦᠬᠦ ᠵᠦᠴᠦᠭᠡ ᠶᠢ ᠤᠩᠰᠢᠭᠰᠠᠨ ᠢᠶᠠᠷ ᠲᠡᠮᠳᠡᠭᠯᠡᠪᠡ",
                    ).to_string()
                }),
                TextFont {
                    font: if locale == Locale::Mongolian {
                        chinese_font.clone()
                    } else {
                        font.clone()
                    },
                    font_size: 18.0,
                    ..default()
                },
                TextColor(BLUE),
            ));
            let chinese_label = format!("打开全部词条（{tip_count}）");
            if locale == Locale::Mongolian {
                test_jump_bilingual_button(
                    panel,
                    &font,
                    &chinese_font,
                    "ᠪᠦᠬᠦ ᠲᠠᠶᠢᠯᠪᠤᠷᠢ",
                    &chinese_label,
                    UiAction::OpenAllTips,
                );
            } else {
                let label = if locale == Locale::Japanese {
                    format!("全用語を開く（{tip_count}）")
                } else {
                    chinese_label
                };
                test_jump_text_button(panel, &font, &label, UiAction::OpenAllTips);
            }

            panel.spawn((
                Text::new(ui(locale, "快速跳转", "クイックジャンプ", "ᠲᠦᠷᠭᠡᠨ ᠰᠢᠯᠵᠢᠬᠦ")),
                TextFont {
                    font: font.clone(),
                    font_size: 20.0,
                    ..default()
                },
                TextColor(BLUE),
            ));
            panel
                .spawn((Node {
                    width: percent(100),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(7),
                    ..default()
                },))
                .with_children(|list| {
                    for entry in TEST_JUMP_ENTRIES {
                        if library.script(locale, entry.script).is_none() {
                            continue;
                        }
                        if locale == Locale::Mongolian {
                            test_jump_bilingual_button(
                                list,
                                &font,
                                &chinese_font,
                                entry.title_mn,
                                entry.title_zh,
                                UiAction::TestChapter(entry.script),
                            );
                        } else {
                            let label = ui(locale, entry.title_zh, entry.title_ja, entry.title_mn);
                            test_jump_text_button(
                                list,
                                &font,
                                label,
                                UiAction::TestChapter(entry.script),
                            );
                        }
                    }
                });
        },
    );
}

fn should_prompt_demo_store(is_demo: bool, external_store_enabled: bool, store_url: &str) -> bool {
    is_demo && external_store_enabled && crate::build_mode::is_valid_external_url(store_url)
}

fn confirmation_message(locale: Locale, action: ConfirmationAction) -> &'static str {
    match action {
        ConfirmationAction::ToTitle => ui(
            locale,
            "确定要返回标题画面吗？\n所有未保存的游戏进度都将丢失。",
            "タイトル画面に戻りますか？\n保存されていないゲーム進行は失われます。",
            "ᠭᠠᠷᠴᠠᠭ ᠤᠨ ᠳᠡᠯᠭᠡᠴᠡ ᠳ᠋ᠦ ᠪᠤᠴᠠᠬᠤ ᠤᠤ?",
        ),
        ConfirmationAction::OverwriteSave { .. } => ui(
            locale,
            "确定要覆盖这个存档吗？",
            "このセーブデータを上書きしますか？",
            "ᠡᠨᠡ ᠬᠠᠳᠠᠭᠠᠯᠠᠯᠲᠠ ᠶᠢ ᠳᠠᠷᠤᠵᠤ ᠪᠢᠴᠢᠬᠦ ᠤᠤ?",
        ),
        ConfirmationAction::OpenStoreUrl => match locale {
            Locale::Chinese => "试玩版已结束。\n是否前往商店页面查看完整版？",
            Locale::TraditionalChinese => "試玩版已結束。\n是否前往商店頁面查看完整版？",
            Locale::Japanese => "体験版はここまでです。\nストアページで製品版をご覧になりますか？",
            Locale::English => "The demo has ended.\nOpen the store page for the full version?",
            Locale::Russian => "Демоверсия завершена.\nОткрыть страницу полной версии в магазине?",
            Locale::Mongolian => "ᠪᠦᠷᠢᠨ ᠬᠤᠪᠢᠯᠪᠠᠷᠢ ᠶᠢ ᠦᠵᠡᠬᠦ ᠤᠤ?",
            Locale::MongolianCyrillic => "Туршилтын хувилбар дууслаа.\nДэлгүүрийн хуудсыг нээх үү?",
        },
    }
}

fn spawn_confirmation(
    commands: &mut Commands,
    assets: &AssetServer,
    locale: Locale,
    action: ConfirmationAction,
    return_to: ConfirmationReturn,
) {
    if locale == Locale::Mongolian {
        mongolian_confirmation::spawn(commands, assets, action, return_to);
        return;
    }
    let font = assets.load(ui_font(locale));
    commands
        .spawn((
            ModalRoot,
            controller::ControllerPromptKind::Confirmation,
            ImageNode::new(assets.load("assets/ui/icons/pattern_bg.png"))
                .with_mode(NodeImageMode::Tiled {
                    tile_x: true,
                    tile_y: true,
                    stretch_value: 1.0,
                }),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(999),
        ))
        .with_children(|shade| {
            shade
                .spawn((
                    Node {
                        width: px(600.0 * UNITY_UI_SCALE),
                        padding: UiRect::new(
                            px(10.0 * UNITY_UI_SCALE),
                            px(10.0 * UNITY_UI_SCALE),
                            px(25.0 * UNITY_UI_SCALE),
                            px(10.0 * UNITY_UI_SCALE),
                        ),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(25.0 * UNITY_UI_SCALE),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.392_156_87)),
                ))
                .with_children(|panel| {
                    panel.spawn((
                        Text::new(confirmation_message(locale, action)),
                        TextFont {
                            font: font.clone(),
                            font_size: 25.0 * UNITY_UI_SCALE,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                        TextLayout::new_with_justify(Justify::Center),
                        Node {
                            width: percent(100),
                            min_height: px(50.0 * UNITY_UI_SCALE),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                    ));
                    panel
                        .spawn((Node {
                            width: percent(100),
                            height: px(50.0 * UNITY_UI_SCALE),
                            column_gap: px(10.0 * UNITY_UI_SCALE),
                            ..default()
                        },))
                        .with_children(|buttons| {
                            confirmation_button(
                                buttons,
                                &font,
                                ui(locale, "是", "はい", "ᠲᠡᠢᠢᠮᠦ"),
                                UiAction::Confirm(action),
                            );
                            confirmation_button(
                                buttons,
                                &font,
                                ui(locale, "否", "いいえ", "ᠦᠭᠡᠢ"),
                                UiAction::CancelConfirmation(return_to),
                            );
                        });
                });
        });
}

fn confirmation_button(
    parent: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    label: &str,
    action: UiAction,
) {
    parent
        .spawn((
            Button,
            ConfirmationButton,
            action,
            Node {
                flex_grow: 1.0,
                height: percent(100),
                column_gap: px(10.0 * UNITY_UI_SCALE),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.392_156_87)),
        ))
        .with_children(|button| {
            button.spawn((
                Text::new(label),
                TextFont {
                    font: font.clone(),
                    font_size: 25.0 * UNITY_UI_SCALE,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

fn spawn_pause(commands: &mut Commands, assets: &AssetServer, locale: Locale) {
    if locale == Locale::Mongolian {
        mongolian_pause::spawn(commands, assets);
        return;
    }
    let font = assets.load(ui_font(locale));
    commands
        .spawn((
            ModalRoot,
            controller::ControllerPromptKind::Pause,
            ImageNode::new(assets.load("assets/ui/icons/pattern_bg.png"))
                .with_mode(NodeImageMode::Tiled {
                    tile_x: true,
                    tile_y: true,
                    stretch_value: 1.0,
                }),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(50),
        ))
        .with_children(|shade| {
            shade
                .spawn((
                    Node {
                        width: px(210.0 * UNITY_UI_SCALE),
                        height: px(275.0 * UNITY_UI_SCALE),
                        padding: UiRect::vertical(px(10.0 * UNITY_UI_SCALE)),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(0.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.509_803_95)),
                ))
                .with_children(|panel| {
                    for (label, action) in PAUSE_ACTIONS {
                        pause_button(
                            panel,
                            &font,
                            pause_label(locale, label),
                            action,
                        );
                    }
                });
        });
}

fn pause_button(
    parent: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    label: &str,
    action: UiAction,
) {
    parent
        .spawn((
            Button,
            ControlButton,
            action,
            Node {
                width: percent(100),
                flex_grow: 1.0,
                column_gap: px(8.0 * UNITY_UI_SCALE),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .with_children(|button| {
            button.spawn((
                Text::new(label),
                TextFont {
                    font: font.clone(),
                    font_size: 23.0 * UNITY_UI_SCALE,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
}
fn spawn_title_settings(
    commands: &mut Commands,
    assets: &AssetServer,
    session: &Session,
    prefs: &Preferences,
    tab: SettingsTab,
) {
    if session.locale == Locale::Mongolian {
        mongolian_settings::spawn(commands, assets, prefs, tab);
    } else {
        spawn_standard_settings(commands, assets, session.locale, prefs, tab);
    }
}

fn voice_volume_label(locale: Locale) -> &'static str {
    ui(locale, "配音音量", "ボイス音量", "")
}

fn cyrillic_settings_labels(tab: SettingsTab) -> [(&'static str, f32); 4] {
    let labels = match tab {
        SettingsTab::Basic => [("语言", 336.0), ("显示模式", 442.0), ("分辨率", 560.0), ("画质", 681.0)],
        SettingsTab::Text => [("文字速度", 335.0), ("自动播放间隔", 460.0), ("跳过模式", 582.0), ("字体大小", 707.0)],
        SettingsTab::Sound => [("主音量", 348.0), ("音乐音量", 455.0), ("音效音量", 578.0), ("配音音量", 691.0)],
        SettingsTab::Controller => [("按键图标", 336.0), ("确认键位", 442.0), ("按键提示", 560.0), ("电视安全区", 681.0)],
    };
    labels.map(|(label, top)| (cyrillic_ui(label), top))
}

fn controller_settings_labels(locale: Locale) -> [(&'static str, f32); 4] {
    match locale {
        Locale::Chinese => [("按键图标", 336.0), ("确认键位", 442.0), ("按键提示", 560.0), ("电视安全区", 681.0)],
        Locale::TraditionalChinese => [("按鍵圖示", 336.0), ("確認鍵位", 442.0), ("按鍵提示", 560.0), ("電視安全區", 681.0)],
        Locale::Japanese => [("ボタン表示", 336.0), ("決定ボタン", 442.0), ("操作ガイド", 560.0), ("安全領域", 681.0)],
        Locale::Russian => [("Иконки кнопок", 336.0), ("Подтверждение", 442.0), ("Подсказки", 560.0), ("Зона экрана", 681.0)],
        Locale::MongolianCyrillic => [("Товчны дүрс", 336.0), ("Баталгаажуулах", 442.0), ("Гарын авлага", 560.0), ("Дэлгэцийн хүрээ", 681.0)],
        _ => [("Button Icons", 336.0), ("Confirm Button", 442.0), ("Button Prompts", 560.0), ("TV Safe Area", 681.0)],
    }
}

fn controller_settings_tab_label(locale: Locale) -> &'static str {
    match locale {
        Locale::Chinese => "手柄设置",
        Locale::TraditionalChinese => "手把設定",
        Locale::Japanese => "コントローラー",
        Locale::Russian => "Геймпад",
        Locale::MongolianCyrillic => "Удирдлага",
        _ => "Controller",
    }
}

fn controller_glyph_label(locale: Locale, style: crate::save::ControllerGlyphStyle) -> &'static str {
    match style {
        crate::save::ControllerGlyphStyle::Auto => match locale {
            Locale::Chinese => "自动",
            Locale::TraditionalChinese => "自動",
            Locale::Japanese => "自動",
            Locale::Russian => "Авто",
            Locale::MongolianCyrillic => "Авто",
            _ => "Auto",
        },
        crate::save::ControllerGlyphStyle::Xbox => "Xbox / Deck",
        crate::save::ControllerGlyphStyle::PlayStation => "PlayStation",
        crate::save::ControllerGlyphStyle::Nintendo => "Switch",
    }
}

fn controller_confirm_label(locale: Locale, mode: crate::save::ControllerConfirmMode) -> &'static str {
    match mode {
        crate::save::ControllerConfirmMode::Auto => match locale {
            Locale::Chinese => "自动（按手柄）",
            Locale::TraditionalChinese => "自動（依手把）",
            Locale::Japanese => "自動（機種別）",
            Locale::Russian => "Авто",
            Locale::MongolianCyrillic => "Авто",
            _ => "Auto",
        },
        crate::save::ControllerConfirmMode::Standard => match locale {
            Locale::Chinese => "下键确认 (A/✕)",
            Locale::TraditionalChinese => "下鍵確認 (A/✕)",
            Locale::Japanese => "下ボタン (A/✕)",
            Locale::Russian => "Нижняя (A/✕)",
            Locale::MongolianCyrillic => "Доод (A/✕)",
            _ => "South (A/✕)",
        },
        crate::save::ControllerConfirmMode::Swapped => match locale {
            Locale::Chinese => "右键确认 (B/○)",
            Locale::TraditionalChinese => "右鍵確認 (B/○)",
            Locale::Japanese => "右ボタン (A/○)",
            Locale::Russian => "Правая (B/○)",
            Locale::MongolianCyrillic => "Баруун (B/○)",
            _ => "East (B/○)",
        },
    }
}

fn tv_safe_zone_label(locale: Locale, zone: crate::save::TvSafeZone) -> &'static str {
    match zone {
        crate::save::TvSafeZone::Off => match locale {
            Locale::Chinese | Locale::TraditionalChinese => "100%（默认）",
            Locale::Japanese => "100%（標準）",
            _ => "100%",
        },
        crate::save::TvSafeZone::Compact95 => "95%",
        crate::save::TvSafeZone::Console90 => match locale {
            Locale::Chinese | Locale::TraditionalChinese => "90%（TV）",
            Locale::Japanese => "90%（TV）",
            _ => "90% (TV)",
        },
    }
}

fn settings_value_label(locale: Locale, value: &str) -> &str {
    match locale {
        Locale::Chinese => match value {
            "Windowed" => "窗口模式",
            "Borderless" => "无边框全屏",
            "Very Low" => "最低",
            "Low" => "低",
            "Medium" => "中",
            "High" => "高",
            "Very High" => "很高",
            "Ultra" => "超高",
            "Read Only" => "仅已读",
            "Everything" => "全部",
            "Small" => "小",
            "Default" => "标准",
            "Large" => "大",
            "Extra Large" => "特大",
            "ON" => "开启",
            "OFF" => "关闭",
            _ => value,
        },
        Locale::TraditionalChinese => match value {
            "Windowed" => "視窗模式",
            "Borderless" => "無邊框全螢幕",
            "Very Low" => "最低",
            "Low" => "低",
            "Medium" => "中",
            "High" => "高",
            "Very High" => "很高",
            "Ultra" => "超高",
            "Read Only" => "僅已讀",
            "Everything" => "全部",
            "Small" => "小",
            "Default" => "標準",
            "Large" => "大",
            "Extra Large" => "特大",
            "ON" => "開啟",
            "OFF" => "關閉",
            _ => value,
        },
        Locale::English => crate::english::ui(value),
        Locale::Russian => crate::russian::setting_value(value),
        Locale::MongolianCyrillic => cyrillic_ui(value),
        Locale::Japanese => match value {
            "Windowed" => "ウィンドウ",
            "Borderless" => "ボーダーレス全画面",
            "Very Low" => "最低",
            "Low" => "低",
            "Medium" => "中",
            "High" => "高",
            "Very High" => "最高",
            "Ultra" => "最高品質",
            "Read Only" => "既読のみ",
            "Everything" => "すべて",
            "Small" => "小",
            "Default" => "標準",
            "Large" => "大",
            "Extra Large" => "特大",
            _ => value,
        },
        _ => value,
    }
}

fn english_settings_labels(tab: SettingsTab) -> [(&'static str, f32); 4] {
    let sources = match tab {
        SettingsTab::Basic => [("语言", 336.0), ("显示模式", 442.0), ("分辨率", 560.0), ("画质", 681.0)],
        SettingsTab::Text => [("文字速度", 335.0), ("自动播放间隔", 460.0), ("跳过模式", 582.0), ("字体大小", 707.0)],
        SettingsTab::Sound => [("主音量", 348.0), ("音乐音量", 455.0), ("音效音量", 578.0), ("语音音量", 691.0)],
        SettingsTab::Controller => [("按键图标", 336.0), ("确认键位", 442.0), ("按键提示", 560.0), ("电视安全区", 681.0)],
    };
    sources.map(|(source, top)| (crate::english::ui(source), top))
}

fn russian_settings_labels(tab: SettingsTab) -> [(&'static str, f32); 4] {
    let sources = match tab {
        SettingsTab::Basic => [("语言", 336.0), ("显示模式", 442.0), ("分辨率", 560.0), ("画质", 681.0)],
        SettingsTab::Text => [("文字速度", 335.0), ("自动播放间隔", 460.0), ("跳过模式", 582.0), ("字体大小", 707.0)],
        SettingsTab::Sound => [("主音量", 348.0), ("音乐音量", 455.0), ("音效音量", 578.0), ("语音音量", 691.0)],
        SettingsTab::Controller => [("按键图标", 336.0), ("确认键位", 442.0), ("按键提示", 560.0), ("电视安全区", 681.0)],
    };
    sources.map(|(source, top)| (crate::russian::ui(source), top))
}

fn spawn_standard_settings(
    commands: &mut Commands,
    assets: &AssetServer,
    locale: Locale,
    prefs: &Preferences,
    tab: SettingsTab,
) {
    spawn_standard_settings_with_display_options(
        commands,
        assets,
        locale,
        prefs,
        tab,
        crate::build_mode::desktop_display_settings_enabled(),
    );
}

const BASIC_SETTINGS_LABELS_CN: &str = "assets/ui/A29.png";
const BASIC_SETTINGS_LABELS_JA: &str = "assets/ui/JPA29.png";
const LIVE2D_LABEL_CN: &str = "assets/ui/live2d-label-cn.png";
const LIVE2D_LABEL_JA: &str = "assets/ui/live2d-label-ja.png";
const BASIC_FIELD_HEIGHT: f32 = 76.;
const TEXT_SETTINGS_LABELS_CN: &str = "assets/ui/A29-1-labels-cn.png";
const TEXT_SETTINGS_LABELS_JA: &str = "assets/ui/JPA29-1.png";
const TEXT_SETTINGS_ROW_TOPS: [f32; 4] = [335.0, 460.0, 582.0, 707.0];
const SOUND_SETTINGS_LABELS_CN: &str = "assets/ui/A29-2.png";
const SOUND_SETTINGS_LABELS_JA: &str = "assets/ui/JPA29-2.png";
const SOUND_SETTINGS_ROW_TOPS: [f32; 4] = [348.0, 455.0, 578.0, 691.0];

// Center the original lettering on the control and fit wide labels without distortion.
fn settings_art_label(root: &mut ChildSpawnerCommands, texture: Handle<Image>, cell: Rect, center_y: f32) {
    let size = cell.size() * (360.0 / cell.width()).min(1.0);
    let mut image = ImageNode::new(texture).with_mode(NodeImageMode::Stretch);
    image.rect = Some(cell);
    root.spawn((image, Node {
        position_type: PositionType::Absolute,
        left: px((648.0 - size.x / 2.0) * UNITY_UI_SCALE),
        top: px((center_y - size.y / 2.0) * UNITY_UI_SCALE),
        width: px(size.x * UNITY_UI_SCALE),
        height: px(size.y * UNITY_UI_SCALE),
        ..default()
    }, Pickable::IGNORE));
}

fn spawn_standard_settings_with_display_options(
    commands: &mut Commands,
    assets: &AssetServer,
    locale: Locale,
    prefs: &Preferences,
    tab: SettingsTab,
    show_desktop_display: bool,
) {
    spawn_standard_settings_with_options(
        commands,
        assets,
        locale,
        prefs,
        tab,
        show_desktop_display,
        crate::build_mode::live2d_settings_enabled(),
    );
}

fn spawn_standard_settings_with_options(
    commands: &mut Commands,
    assets: &AssetServer,
    locale: Locale,
    prefs: &Preferences,
    tab: SettingsTab,
    show_desktop_display: bool,
    show_live2d: bool,
) {
    let font = assets.load(ui_font(locale));
    let background = ImageNode::new(assets.load(if tab == SettingsTab::Controller || matches!(locale, Locale::TraditionalChinese | Locale::MongolianCyrillic | Locale::English | Locale::Russian) {
        "assets/ui/A35.png"
    } else {
        settings_background_asset(locale, tab)
    }))
        .with_mode(NodeImageMode::Stretch);
    let (prev_tab, next_tab) = match tab {
        SettingsTab::Basic => (SettingsTab::Controller, SettingsTab::Text),
        SettingsTab::Text => (SettingsTab::Basic, SettingsTab::Sound),
        SettingsTab::Sound => (SettingsTab::Text, SettingsTab::Controller),
        SettingsTab::Controller => (SettingsTab::Sound, SettingsTab::Basic),
    };
    commands
        .spawn((
            ModalRoot,
            controller::ControllerPromptKind::Settings,
            controller::ControllerShoulderNav {
                prev: Some(UiAction::SettingsTab(prev_tab)),
                next: Some(UiAction::SettingsTab(next_tab)),
            },
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            // Keep the screen paper-colored while a newly selected tab image
            // is becoming GPU-ready; otherwise the black title scene can show
            // through for one rendered frame.
            BackgroundColor(SETTINGS_PAPER),
            GlobalZIndex(50),
        ))
        .with_children(|root| {
            // Baked labels, the paper frame and controls share one reference
            // stage. Stretching the labels separately leaves old lettering
            // exposed beside the replacement on wide or narrow viewports.
            root.spawn((ReferenceStage, SettingsContentStage, reference_stage_node(), background))
                .with_children(|root| {
                    if tab == SettingsTab::Controller || matches!(locale, Locale::TraditionalChinese | Locale::MongolianCyrillic | Locale::English | Locale::Russian) {
                        root.spawn((Node {
                            position_type: PositionType::Absolute,
                            left: px(434.0 * UNITY_UI_SCALE), top: px(169.0 * UNITY_UI_SCALE),
                            width: px(1052.0 * UNITY_UI_SCALE), height: px(720.0 * UNITY_UI_SCALE),
                            border: UiRect::all(px(2)), ..default()
                        }, BorderColor::all(BLUE), Pickable::IGNORE));
                        let labels: [(&str, f32); 4] = if tab == SettingsTab::Controller {
                            controller_settings_labels(locale)
                        } else if locale == Locale::English {
                            english_settings_labels(tab)
                        } else if locale == Locale::Russian {
                            russian_settings_labels(tab)
                        } else if locale == Locale::MongolianCyrillic {
                            cyrillic_settings_labels(tab)
                        } else { match tab {
                            SettingsTab::Basic => [("語言", 336.0), ("顯示模式", 442.0), ("解析度", 560.0), ("畫質", 681.0)],
                            SettingsTab::Text => [("文字速度", 335.0), ("自動播放間隔", 460.0), ("略過模式", 582.0), ("字體大小", 707.0)],
                            SettingsTab::Sound => [("主音量", 348.0), ("音樂音量", 455.0), ("音效音量", 578.0), (voice_volume_label(locale), 691.0)],
                            SettingsTab::Controller => controller_settings_labels(locale),
                        }};
                        let visible_labels = if tab == SettingsTab::Basic && !show_desktop_display {
                            &labels[..1]
                        } else {
                            &labels[..]
                        };
                        for &(label, top) in visible_labels {
                            let font_size = if locale == Locale::Russian {
                                // Long reviewed labels wrap within their row instead
                                // of becoming illegibly small on the 1280px stage.
                                cyrillic_label_font_size(label, 200.0, 24.0).max(18.0)
                            } else if matches!(locale, Locale::MongolianCyrillic | Locale::English) {
                                cyrillic_label_font_size(label, 200.0, 24.0)
                            } else { 24.0 };
                            root.spawn((Text::new(label), TextFont { font: font.clone(), font_size, ..default() },
                                TextColor(BLUE), Node { position_type: PositionType::Absolute,
                                    left: px(490.0 * UNITY_UI_SCALE), top: px((top + 15.0) * UNITY_UI_SCALE),
                                    width: px(300.0 * UNITY_UI_SCALE), ..default() }, Pickable::IGNORE));
                        }
                    }
                    // Retain strong handles to every tab background as soon as the
                    // settings UI opens. Switching tabs then reuses an already loaded
                    // texture instead of briefly rendering an empty ImageNode.
                    for target in [SettingsTab::Basic, SettingsTab::Text, SettingsTab::Sound] {
                        if target == tab {
                            continue;
                        }
                        root.spawn((
                            ImageNode::new(assets.load(settings_background_asset(locale, target))),
                            Node {
                                display: Display::None,
                                ..default()
                            },
                            Pickable::IGNORE,
                        ));
                    }
                    for (index, target) in
                        [SettingsTab::Basic, SettingsTab::Text, SettingsTab::Sound]
                            .into_iter()
                            .enumerate()
                    {
                        let image = ImageNode::new(assets.load(settings_tab_asset(locale, target)))
                            .with_mode(NodeImageMode::Stretch);
                        root.spawn((
                            Button,
                            UiAction::SettingsTab(target),
                            // Unity's settings tabs only render the transparent PNG;
                            // the Selectable never draws an opaque rectangular fill.
                            ImageOnlyButton,
                            image,
                            Node {
                                position_type: PositionType::Absolute,
                                left: px((539.0 + index as f32 * 281.0) * UNITY_UI_SCALE),
                                top: px(200.0 * UNITY_UI_SCALE),
                                width: px(279.0 * UNITY_UI_SCALE),
                                height: px(96.0 * UNITY_UI_SCALE),
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                        ));
                    }

                    match tab {
                        SettingsTab::Basic => {
                            let rows = basic_settings_tops(locale, show_desktop_display);
                            let [language, window, resolution, quality, top] = rows;
                            if matches!(locale, Locale::Chinese | Locale::Japanese) {
                                // The longer 画面モード was centered farther right in JPA29.
                                let (source, live, centers) = if locale == Locale::Japanese {
                                    (BASIC_SETTINGS_LABELS_JA, LIVE2D_LABEL_JA, [604., 614., 603., 602.])
                                } else {
                                    (BASIC_SETTINGS_LABELS_CN, LIVE2D_LABEL_CN, [603.; 4])
                                };
                                let labels = assets.load::<Image>(source);
                                let visible = if show_desktop_display { 4 } else { 1 };
                                let cells = centers.into_iter().zip([344., 460., 579., 696.]);
                                for ((x, y), row) in cells.zip(rows).take(visible) {
                                    settings_art_label(root, labels.clone(),
                                        Rect::new(x - 140., y, x + 140., y + 50.), row + BASIC_FIELD_HEIGHT / 2.);
                                }
                                if show_live2d {
                                    settings_art_label(root, assets.load(live),
                                        Rect::new(0., 0., 300., 66.), top + BASIC_FIELD_HEIGHT / 2.);
                                }
                            }
                            settings_value_box(
                                root,
                                assets,
                                locale,
                                &assets.load(language_option_font(locale)),
                                language_option_label(locale),
                                language,
                                Some(UiAction::ToggleSettingsDropdown(SettingsDropdown::Locale)),
                            );
                            if show_desktop_display {
                                settings_value_box(
                                    root,
                                    assets,
                                    locale,
                                    &font,
                                    if prefs.fullscreen {
                                        "Borderless"
                                    } else {
                                        "Windowed"
                                    },
                                    window,
                                    Some(UiAction::ToggleSettingsDropdown(
                                        SettingsDropdown::WindowMode,
                                    )),
                                );
                                let (width, height) =
                                    RESOLUTIONS[prefs.resolution_index.min(RESOLUTIONS.len() - 1)];
                                settings_value_box(
                                    root,
                                    assets,
                                    locale,
                                    &font,
                                    &format!("{width} x {height} @ 60Hz"),
                                    resolution,
                                    Some(UiAction::ToggleSettingsDropdown(
                                        SettingsDropdown::Resolution,
                                    )),
                                );
                                settings_value_box(
                                    root,
                                    assets,
                                    locale,
                                    &font,
                                    ["Very Low", "Low", "Medium", "High", "Very High", "Ultra"]
                                        [prefs.quality_index.min(5)],
                                    quality,
                                    Some(UiAction::ToggleSettingsDropdown(SettingsDropdown::Quality)),
                                );
                            }
                            if show_live2d {
                                if !matches!(locale, Locale::Chinese | Locale::Japanese) {
                                    root.spawn((Text::new(if locale == Locale::TraditionalChinese {
                                        "立繪動畫"
                                    } else { "Live2D" }),
                                        TextFont { font: font.clone(), font_size: 24.0, ..default() },
                                        TextColor(BLUE), Node { position_type: PositionType::Absolute,
                                            left: px(490.0 * UNITY_UI_SCALE), top: px((top + 15.0) * UNITY_UI_SCALE),
                                            width: px(300.0 * UNITY_UI_SCALE), ..default() }, Pickable::IGNORE));
                                }
                                settings_value_box(root, assets, locale, &font,
                                    if prefs.live2d_enabled { "ON" } else { "OFF" }, top,
                                    Some(UiAction::ToggleSettingsDropdown(SettingsDropdown::Live2d)));
                            }
                        }
                        SettingsTab::Text => {
                            let [speed, delay, skip, size] = TEXT_SETTINGS_ROW_TOPS;
                            if locale == Locale::Chinese {
                                // Preserve the original LiSu artwork. Each row has its own
                                // 360x50 cell, centered on the matching track or dropdown.
                                let labels = assets.load::<Image>(TEXT_SETTINGS_LABELS_CN);
                                for (row, top) in TEXT_SETTINGS_ROW_TOPS.into_iter().enumerate() {
                                    let y = row as f32 * 50.0;
                                    settings_art_label(root, labels.clone(),
                                        Rect::new(0., y, 360., y + 50.), top + 25.);
                                }
                            } else if locale == Locale::Japanese {
                                // Use JPA29-1 only as a source for the four original Japanese labels.
                                let labels = assets.load::<Image>(TEXT_SETTINGS_LABELS_JA);
                                let cells = [
                                    Rect::new(468., 344., 828., 394.),
                                    Rect::new(468., 460., 828., 510.),
                                    Rect::new(457., 575., 841., 631.),
                                    Rect::new(488., 703., 788., 753.),
                                ];
                                for (cell, top) in cells.into_iter().zip(TEXT_SETTINGS_ROW_TOPS) {
                                    settings_art_label(root, labels.clone(), cell, top + 25.);
                                }
                            }
                            settings_slider(
                                root,
                                assets,
                                883.69,
                                speed,
                                settings_slider_value(SettingsSlider::TextSpeed, prefs),
                                SettingsSlider::TextSpeed,
                            );
                            settings_slider(
                                root,
                                assets,
                                883.69,
                                delay,
                                settings_slider_value(SettingsSlider::AutoDelay, prefs),
                                SettingsSlider::AutoDelay,
                            );
                            settings_compact_dropdown(
                                root,
                                assets,
                                locale,
                                &font,
                                match prefs.skip_mode {
                                    SkipMode::ReadOnly => "Read Only",
                                    SkipMode::Everything => "Everything",
                                },
                                skip,
                                UiAction::ToggleSettingsDropdown(SettingsDropdown::SkipMode),
                            );
                            settings_compact_dropdown(
                                root,
                                assets,
                                locale,
                                &font,
                                ["Small", "Default", "Large", "Extra Large"]
                                    [prefs.font_size_index.min(3)],
                                size,
                                UiAction::ToggleSettingsDropdown(SettingsDropdown::FontSize),
                            );
                        }
                        SettingsTab::Sound => {
                            // Both original panels supply only their first three labels.
                            // The fourth row names character voices directly, without a mask.
                            if matches!(locale, Locale::Chinese | Locale::Japanese) {
                                let (source, ys) = if locale == Locale::Japanese {
                                    (SOUND_SETTINGS_LABELS_JA, [344., 459., 578.])
                                } else {
                                    (SOUND_SETTINGS_LABELS_CN, [344., 460., 579.])
                                };
                                let labels = assets.load::<Image>(source);
                                for (y, top) in ys.into_iter().zip(SOUND_SETTINGS_ROW_TOPS) {
                                    settings_art_label(root, labels.clone(),
                                        Rect::new(468., y, 768., y + 50.), top + 25.);
                                }
                            }
                            if locale == Locale::Chinese {
                                settings_art_label(root, assets.load("assets/ui/voice-volume-cn-r70.png"),
                                    Rect::new(0., 0., 300., 65.), SOUND_SETTINGS_ROW_TOPS[3] + 25.);
                            } else if locale == Locale::Japanese {
                                root.spawn((Node {
                                    position_type: PositionType::Absolute,
                                    left: px(498.0 * UNITY_UI_SCALE),
                                    top: px(SOUND_SETTINGS_ROW_TOPS[3] * UNITY_UI_SCALE),
                                    width: px(300.0 * UNITY_UI_SCALE),
                                    height: px(50.0 * UNITY_UI_SCALE),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                }, Pickable::IGNORE))
                                .with_child((Text::new(voice_volume_label(locale)),
                                    TextFont { font: font.clone(), font_size: 24.0, ..default() },
                                    TextColor(BLUE), TextLayout::new_with_no_wrap(), Pickable::IGNORE));
                            }
                            let sliders = [
                                (SettingsSlider::MasterVolume, prefs.master_volume),
                                (SettingsSlider::BgmVolume, prefs.bgm_volume),
                                (SettingsSlider::SfxVolume, prefs.sfx_volume),
                                (SettingsSlider::VoiceVolume, prefs.voice_volume),
                            ];
                            for (top, (slider, value)) in SOUND_SETTINGS_ROW_TOPS.into_iter().zip(sliders) {
                                settings_slider(root, assets, 950.69, top, value, slider);
                            }
                        }
                        SettingsTab::Controller => {
                            settings_value_box(
                                root,
                                assets,
                                locale,
                                &font,
                                controller_glyph_label(locale, prefs.controller_glyphs),
                                336.0,
                                Some(UiAction::ToggleSettingsDropdown(SettingsDropdown::ControllerGlyphs)),
                            );
                            settings_value_box(
                                root,
                                assets,
                                locale,
                                &font,
                                controller_confirm_label(locale, prefs.controller_confirm),
                                442.0,
                                Some(UiAction::ToggleSettingsDropdown(SettingsDropdown::ControllerConfirm)),
                            );
                            settings_value_box(
                                root,
                                assets,
                                locale,
                                &font,
                                if prefs.controller_prompts_enabled { "ON" } else { "OFF" },
                                560.0,
                                Some(UiAction::ToggleSettingsDropdown(SettingsDropdown::ControllerPrompts)),
                            );
                            settings_value_box(
                                root,
                                assets,
                                locale,
                                &font,
                                tv_safe_zone_label(locale, prefs.tv_safe_zone),
                                681.0,
                                Some(UiAction::ToggleSettingsDropdown(SettingsDropdown::TvSafeZone)),
                            );
                        }
                    }

                    let footer_bottom = if tab == SettingsTab::Basic && show_desktop_display && show_live2d {
                        72.0
                    } else {
                        208.0
                    };
                    root.spawn((
                        Button,
                        UiAction::SettingsTab(SettingsTab::Controller),
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(1170.0 * UNITY_UI_SCALE),
                            bottom: px((footer_bottom + 10.0) * UNITY_UI_SCALE),
                            width: px(280.0 * UNITY_UI_SCALE),
                            height: px(76.0 * UNITY_UI_SCALE),
                            border: UiRect::all(px(2.0 * UNITY_UI_SCALE)),
                            border_radius: BorderRadius::all(px(8.0 * UNITY_UI_SCALE)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(if tab == SettingsTab::Controller {
                            Color::srgb_u8(218, 229, 245)
                        } else {
                            SETTINGS_PAPER
                        }),
                        BorderColor::all(BLUE),
                    ))
                    .with_child((
                        Text::new(controller_settings_tab_label(locale)),
                        TextFont {
                            font: font.clone(),
                            font_size: 24.0 * UNITY_UI_SCALE,
                            ..default()
                        },
                        TextColor(BLUE),
                        Pickable::IGNORE,
                    ));

                    root.spawn((
                        Button,
                        UiAction::CloseModal,
                        // The return control is a transparent PNG button. Keep its
                        // background transparent while hovered/pressed so Bevy's
                        // generic button tint cannot draw a rectangular edge.
                        ImageOnlyButton,
                        ImageNode::new(assets.load(settings_return_asset(locale)))
                            .with_mode(NodeImageMode::Stretch),
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(820.5 * UNITY_UI_SCALE),
                            // The fifth Basic row occupies the old return-button
                            // lane. Keep Return below the panel, not over Live2D.
                            bottom: px(footer_bottom * UNITY_UI_SCALE),
                            width: px(279.0 * UNITY_UI_SCALE),
                            height: px(96.0 * UNITY_UI_SCALE),
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                    ));
                });
        });
}

fn settings_value_box(
    parent: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    locale: Locale,
    font: &Handle<Font>,
    value: &str,
    top: f32,
    action: Option<UiAction>,
) {
    let node = Node {
        position_type: PositionType::Absolute,
        left: px(842.0 * UNITY_UI_SCALE),
        top: px(top * UNITY_UI_SCALE),
        width: px(504.0 * UNITY_UI_SCALE),
        height: px(BASIC_FIELD_HEIGHT * UNITY_UI_SCALE),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::FlexStart,
        padding: UiRect::left(px(10.0 * UNITY_UI_SCALE)),
        ..default()
    };
    let entity = if let Some(action) = action {
        parent
            .spawn((
                Button,
                action,
                ImageNode::new(assets.load("assets/ui/A12.png")).with_mode(NodeImageMode::Stretch),
                node,
            ))
            .id()
    } else {
        parent
            .spawn((
                ImageNode::new(assets.load("assets/ui/A12-1.png"))
                    .with_mode(NodeImageMode::Stretch),
                node,
            ))
            .id()
    };
    parent.commands().entity(entity).with_child((
        Text::new(settings_value_label(locale, value)),
        TextFont {
            font: font.clone(),
            font_size: 25.0 * UNITY_UI_SCALE,
            ..default()
        },
        TextColor(BLUE),
        Pickable::IGNORE,
    ));
}

fn basic_settings_tops(locale: Locale, show_desktop_display: bool) -> [f32; 5] {
    if matches!(locale, Locale::Chinese | Locale::Japanese) && show_desktop_display {
        // Leave room for both Live2D options below the last field, inside y=870.
        [313., 401., 489., 577., 665.]
    } else {
        [336., 442., 560., 681., if show_desktop_display { 785. } else { 560. }]
    }
}

fn spawn_settings_dropdown(
    commands: &mut Commands,
    settings_root: Entity,
    assets: &AssetServer,
    locale: Locale,
    prefs: &Preferences,
    dropdown: SettingsDropdown,
) {
    let font = assets.load(ui_font(locale));
    let options = settings_dropdown_options(dropdown, locale, prefs);
    let option_height = 58.0;
    let menu_height = option_height * options.len() as f32;
    let [language, window, resolution, quality, live2d] =
        basic_settings_tops(locale, crate::build_mode::desktop_display_settings_enabled());
    let (left, source_top, width, source_height, opens_upward) = match dropdown {
        SettingsDropdown::Locale => (842.0, language, 504.0, BASIC_FIELD_HEIGHT, false),
        SettingsDropdown::WindowMode => (842.0, window, 504.0, BASIC_FIELD_HEIGHT, false),
        SettingsDropdown::Resolution => (842.0, resolution, 504.0, BASIC_FIELD_HEIGHT, false),
        SettingsDropdown::Quality => (842.0, quality, 504.0, BASIC_FIELD_HEIGHT, true),
        SettingsDropdown::Live2d => (842.0, live2d, 504.0, BASIC_FIELD_HEIGHT, false),
        SettingsDropdown::SkipMode => (885.0, 582.0, 365.0, 50.0, false),
        SettingsDropdown::FontSize => (885.0, 707.0, 365.0, 50.0, false),
        SettingsDropdown::ControllerGlyphs => (842.0, 336.0, 504.0, BASIC_FIELD_HEIGHT, false),
        SettingsDropdown::ControllerConfirm => (842.0, 442.0, 504.0, BASIC_FIELD_HEIGHT, false),
        SettingsDropdown::ControllerPrompts => (842.0, 560.0, 504.0, BASIC_FIELD_HEIGHT, false),
        SettingsDropdown::TvSafeZone => (842.0, 681.0, 504.0, BASIC_FIELD_HEIGHT, true),
    };
    let top = if opens_upward {
        source_top - menu_height
    } else {
        source_top + source_height
    };

    commands.entity(settings_root).with_children(|root| {
        root.spawn((
            SettingsDropdownRoot(dropdown),
            Node {
                position_type: PositionType::Absolute,
                left: px(left * UNITY_UI_SCALE),
                top: px(top * UNITY_UI_SCALE),
                width: px(width * UNITY_UI_SCALE),
                height: px(menu_height * UNITY_UI_SCALE),
                flex_direction: FlexDirection::Column,
                border: UiRect::all(px(2.0 * UNITY_UI_SCALE)),
                ..default()
            },
            BackgroundColor(SETTINGS_PAPER),
            BorderColor::all(BLUE),
            GlobalZIndex(80),
        ))
        .with_children(|menu| {
            for (label, action, selected) in options {
                // Language names keep their own script even when the active
                // UI uses a Cyrillic or traditional Mongolian font.
                let option_font = if let UiAction::SelectLocale(option) = action {
                    assets.load(language_option_font(option))
                } else { font.clone() };
                menu.spawn((
                    Button,
                    InvisibleButton,
                    action,
                    Node {
                        position_type: PositionType::Relative,
                        width: percent(100),
                        height: px(option_height * UNITY_UI_SCALE),
                        flex_shrink: 0.0,
                        align_items: AlignItems::Center,
                        padding: UiRect::left(px(12.0 * UNITY_UI_SCALE)),
                        border: UiRect::bottom(px(1.0 * UNITY_UI_SCALE)),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                ))
                .with_children(|option| {
                    option.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(0),
                            top: px(0),
                            width: percent(100),
                            height: percent(100),
                            ..default()
                        },
                        BackgroundColor(if selected {
                            Color::srgb_u8(218, 229, 245)
                        } else {
                            SETTINGS_PAPER
                        }),
                        Pickable::IGNORE,
                    ));
                    option.spawn((
                        Text::new(label),
                        TextFont {
                            font: option_font,
                            font_size: 25.0 * UNITY_UI_SCALE,
                            ..default()
                        },
                        TextColor(BLUE),
                        Pickable::IGNORE,
                    ));
                });
            }
        });
    });
}

fn language_option_label(locale: Locale) -> &'static str {
    match locale {
        Locale::Chinese => "简体中文",
        Locale::TraditionalChinese => "繁體中文",
        Locale::Japanese => "日本語",
        Locale::Mongolian => "Mongolian",
        Locale::MongolianCyrillic => "Монгол (Кирилл)",
        Locale::English => "English",
        Locale::Russian => "Русский",
    }
}

fn language_option_font(locale: Locale) -> &'static str {
    match locale {
        Locale::Chinese | Locale::TraditionalChinese | Locale::Japanese => FONT,
        // The traditional Mongolian option is deliberately a horizontal Latin
        // label here; never render it with the vertical PUA dialogue font.
        Locale::Mongolian | Locale::MongolianCyrillic | Locale::English | Locale::Russian => CYRILLIC_FONT,
    }
}

fn settings_dropdown_options(
    dropdown: SettingsDropdown,
    locale: Locale,
    prefs: &Preferences,
) -> Vec<(String, UiAction, bool)> {
    raw_settings_dropdown_options(dropdown, locale, prefs).into_iter().map(|(label, action, selected)| {
        (settings_value_label(locale, &label).to_string(), action, selected)
    }).collect()
}

// Stable option keys/actions are independent of the UI display language.
fn raw_settings_dropdown_options(
    dropdown: SettingsDropdown,
    locale: Locale,
    prefs: &Preferences,
) -> Vec<(String, UiAction, bool)> {
    match dropdown {
        SettingsDropdown::Locale => [Locale::Chinese, Locale::TraditionalChinese,
            Locale::Japanese, Locale::English, Locale::Russian, Locale::Mongolian, Locale::MongolianCyrillic]
        .into_iter()
        .map(|option| {
            (
                language_option_label(option).to_string(),
                UiAction::SelectLocale(option),
                option == locale,
            )
        })
        .collect(),
        SettingsDropdown::WindowMode => [("Windowed", false), ("Borderless", true)]
            .into_iter()
            .map(|(label, fullscreen)| {
                (
                    label.to_string(),
                    UiAction::SetFullscreen(fullscreen),
                    fullscreen == prefs.fullscreen,
                )
            })
            .collect(),
        SettingsDropdown::Resolution => RESOLUTIONS
            .iter()
            .enumerate()
            .map(|(index, (width, height))| {
                (
                    format!("{width} x {height} @ 60Hz"),
                    UiAction::SetResolution(index),
                    index == prefs.resolution_index.min(RESOLUTIONS.len() - 1),
                )
            })
            .collect(),
        SettingsDropdown::Quality => ["Very Low", "Low", "Medium", "High", "Very High", "Ultra"]
            .into_iter()
            .enumerate()
            .map(|(index, label)| {
                (
                    label.to_string(),
                    UiAction::SetQuality(index),
                    index == prefs.quality_index.min(5),
                )
            })
            .collect(),
        SettingsDropdown::Live2d => [("ON", true), ("OFF", false)]
            .into_iter()
            .map(|(label, enabled)| {
                (label.to_owned(), UiAction::SetLive2d(enabled), enabled == prefs.live2d_enabled)
            })
            .collect(),
        SettingsDropdown::SkipMode => [
            ("Read Only", SkipMode::ReadOnly),
            ("Everything", SkipMode::Everything),
        ]
        .into_iter()
        .map(|(label, skip_mode)| {
            (
                label.to_string(),
                UiAction::SetSkipMode(skip_mode),
                skip_mode == prefs.skip_mode,
            )
        })
        .collect(),
        SettingsDropdown::FontSize => ["Small", "Default", "Large", "Extra Large"]
            .into_iter()
            .enumerate()
            .map(|(index, label)| {
                (
                    label.to_string(),
                    UiAction::SetFontSize(index),
                    index == prefs.font_size_index.min(3),
                )
            })
            .collect(),
        SettingsDropdown::ControllerGlyphs => [
            crate::save::ControllerGlyphStyle::Auto,
            crate::save::ControllerGlyphStyle::Xbox,
            crate::save::ControllerGlyphStyle::PlayStation,
            crate::save::ControllerGlyphStyle::Nintendo,
        ]
        .into_iter()
        .map(|style| {
            (
                controller_glyph_label(locale, style).to_string(),
                UiAction::SetControllerGlyphs(style),
                style == prefs.controller_glyphs,
            )
        })
        .collect(),
        SettingsDropdown::ControllerConfirm => [
            crate::save::ControllerConfirmMode::Auto,
            crate::save::ControllerConfirmMode::Standard,
            crate::save::ControllerConfirmMode::Swapped,
        ]
        .into_iter()
        .map(|mode| {
            (
                controller_confirm_label(locale, mode).to_string(),
                UiAction::SetControllerConfirm(mode),
                mode == prefs.controller_confirm,
            )
        })
        .collect(),
        SettingsDropdown::ControllerPrompts => [("ON", true), ("OFF", false)]
            .into_iter()
            .map(|(label, enabled)| {
                (
                    label.to_string(),
                    UiAction::SetControllerPrompts(enabled),
                    enabled == prefs.controller_prompts_enabled,
                )
            })
            .collect(),
        SettingsDropdown::TvSafeZone => [
            crate::save::TvSafeZone::Off,
            crate::save::TvSafeZone::Compact95,
            crate::save::TvSafeZone::Console90,
        ]
        .into_iter()
        .map(|zone| {
            (
                tv_safe_zone_label(locale, zone).to_string(),
                UiAction::SetTvSafeZone(zone),
                zone == prefs.tv_safe_zone,
            )
        })
        .collect(),
    }
}

fn settings_compact_dropdown(
    parent: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    locale: Locale,
    font: &Handle<Font>,
    value: &str,
    top: f32,
    action: UiAction,
) {
    parent
        .spawn((
            Button,
            action,
            ImageNode::new(assets.load("assets/ui/A12.png")).with_mode(NodeImageMode::Stretch),
            Node {
                position_type: PositionType::Absolute,
                left: px(885.0 * UNITY_UI_SCALE),
                top: px(top * UNITY_UI_SCALE),
                width: px(365.0 * UNITY_UI_SCALE),
                height: px(50.0 * UNITY_UI_SCALE),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::FlexStart,
                padding: UiRect::left(px(10.0 * UNITY_UI_SCALE)),
                ..default()
            },
        ))
        .with_child((
            Text::new(settings_value_label(locale, value)),
            TextFont {
                font: font.clone(),
                font_size: 25.0 * UNITY_UI_SCALE,
                ..default()
            },
            TextColor(BLUE),
            Pickable::IGNORE,
        ));
}

#[allow(clippy::too_many_arguments)]
fn settings_slider(
    parent: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    left: f32,
    top: f32,
    value: f32,
    slider: SettingsSlider,
) {
    let value = value.clamp(0.0, 1.0);
    parent
        .spawn((Node {
            position_type: PositionType::Absolute,
            left: px(left * UNITY_UI_SCALE),
            top: px(top * UNITY_UI_SCALE),
            width: px(356.31 * UNITY_UI_SCALE),
            height: px(52.0 * UNITY_UI_SCALE),
            align_items: AlignItems::Center,
            ..default()
        },))
        .with_children(|row| {
            row.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(12.5 * UNITY_UI_SCALE),
                    width: px(356.31 * UNITY_UI_SCALE),
                    height: px(25.0 * UNITY_UI_SCALE),
                    ..default()
                },
                BackgroundColor(Color::srgb_u8(25, 25, 25)),
                Pickable::IGNORE,
            ));
            row.spawn((
                SettingsSliderFill(slider),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(12.5 * UNITY_UI_SCALE),
                    width: px(settings_slider_fill_width(value) * UNITY_UI_SCALE),
                    height: px(25.0 * UNITY_UI_SCALE),
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_child((
                // Clip a full-size, stationary copy of the artwork instead of
                // resizing it. The black rail beneath stays fixed and the
                // unfilled part is revealed naturally on the right.
                ImageNode::new(assets.load("assets/ui/A13.png")).with_mode(NodeImageMode::Stretch),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: px(356.31 * UNITY_UI_SCALE),
                    height: px(25.0 * UNITY_UI_SCALE),
                    ..default()
                },
                Pickable::IGNORE,
            ));
            row.spawn((
                SettingsSliderThumb(slider),
                ImageNode::new(assets.load("assets/ui/A8.png")).with_mode(NodeImageMode::Stretch),
                Node {
                    position_type: PositionType::Absolute,
                    left: px((-8.0 + value * 336.31) * UNITY_UI_SCALE),
                    top: px(7.0 * UNITY_UI_SCALE),
                    width: px(36.0 * UNITY_UI_SCALE),
                    height: px(36.0 * UNITY_UI_SCALE),
                    ..default()
                },
                Pickable::IGNORE,
            ));
            // A single full-width button keeps receiving `Pressed` while the
            // pointer moves, allowing both track clicks and continuous knob
            // dragging instead of the former left/right step-only controls.
            row.spawn((
                Button,
                InvisibleButton,
                slider,
                RelativeCursorPosition::default(),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                BackgroundColor(Color::NONE),
            ));
        });
}

fn settings_slider_value(slider: SettingsSlider, prefs: &Preferences) -> f32 {
    match slider {
        SettingsSlider::TextSpeed => (prefs.text_speed - 20.0) / 100.0,
        SettingsSlider::AutoDelay => (prefs.auto_delay - 0.5) / 4.5,
        SettingsSlider::MasterVolume => prefs.master_volume,
        SettingsSlider::BgmVolume => prefs.bgm_volume,
        SettingsSlider::SfxVolume => prefs.sfx_volume,
        SettingsSlider::VoiceVolume => prefs.voice_volume,
    }
    .clamp(0.0, 1.0)
}

fn set_settings_slider_value(
    slider: SettingsSlider,
    prefs: &mut Preferences,
    progress: f32,
) -> bool {
    let progress = progress.clamp(0.0, 1.0);
    let value = match slider {
        SettingsSlider::TextSpeed => 20.0 + progress * 100.0,
        SettingsSlider::AutoDelay => 0.5 + progress * 4.5,
        SettingsSlider::MasterVolume
        | SettingsSlider::BgmVolume
        | SettingsSlider::SfxVolume
        | SettingsSlider::VoiceVolume => progress,
    };
    let target = match slider {
        SettingsSlider::TextSpeed => &mut prefs.text_speed,
        SettingsSlider::AutoDelay => &mut prefs.auto_delay,
        SettingsSlider::MasterVolume => &mut prefs.master_volume,
        SettingsSlider::BgmVolume => &mut prefs.bgm_volume,
        SettingsSlider::SfxVolume => &mut prefs.sfx_volume,
        SettingsSlider::VoiceVolume => &mut prefs.voice_volume,
    };
    if (*target - value).abs() <= f32::EPSILON {
        return false;
    }
    *target = value;
    true
}

fn settings_slider_progress(normalized_x: f32) -> f32 {
    let local_x = (normalized_x + 0.5) * 356.31;
    ((local_x - 10.0) / 336.31).clamp(0.0, 1.0)
}

fn settings_slider_fill_width(progress: f32) -> f32 {
    10.0 + progress.clamp(0.0, 1.0) * 336.31
}

#[allow(clippy::type_complexity)]
fn update_settings_sliders(
    mouse: Res<ButtonInput<MouseButton>>,
    mut prefs: ResMut<Preferences>,
    store: Res<SaveStore>,
    mut drag: ResMut<SettingsSliderDrag>,
    sliders: Query<(&Interaction, &RelativeCursorPosition, &SettingsSlider), Without<mongolian_settings::NativeSlider>>,
    mut fills: Query<
        (&SettingsSliderFill, &mut Node),
        (With<SettingsSliderFill>, Without<SettingsSliderThumb>),
    >,
    mut thumbs: Query<
        (&SettingsSliderThumb, &mut Node),
        (With<SettingsSliderThumb>, Without<SettingsSliderFill>),
    >,
) {
    let mut pressed = false;
    for (interaction, cursor, slider) in &sliders {
        if *interaction != Interaction::Pressed {
            continue;
        }
        let Some(position) = cursor.normalized else {
            continue;
        };
        pressed = true;
        let progress = settings_slider_progress(position.x);
        drag.dirty |= set_settings_slider_value(*slider, &mut prefs, progress);
        let progress = settings_slider_value(*slider, &prefs);
        for (binding, mut fill) in &mut fills {
            if binding.0 == *slider {
                fill.width = px(settings_slider_fill_width(progress) * UNITY_UI_SCALE);
            }
        }
        for (binding, mut thumb) in &mut thumbs {
            if binding.0 == *slider {
                thumb.left = px((-8.0 + progress * 336.31) * UNITY_UI_SCALE);
            }
        }
    }

    // Persist once after the drag ends rather than writing the preferences
    // file for every cursor movement.
    if drag.dirty && !pressed && !mouse.pressed(MouseButton::Left) {
        store.save_preferences(&prefs);
        drag.dirty = false;
    }
}

fn settings_background_asset(locale: Locale, tab: SettingsTab) -> &'static str {
    match (locale, tab) {
        (_, SettingsTab::Controller) => "assets/ui/A35.png",
        (Locale::Chinese | Locale::Japanese, _) => "assets/ui/A29-1.png",
        (_, SettingsTab::Basic) => "assets/ui/A29.png",
        (_, SettingsTab::Text) => "assets/ui/A29-1.png",
        (_, SettingsTab::Sound) => "assets/ui/A29-2.png",
    }
}

fn settings_tab_asset(locale: Locale, tab: SettingsTab) -> &'static str {
    match (locale, tab) {
        (Locale::Japanese, SettingsTab::Basic) => "assets/ui/JPA11.png",
        (Locale::Japanese, SettingsTab::Text) => "assets/ui/JPA10.png",
        (Locale::Japanese, SettingsTab::Sound) => "assets/ui/JPA9.png",
        (_, SettingsTab::Basic) => "assets/ui/A11.png",
        (_, SettingsTab::Text) => "assets/ui/A10.png",
        (_, SettingsTab::Sound) => "assets/ui/A9.png",
        (_, SettingsTab::Controller) => "assets/ui/A11.png",
    }
}

fn settings_return_asset(locale: Locale) -> &'static str {
    if locale == Locale::Japanese {
        "assets/ui/JPA5.png"
    } else {
        "assets/ui/A5.png"
    }
}

fn stepped(value: f32, direction: i8, min: f32, max: f32, step: f32) -> f32 {
    let value = (value + direction as f32 * step).clamp(min, max);
    (value * 100.0).round() / 100.0
}

fn refresh_settings(
    commands: &mut Commands,
    assets: &AssetServer,
    modal: &Query<Entity, With<ModalRoot>>,
    session: &Session,
    prefs: &Preferences,
    store: &SaveStore,
    tab: SettingsTab,
) {
    store.save_preferences(prefs);
    for entity in modal {
        commands.entity(entity).despawn();
    }
    spawn_title_settings(commands, assets, session, prefs, tab);
}
fn spawn_slots(
    commands: &mut Commands,
    assets: &AssetServer,
    mode: SaveLoadMode,
    page: usize,
    store: &SaveStore,
    locale: Locale,
) {
    let font = assets.load(ui_font(locale));
    if locale == Locale::Mongolian {
        mongolian_saves::spawn(commands, assets, mode, page, store);
        return;
    }

    let slot_count = if mode == SaveLoadMode::QuickLoad {
        QUICK_SAVE_SLOT_COUNT
    } else {
        SAVELOAD_SLOT_COUNT
    };
    let max_page = (slot_count - 1) / SAVELOAD_ITEMS_PER_PAGE;
    let page = page.min(max_page);
    commands
        .spawn((
            ModalRoot,
            controller::ControllerPromptKind::SaveLoad,
            controller::ControllerShoulderNav {
                prev: (page > 0).then(|| UiAction::SaveLoadPage(mode, page - 1)),
                next: (page < max_page).then(|| UiAction::SaveLoadPage(mode, page + 1)),
            },
            ImageNode::new(assets.load("assets/ui/A18.png")).with_mode(NodeImageMode::Stretch),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(50),
        ))
        .with_children(|root| {
            // Keep every save/load control on a fixed 1280x720 reference stage.
            // The A18 background still stretches with the viewport, while this
            // stage is uniformly scaled by UiScale and remains centered.
            root.spawn((ReferenceStage, reference_stage_node()))
                .with_children(|root| {
                    root.spawn((Node {
                        position_type: PositionType::Absolute,
                        // Preserve the prefab's horizontal anchors, but reserve
                        // space above for the controller's 3px+3px focus outline.
                        left: percent(30),
                        right: percent(30),
                        top: px(SAVELOAD_NAVIGATION_TOP * UNITY_UI_SCALE),
                        height: px(SAVELOAD_NAVIGATION_HEIGHT * UNITY_UI_SCALE),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        column_gap: px(17.73 * UNITY_UI_SCALE),
                        ..default()
                    },))
                        .with_children(|navigation| {
                            // mn-adv hides Save while loading, and hides both load
                            // toggles while saving. Keeping all three visible was the
                            // main navigation mismatch in the Rust version.
                            for navigation_mode in save_load_navigation_modes(mode) {
                                let action = match navigation_mode {
                                    SaveLoadMode::QuickLoad => UiAction::QuickLoadMenu,
                                    SaveLoadMode::Load => UiAction::LoadMenu,
                                    SaveLoadMode::Save => UiAction::SaveMenu,
                                };
                                save_load_navigation_button(
                                    navigation,
                                    assets,
                                    locale,
                                    *navigation_mode,
                                    action,
                                );
                            }
                        });

                    root.spawn((Node {
                        position_type: PositionType::Absolute,
                        left: px(419.0 * UNITY_UI_SCALE),
                        top: px(SAVELOAD_GRID_TOP * UNITY_UI_SCALE),
                        width: px(1080.0 * UNITY_UI_SCALE),
                        height: px(720.0 * UNITY_UI_SCALE),
                        display: Display::Grid,
                        grid_template_columns: vec![RepeatedGridTrack::px(
                            3,
                            280.0 * UNITY_UI_SCALE,
                        )],
                        grid_template_rows: vec![RepeatedGridTrack::px(3, 236.0 * UNITY_UI_SCALE)],
                        column_gap: px(121.0 * UNITY_UI_SCALE),
                        row_gap: px(7.0 * UNITY_UI_SCALE),
                        ..default()
                    },))
                        .with_children(|grid| match mode {
                            SaveLoadMode::QuickLoad => {
                                let first = page * SAVELOAD_ITEMS_PER_PAGE + 1;
                                let last = (first + SAVELOAD_ITEMS_PER_PAGE - 1)
                                    .min(QUICK_SAVE_SLOT_COUNT);
                                for slot in first..=last {
                                    save_load_slot(
                                        grid,
                                        assets,
                                        locale,
                                        store,
                                        &quick_save_key(slot),
                                        Some(slot),
                                        UiAction::QuickLoadSlot(slot),
                                    );
                                }
                            }
                            SaveLoadMode::Save | SaveLoadMode::Load => {
                                let first = page * SAVELOAD_ITEMS_PER_PAGE + 1;
                                let last =
                                    (first + SAVELOAD_ITEMS_PER_PAGE - 1).min(SAVELOAD_SLOT_COUNT);
                                for slot in first..=last {
                                    save_load_slot(
                                        grid,
                                        assets,
                                        locale,
                                        store,
                                        &format!("slot{slot}"),
                                        Some(slot),
                                        if mode == SaveLoadMode::Save {
                                            UiAction::Save(slot)
                                        } else {
                                            UiAction::Load(slot)
                                        },
                                    );
                                }
                            }
                        });

                    if slot_count > SAVELOAD_ITEMS_PER_PAGE {
                        save_load_page_button(
                            root,
                            assets,
                            "assets/ui/A14.png",
                            UiAction::SaveLoadPage(mode, page.saturating_sub(1)),
                            true,
                            page > 0,
                            true,
                        );
                        save_load_page_button(
                            root,
                            assets,
                            "assets/ui/A15.png",
                            UiAction::SaveLoadPage(mode, (page + 1).min(max_page)),
                            false,
                            page < max_page,
                            true,
                        );
                        root.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(SAVELOAD_PAGE_NUMBER_LEFT * UNITY_UI_SCALE),
                                bottom: px(SAVELOAD_PAGINATION_BOTTOM * UNITY_UI_SCALE),
                                width: px(SAVELOAD_PAGE_NUMBER_WIDTH * UNITY_UI_SCALE),
                                height: px(SAVELOAD_PAGE_NUMBER_HEIGHT * UNITY_UI_SCALE),
                                border: UiRect::all(px(
                                    SAVELOAD_PAGE_NUMBER_BORDER * UNITY_UI_SCALE
                                )),
                                border_radius: BorderRadius::all(px(
                                    SAVELOAD_PAGE_NUMBER_RADIUS * UNITY_UI_SCALE
                                )),
                                ..default()
                            },
                            BackgroundColor(SETTINGS_PAPER),
                            BorderColor::all(BLUE),
                            Pickable::IGNORE,
                        ))
                        .with_child((
                            Text::new((page + 1).to_string()),
                            TextFont {
                                font: font.clone(),
                                font_size: 25.0 * UNITY_UI_SCALE,
                                ..default()
                            },
                            TextColor(BLUE),
                            TextLayout::new_with_justify(Justify::Center),
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(0),
                                top: px(SAVELOAD_PAGE_NUMBER_TEXT_TOP_OFFSET * UNITY_UI_SCALE),
                                width: percent(100),
                                height: px((SAVELOAD_PAGE_NUMBER_HEIGHT
                                    - SAVELOAD_PAGE_NUMBER_TEXT_TOP_OFFSET)
                                    * UNITY_UI_SCALE),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ));
                    }

                    root.spawn((
                        Button,
                        UiAction::CloseModal,
                        ImageOnlyButton,
                        ImageNode::new(assets.load(save_load_return_asset(locale)))
                            .with_mode(NodeImageMode::Stretch),
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(820.5 * UNITY_UI_SCALE),
                            bottom: px(61.0 * UNITY_UI_SCALE),
                            width: px(279.0 * UNITY_UI_SCALE),
                            height: px(96.0 * UNITY_UI_SCALE),
                            ..default()
                        },
                    ));
                });
        });
}

fn save_load_page_button(
    parent: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    asset: &'static str,
    action: UiAction,
    left_side: bool,
    enabled: bool,
    compact: bool,
) {
    let mut image = ImageNode::new(assets.load(asset)).with_mode(NodeImageMode::Stretch);
    image.color = Color::WHITE;
    let mut node = Node {
        position_type: PositionType::Absolute,
        width: px(if compact { 50.0 } else { 137.0 } * UNITY_UI_SCALE),
        height: px(if compact { 50.0 } else { 720.0 } * UNITY_UI_SCALE),
        ..default()
    };
    if compact {
        node.bottom = px(SAVELOAD_PAGINATION_ARROW_BOTTOM * UNITY_UI_SCALE);
        node.left = px(if left_side {
            SAVELOAD_PREVIOUS_LEFT
        } else {
            SAVELOAD_NEXT_LEFT
        } * UNITY_UI_SCALE);
    } else {
        node.top = px(130.0 * UNITY_UI_SCALE);
        if left_side {
            node.left = px(115.0 * UNITY_UI_SCALE);
        } else {
            node.right = px(90.0 * UNITY_UI_SCALE);
        }
    }
    let mut button = parent.spawn((
        Button,
        action,
        PaginationButton { enabled },
        image,
        node,
        BackgroundColor(Color::NONE),
    ));
    if !enabled {
        button.insert(DisabledButton);
    }
}

fn save_load_navigation_button(
    parent: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    locale: Locale,
    mode: SaveLoadMode,
    action: UiAction,
) {
    let mut button = parent.spawn((
        Button,
        action,
        ImageOnlyButton,
        ImageNode::new(assets.load(save_load_tab_asset(locale, mode)))
            .with_mode(NodeImageMode::Stretch),
        Node {
            width: px(279.0 * UNITY_UI_SCALE),
            height: percent(100),
            flex_grow: 0.0,
            flex_shrink: 0.0,
            ..default()
        },
    ));
    // The Japanese raster label collides with the left ornament. Keep the
    // existing hitbox, but typeset this longer label inside the blank frame.
    if let Some(label) = save_load_tab_live_label(locale, mode) {
        button.with_children(|parent| {
            parent.spawn((Node {
                position_type: PositionType::Absolute,
                left: percent(12.0), top: percent(18.0),
                width: percent(76.0), height: percent(64.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            }, Pickable::IGNORE)).with_children(|parent| {
                parent.spawn((Text::new(label), TextFont {
                    font: assets.load(ui_font(locale)), font_size: 18.0, ..default()
                }, TextColor(BLUE), TextLayout::new_with_justify(Justify::Center),
                Pickable::IGNORE));
            });
        });
    }
}

fn save_load_navigation_modes(mode: SaveLoadMode) -> &'static [SaveLoadMode] {
    const LOAD_MODES: &[SaveLoadMode] = &[SaveLoadMode::QuickLoad, SaveLoadMode::Load];
    const SAVE_MODES: &[SaveLoadMode] = &[SaveLoadMode::Save];
    match mode {
        SaveLoadMode::QuickLoad | SaveLoadMode::Load => LOAD_MODES,
        SaveLoadMode::Save => SAVE_MODES,
    }
}

fn manual_save_page(slot: usize) -> usize {
    slot.clamp(1, SAVELOAD_SLOT_COUNT).saturating_sub(1) / SAVELOAD_ITEMS_PER_PAGE
}

fn save_load_slot(
    parent: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    locale: Locale,
    store: &SaveStore,
    key: &str,
    number: Option<usize>,
    action: UiAction,
) {
    let saved = store.load(key).ok();
    let thumbnail = saved
        .as_ref()
        .and_then(|session| session.background.clone())
        .unwrap_or_else(|| "assets/ui/icons/save_slot_empty.png".to_string());
    let label = match number {
        Some(number) => save_slot_title(locale, number, saved.as_ref()),
        None => ui(locale, "快速存档", "クイックセーブ", "").to_string(),
    };
    let font = assets.load(ui_font(locale));
    parent
        .spawn((
            Button,
            action,
            SaveLoadSlotButton,
            SaveSlotFade { opacity: 0.75 },
            Node {
                width: px(280.0 * UNITY_UI_SCALE),
                height: px(236.0 * UNITY_UI_SCALE),
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .with_children(|slot| {
            slot.spawn((
                SaveSlotImage,
                ImageNode {
                    color: Color::WHITE.with_alpha(0.75),
                    ..ImageNode::new(assets.load("assets/ui/A16.png"))
                        .with_mode(NodeImageMode::Stretch)
                },
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                Pickable::IGNORE,
            ));
            slot.spawn((
                SaveSlotImage,
                ImageNode {
                    color: Color::WHITE.with_alpha(0.75),
                    ..ImageNode::new(assets.load(thumbnail)).with_mode(NodeImageMode::Stretch)
                },
                Node {
                    position_type: PositionType::Absolute,
                    left: px(1.0 * UNITY_UI_SCALE),
                    top: px(1.0 * UNITY_UI_SCALE),
                    width: px(278.0 * UNITY_UI_SCALE),
                    height: px(187.0 * UNITY_UI_SCALE),
                    ..default()
                },
                Pickable::IGNORE,
            ));
            slot.spawn((
                SaveSlotText,
                Text::new(label),
                TextFont {
                    font,
                    font_size: SAVELOAD_SLOT_LABEL_FONT_SIZE * UNITY_UI_SCALE,
                    ..default()
                },
                TextColor(BLUE),
                TextLayout::new_with_justify(Justify::Center),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    right: px(0),
                    bottom: px(1.0 * UNITY_UI_SCALE),
                    height: px(SAVELOAD_SLOT_LABEL_HEIGHT * UNITY_UI_SCALE),
                    ..default()
                },
                Pickable::IGNORE,
            ));
        });
}

fn save_slot_title(locale: Locale, number: usize, saved: Option<&Session>) -> String {
    let value = match saved {
        Some(session) if !session.save_date_time.is_empty() => session.save_date_time.as_str(),
        Some(_) => ui(locale, "已保存", "セーブ済み", ""),
        None => ui(locale, "空", "空き", ""),
    };
    format!("{number}. {value}")
}

fn save_load_tab_asset(locale: Locale, mode: SaveLoadMode) -> &'static str {
    match (locale, mode) {
        (Locale::Japanese, SaveLoadMode::QuickLoad) => "assets/ui/A43.png",
        (Locale::Japanese, SaveLoadMode::Load) => "assets/ui/JPA26.png",
        (Locale::Japanese, SaveLoadMode::Save) => "assets/ui/JPA25.png",
        (_, SaveLoadMode::QuickLoad) => "assets/ui/A27.png",
        (_, SaveLoadMode::Load) => "assets/ui/A26.png",
        (_, SaveLoadMode::Save) => "assets/ui/A25.png",
    }
}

fn save_load_tab_live_label(locale: Locale, mode: SaveLoadMode) -> Option<&'static str> {
    match (locale, mode) {
        (Locale::Japanese, SaveLoadMode::QuickLoad) => Some("クイックロード"),
        _ => None,
    }
}

fn save_load_return_asset(locale: Locale) -> &'static str {
    if locale == Locale::Japanese {
        "assets/ui/JPA5.png"
    } else {
        "assets/ui/A5.png"
    }
}
fn spawn_backlog(
    commands: &mut Commands,
    assets: &AssetServer,
    session: &Session,
    rollback: &RollbackHistory,
) {
    let font = assets.load(dialogue_font(session.locale));
    if session.locale == Locale::Mongolian {
        mongolian_backlog::spawn(commands, assets, session, rollback);
        return;
    }

    commands
        .spawn((
            ModalRoot,
            controller::ControllerPromptKind::Backlog,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(35.0 / 255.0, 31.0 / 255.0, 32.0 / 255.0)),
            GlobalZIndex(50),
        ))
        .with_children(|root| {
            root.spawn((ReferenceStage, reference_stage_node()))
                .with_children(|root| {
            root.spawn((
                BacklogViewport,
                BacklogAutoScroll(4),
                ScrollPosition(Vec2::new(0.0, f32::MAX)),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(BACKLOG_SIDE_MARGIN * UNITY_UI_SCALE),
                    // The scrollbar is a sibling, not part of scroll_y's
                    // layout. Reserve its width plus a real text/control gap.
                    right: px((BACKLOG_SIDE_MARGIN + BACKLOG_SCROLLBAR_WIDTH + BACKLOG_SCROLLBAR_GAP) * UNITY_UI_SCALE),
                    top: px(BACKLOG_TOP_MARGIN * UNITY_UI_SCALE),
                    bottom: px(BACKLOG_BOTTOM_MARGIN * UNITY_UI_SCALE),
                    padding: UiRect::horizontal(px(10.0 * UNITY_UI_SCALE)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(50.0 * UNITY_UI_SCALE),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
            ))
            .with_children(|content| {
                let first_history_index = session.history.len().saturating_sub(BACKLOG_CAPACITY);
                for (history_index, line) in
                    session.history.iter().enumerate().skip(first_history_index)
                {
                    let target_history_len = history_index + 1;
                    let can_rollback =
                        rollback_snapshot_position(rollback, target_history_len).is_some();
                    let speaker = line
                        .speaker
                        .as_deref()
                        .filter(|speaker| !speaker.trim().is_empty());
                    content
                        .spawn((Node {
                            width: percent(100),
                            flex_direction: FlexDirection::Column,
                            flex_shrink: 0.0,
                            ..default()
                        },))
                        .with_children(|message| {
                            message
                                .spawn((Node {
                                    width: percent(100),
                                    height: px(40.0 * UNITY_UI_SCALE),
                                    align_items: AlignItems::Center,
                                    ..default()
                                },))
                                .with_children(|controls| {
                                    if let Some(speaker) = speaker {
                                        controls.spawn((
                                            DialogueText,
                                            Text::new(speaker),
                                            TextFont {
                                                font: font.clone(),
                                                font_size: 30.0 * UNITY_UI_SCALE,
                                                ..default()
                                            },
                                            TextColor(Color::WHITE),
                                            Node {
                                                flex_grow: 1.0,
                                                min_width: px(0),
                                                ..default()
                                            },
                                        ));
                                    }
                                    if can_rollback {
                                        controls
                                            .spawn((
                                                Button,
                                                InvisibleButton,
                                                UiAction::RollbackToHistory(target_history_len),
                                                Node {
                                                    width: px(40.0 * UNITY_UI_SCALE),
                                                    height: px(40.0 * UNITY_UI_SCALE),
                                                    padding: UiRect::new(
                                                        px(5.0 * UNITY_UI_SCALE),
                                                        px(5.0 * UNITY_UI_SCALE),
                                                        px(0),
                                                        px(1.0 * UNITY_UI_SCALE),
                                                    ),
                                                    margin: UiRect::left(px(
                                                        if speaker.is_some() { 10.0 } else { 0.0 }
                                                            * UNITY_UI_SCALE,
                                                    )),
                                                    align_items: AlignItems::Center,
                                                    justify_content: JustifyContent::Center,
                                                    ..default()
                                                },
                                                BackgroundColor(Color::NONE),
                                            ))
                                            .with_child((
                                                ImageNode {
                                                    color: Color::WHITE.with_alpha(0.490_196_08),
                                                    ..ImageNode::new(assets.load(
                                                        "assets/ui/icons/backlog_rollback.png",
                                                    ))
                                                },
                                                Node {
                                                    width: px(26.0 * UNITY_UI_SCALE),
                                                    height: px(26.0 * UNITY_UI_SCALE),
                                                    ..default()
                                                },
                                                Pickable::IGNORE,
                                            ));
                                    }
                                });
                            message.spawn((
                                DialogueText,
                                Text::new(line.text.clone()),
                                TextFont {
                                    font: if session.locale == Locale::Russian {
                                        assets.load(crate::russian::display_font(&line.text))
                                    } else { font.clone() },
                                    font_size: 30.0 * UNITY_UI_SCALE,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                                Node {
                                    width: percent(100),
                                    min_width: px(0),
                                    ..default()
                                },
                            ));
                        });
                }
            });

            root.spawn((
                BacklogScrollTrack,
                Node {
                    position_type: PositionType::Absolute,
                    right: px(BACKLOG_SIDE_MARGIN * UNITY_UI_SCALE),
                    top: px(BACKLOG_TOP_MARGIN * UNITY_UI_SCALE),
                    bottom: px(BACKLOG_BOTTOM_MARGIN * UNITY_UI_SCALE),
                    width: px(BACKLOG_SCROLLBAR_WIDTH * UNITY_UI_SCALE),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.392_156_87)),
            ))
            .with_child((
                BacklogScrollThumb,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: percent(100),
                    min_height: px(20.0 * UNITY_UI_SCALE),
                    ..default()
                },
                BackgroundColor(Color::WHITE),
            ));

            root.spawn((
                Button,
                ControlButton,
                UiAction::CloseModal,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(BACKLOG_SIDE_MARGIN * UNITY_UI_SCALE),
                    right: px(BACKLOG_SIDE_MARGIN * UNITY_UI_SCALE),
                    bottom: px(75.0 * UNITY_UI_SCALE),
                    height: px(35.0 * UNITY_UI_SCALE),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(Color::NONE),
            ))
            .with_child((
                Text::new(ui(session.locale, "关闭", "閉じる", "ᠬᠠᠭᠠᠬᠤ")),
                TextFont {
                    font,
                    font_size: 23.0 * UNITY_UI_SCALE,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
            });
        });
}

fn update_backlog_scroll(
    mut commands: Commands,
    mut wheel: MessageReader<MouseWheel>,
    mut viewports: Query<
        (
            Entity,
            &mut ScrollPosition,
            &ComputedNode,
            Option<&mut BacklogAutoScroll>,
        ),
        With<BacklogViewport>,
    >,
    mut thumbs: Query<&mut Node, With<BacklogScrollThumb>>,
    mut tracks: Query<&mut Node, (With<BacklogScrollTrack>, Without<BacklogScrollThumb>)>,
) {
    let wheel_delta = wheel
        .read()
        .map(|event| match event.unit {
            MouseScrollUnit::Line => event.y * 40.0,
            MouseScrollUnit::Pixel => event.y,
        })
        .sum::<f32>();

    for (entity, mut scroll, computed, auto_scroll) in &mut viewports {
        let logical_size = computed.size() * computed.inverse_scale_factor();
        let logical_content = computed.content_size() * computed.inverse_scale_factor();
        let max_y = (logical_content.y - logical_size.y).max(0.0);

        if let Some(mut auto_scroll) = auto_scroll {
            scroll.y = max_y;
            auto_scroll.0 = auto_scroll.0.saturating_sub(1);
            if auto_scroll.0 == 0 {
                commands.entity(entity).remove::<BacklogAutoScroll>();
            }
        } else if wheel_delta != 0.0 {
            scroll.y = backlog_scroll_offset(scroll.y, wheel_delta, max_y);
        } else {
            scroll.y = scroll.y.clamp(0.0, max_y);
        }

        let visible_ratio = if logical_content.y <= 0.0 {
            1.0
        } else {
            (logical_size.y / logical_content.y).clamp(0.04, 1.0)
        };
        let progress = if max_y <= 0.0 {
            0.0
        } else {
            (scroll.y / max_y).clamp(0.0, 1.0)
        };
        for mut track in &mut tracks {
            track.display = if visible_ratio >= 0.999 {
                Display::None
            } else {
                Display::Flex
            };
        }
        for mut thumb in &mut thumbs {
            if visible_ratio >= 0.999 {
                // Unity hides BacklogUI's vertical scrollbar when all entries fit.
                thumb.display = Display::None;
            } else {
                thumb.display = Display::Flex;
                thumb.height = percent(visible_ratio * 100.0);
                thumb.top = percent(progress * (1.0 - visible_ratio) * 100.0);
            }
        }
    }
}

fn update_cg_gallery_scroll(
    mut wheel: MessageReader<MouseWheel>,
    mut viewports: Query<(&mut ScrollPosition, &ComputedNode), With<CgGalleryViewport>>,
) {
    let wheel_delta = wheel
        .read()
        .map(|event| match event.unit {
            MouseScrollUnit::Line => event.y * 60.0,
            MouseScrollUnit::Pixel => event.y,
        })
        .sum::<f32>();
    for (mut scroll, computed) in &mut viewports {
        let logical_size = computed.size() * computed.inverse_scale_factor();
        let logical_content = computed.content_size() * computed.inverse_scale_factor();
        let max_y = (logical_content.y - logical_size.y).max(0.0);
        if wheel_delta != 0.0 {
            scroll.y = backlog_scroll_offset(scroll.y, wheel_delta, max_y);
        }
    }
}

fn update_bgm_gallery_scroll(
    mut wheel: MessageReader<MouseWheel>,
    mut viewports: Query<(&mut ScrollPosition, &ComputedNode), With<BgmGalleryViewport>>,
) {
    let wheel_delta = wheel
        .read()
        .map(|event| match event.unit {
            MouseScrollUnit::Line => event.y * 60.0,
            MouseScrollUnit::Pixel => event.y,
        })
        .sum::<f32>();
    for (mut scroll, computed) in &mut viewports {
        let logical_size = computed.size() * computed.inverse_scale_factor();
        let logical_content = computed.content_size() * computed.inverse_scale_factor();
        let max_y = (logical_content.y - logical_size.y).max(0.0);
        if wheel_delta != 0.0 {
            scroll.y = backlog_scroll_offset(scroll.y, wheel_delta, max_y);
        }
    }
}

fn update_gallery_drag(
    mut actions: MessageWriter<GalleryActionRequest>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut state: ResMut<GalleryDragState>,
    mut cg_viewports: Query<
        (&mut ScrollPosition, &ComputedNode, &UiGlobalTransform),
        (With<CgGalleryViewport>, Without<BgmGalleryViewport>),
    >,
    mut bgm_viewports: Query<
        (&mut ScrollPosition, &ComputedNode, &UiGlobalTransform),
        (With<BgmGalleryViewport>, Without<CgGalleryViewport>),
    >,
    items: Query<(&GalleryItemAction, &Interaction)>,
    mut contents: Query<(&GalleryScrollContent, &mut UiTransform)>,
) {
    const DRAG_THRESHOLD: f32 = 6.0;

    let Ok(window) = windows.single() else {
        return;
    };
    let dt = time.delta_secs().clamp(1.0 / 240.0, 1.0 / 30.0);

    if state.pointer.is_none() {
        let start = touches
            .iter_just_pressed()
            .next()
            .map(|touch| {
                (
                    GalleryPointer::Touch(touch.id()),
                    touch.position() * window.scale_factor(),
                )
            })
            .or_else(|| {
                (mouse.just_pressed(MouseButton::Left))
                    .then(|| {
                        window
                            .physical_cursor_position()
                            .map(|position| (GalleryPointer::Mouse, position))
                    })
                    .flatten()
            });
        if let Some((pointer, position)) = start {
            let target = if cg_viewports
                .iter()
                .any(|(_, node, transform)| node.contains_point(*transform, position))
            {
                Some(GalleryDragTarget::Cg)
            } else if bgm_viewports
                .iter()
                .any(|(_, node, transform)| node.contains_point(*transform, position))
            {
                Some(GalleryDragTarget::Bgm)
            } else {
                None
            };

            if let Some(target) = target {
                state.target = Some(target);
                state.pointer = Some(pointer);
                state.start_y = position.y;
                state.last_y = position.y;
                state.dragged = false;
                state.pending_action = items.iter().find_map(|(action, interaction)| {
                    (*interaction == Interaction::Pressed).then_some(action.0)
                });
                state.velocity_y = 0.0;
            }
        }
    }

    let mut content_update = None;
    if let Some(pointer) = state.pointer {
        let (position, released) = match pointer {
            GalleryPointer::Mouse => (
                window.physical_cursor_position(),
                mouse.just_released(MouseButton::Left) || !mouse.pressed(MouseButton::Left),
            ),
            GalleryPointer::Touch(id) => {
                let pressed = touches.get_pressed(id);
                let released_touch = touches.get_released(id);
                (
                    pressed
                        .map(|touch| touch.position() * window.scale_factor())
                        .or_else(|| {
                            released_touch.map(|touch| touch.position() * window.scale_factor())
                        }),
                    released_touch.is_some() || pressed.is_none(),
                )
            }
        };

        if let Some(position) = position {
            let total_delta = position.y - state.start_y;
            let drag_delta = if state.dragged {
                position.y - state.last_y
            } else if total_delta.abs() >= DRAG_THRESHOLD {
                state.dragged = true;
                total_delta
            } else {
                0.0
            };
            state.last_y = position.y;

            if drag_delta != 0.0 {
                match state.target {
                    Some(GalleryDragTarget::Cg) => {
                        for (mut scroll, computed, _) in &mut cg_viewports {
                            let max_y = gallery_max_scroll(computed);
                            let previous = scroll.y;
                            scroll.y = gallery_drag_position(
                                previous,
                                drag_delta * computed.inverse_scale_factor(),
                                max_y,
                            );
                            state.velocity_y =
                                gallery_drag_velocity(state.velocity_y, scroll.y - previous, dt);
                            content_update = Some((
                                GalleryDragTarget::Cg,
                                gallery_overscroll_translation(scroll.y, max_y),
                            ));
                        }
                    }
                    Some(GalleryDragTarget::Bgm) => {
                        for (mut scroll, computed, _) in &mut bgm_viewports {
                            let max_y = gallery_max_scroll(computed);
                            let previous = scroll.y;
                            scroll.y = gallery_drag_position(
                                previous,
                                drag_delta * computed.inverse_scale_factor(),
                                max_y,
                            );
                            state.velocity_y =
                                gallery_drag_velocity(state.velocity_y, scroll.y - previous, dt);
                            content_update = Some((
                                GalleryDragTarget::Bgm,
                                gallery_overscroll_translation(scroll.y, max_y),
                            ));
                        }
                    }
                    None => {}
                }
            }
        }

        if released {
            if !state.dragged
                && let Some(action) = state.pending_action
            {
                actions.write(GalleryActionRequest(action));
            }
            state.pointer = None;
            state.pending_action = None;
        }
    }

    if state.pointer.is_none()
        && let Some(target) = state.target
    {
        let mut found = false;
        let mut settled = false;
        match target {
            GalleryDragTarget::Cg => {
                for (mut scroll, computed, _) in &mut cg_viewports {
                    found = true;
                    let max_y = gallery_max_scroll(computed);
                    (scroll.y, state.velocity_y, settled) =
                        gallery_inertia_step(scroll.y, state.velocity_y, max_y, dt);
                    content_update =
                        Some((target, gallery_overscroll_translation(scroll.y, max_y)));
                }
            }
            GalleryDragTarget::Bgm => {
                for (mut scroll, computed, _) in &mut bgm_viewports {
                    found = true;
                    let max_y = gallery_max_scroll(computed);
                    (scroll.y, state.velocity_y, settled) =
                        gallery_inertia_step(scroll.y, state.velocity_y, max_y, dt);
                    content_update =
                        Some((target, gallery_overscroll_translation(scroll.y, max_y)));
                }
            }
        }
        if !found {
            *state = GalleryDragState::default();
        } else if settled {
            state.target = None;
        }
    }

    if let Some((target, offset)) = content_update {
        for (content, mut transform) in &mut contents {
            if content.0 == target {
                transform.translation.y = px(offset);
            }
        }
    }
}

const GALLERY_MAX_OVERSCROLL: f32 = 96.0;

fn gallery_max_scroll(computed: &ComputedNode) -> f32 {
    let logical_size = computed.size() * computed.inverse_scale_factor();
    let logical_content = computed.content_size() * computed.inverse_scale_factor();
    (logical_content.y - logical_size.y).max(0.0)
}

fn gallery_drag_position(current: f32, finger_delta: f32, max_y: f32) -> f32 {
    let mut movement = -finger_delta;
    if (current < 0.0 && movement < 0.0) || (current > max_y && movement > 0.0) {
        movement *= 0.34;
    }
    let mut next = current + movement;
    if current >= 0.0 && current <= max_y {
        if next < 0.0 {
            next *= 0.34;
        } else if next > max_y {
            next = max_y + (next - max_y) * 0.34;
        }
    }
    next.clamp(-GALLERY_MAX_OVERSCROLL, max_y + GALLERY_MAX_OVERSCROLL)
}

fn gallery_drag_velocity(previous: f32, movement: f32, dt: f32) -> f32 {
    let instantaneous = (movement / dt).clamp(-2600.0, 2600.0);
    (previous + (instantaneous - previous) * 0.55).clamp(-2600.0, 2600.0)
}

fn gallery_overscroll_translation(position: f32, max_y: f32) -> f32 {
    position.clamp(0.0, max_y) - position
}

fn gallery_inertia_step(position: f32, velocity: f32, max_y: f32, dt: f32) -> (f32, f32, bool) {
    let boundary = position.clamp(0.0, max_y);
    let outside = boundary - position;
    let mut velocity = velocity;
    if outside != 0.0 {
        velocity += outside * 180.0 * dt;
        velocity *= (-18.0 * dt).exp();
    } else {
        velocity *= (-4.2 * dt).exp();
    }

    let previous_position = position;
    let mut position =
        (position + velocity * dt).clamp(-GALLERY_MAX_OVERSCROLL, max_y + GALLERY_MAX_OVERSCROLL);
    if (previous_position < 0.0 && position >= 0.0)
        || (previous_position > max_y && position <= max_y)
    {
        position = previous_position.clamp(0.0, max_y);
        velocity = 0.0;
        return (position, velocity, true);
    }
    let settled = (position - position.clamp(0.0, max_y)).abs() < 0.35 && velocity.abs() < 4.0;
    if settled {
        position = position.clamp(0.0, max_y);
        velocity = 0.0;
    }
    (position, velocity, settled)
}

fn update_tips_horizontal_drag(
    mut actions: MessageWriter<GalleryActionRequest>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut state: ResMut<TipsHorizontalDragState>,
    mut viewports: Query<
        (
            Entity,
            &mut ScrollPosition,
            &ComputedNode,
            &UiGlobalTransform,
        ),
        With<TipsHorizontalViewport>,
    >,
    items: Query<(
        &TipsItemAction,
        &ComputedNode,
        &UiGlobalTransform,
        Option<&DisabledButton>,
        Option<&InheritedVisibility>,
    )>,
    mut contents: Query<&mut UiTransform, With<TipsHorizontalContent>>,
) {
    const DRAG_THRESHOLD: f32 = 8.0;
    state.released_drag = false;

    let Ok(window) = windows.single() else {
        return;
    };
    let dt = time.delta_secs().clamp(1.0 / 240.0, 1.0 / 30.0);

    if state.pointer.is_none() {
        let start = touches
            .iter_just_pressed()
            .next()
            .map(|touch| {
                (
                    GalleryPointer::Touch(touch.id()),
                    mongolian_tips::canvas_pointer(window, touch.position() * window.scale_factor()),
                )
            })
            .or_else(|| {
                (mouse.just_pressed(MouseButton::Left))
                    .then(|| {
                        mongolian_tips::canvas_cursor(window)
                            .map(|position| (GalleryPointer::Mouse, position))
                    })
                    .flatten()
            });

        if let Some((pointer, position)) = start {
            let viewport = viewports
                .iter_mut()
                .filter(|(_, _, node, transform)| node.contains_point(**transform, position))
                .max_by_key(|(_, _, node, _)| node.stack_index())
                .map(|(entity, _, _, _)| entity);

            if let Some(viewport) = viewport {
                state.viewport = Some(viewport);
                state.pointer = Some(pointer);
                state.start_x = position.x;
                state.start_y = position.y;
                state.last_x = position.x;
                state.dragged = false;
                state.pending_action = items
                    .iter()
                    .filter(|(_, node, transform, disabled, visibility)| {
                        disabled.is_none()
                            && visibility.is_none_or(|visibility| visibility.get())
                            && node.contains_point(**transform, position)
                    })
                    .max_by_key(|(_, node, _, _, _)| node.stack_index())
                    .map(|(action, _, _, _, _)| action.0);
                state.velocity_x = 0.0;
            }
        }
    }

    let mut content_offset = None;
    if let Some(pointer) = state.pointer {
        let (position, released) = match pointer {
            GalleryPointer::Mouse => (
                mongolian_tips::canvas_cursor(window),
                mouse.just_released(MouseButton::Left) || !mouse.pressed(MouseButton::Left),
            ),
            GalleryPointer::Touch(id) => {
                let pressed = touches.get_pressed(id);
                let released_touch = touches.get_released(id);
                (
                    pressed
                        .map(|touch| mongolian_tips::canvas_pointer(window, touch.position() * window.scale_factor()))
                        .or_else(|| {
                            released_touch.map(|touch| mongolian_tips::canvas_pointer(window, touch.position() * window.scale_factor()))
                        }),
                    released_touch.is_some() || pressed.is_none(),
                )
            }
        };

        if let Some(position) = position {
            let total_delta = position.x - state.start_x;
            let total_motion = Vec2::new(total_delta, position.y - state.start_y).length();
            let drag_delta = if state.dragged {
                position.x - state.last_x
            } else if total_motion >= DRAG_THRESHOLD {
                state.dragged = true;
                state.pending_action = None;
                total_delta
            } else {
                0.0
            };
            state.last_x = position.x;

            if drag_delta != 0.0
                && let Some(viewport) = state.viewport
                && let Ok((_, mut scroll, computed, _)) = viewports.get_mut(viewport)
            {
                let max_x = tips_horizontal_max_scroll(computed);
                let previous = scroll.x;
                scroll.x = gallery_drag_position(
                    previous,
                    drag_delta * computed.inverse_scale_factor(),
                    max_x,
                );
                state.velocity_x = gallery_drag_velocity(state.velocity_x, scroll.x - previous, dt);
                content_offset = Some(gallery_overscroll_translation(scroll.x, max_x));
            }
        }

        if released {
            let released_on_item = position.is_some_and(|point| {
                state.viewport.and_then(|id| viewports.get(id).ok())
                    .is_some_and(|(_, _, node, transform)| node.contains_point(*transform, point))
                    && items.iter().any(|(_, node, transform, disabled, visibility)| {
                        disabled.is_none() && visibility.is_none_or(|v| v.get())
                            && node.contains_point(*transform, point)
                    })
            });
            state.released_drag = state.dragged || state.pending_action.is_none() || !released_on_item;
            if !state.dragged && released_on_item
                && let Some(action) = state.pending_action
            {
                actions.write(GalleryActionRequest(action));
            }
            state.pointer = None;
            state.pending_action = None;
        }
    }

    if state.pointer.is_none()
        && let Some(viewport) = state.viewport
    {
        if let Ok((_, mut scroll, computed, _)) = viewports.get_mut(viewport) {
            let max_x = tips_horizontal_max_scroll(computed);
            let settled;
            (scroll.x, state.velocity_x, settled) =
                gallery_inertia_step(scroll.x, state.velocity_x, max_x, dt);
            content_offset = Some(gallery_overscroll_translation(scroll.x, max_x));
            if settled {
                state.viewport = None;
            }
        } else {
            *state = TipsHorizontalDragState::default();
        }
    }

    if let Some(offset) = content_offset {
        for mut transform in &mut contents {
            transform.translation.x = px(offset);
        }
    }
}

fn tips_horizontal_max_scroll(computed: &ComputedNode) -> f32 {
    let logical_size = computed.size() * computed.inverse_scale_factor();
    let logical_content = computed.content_size() * computed.inverse_scale_factor();
    (logical_content.x - logical_size.x).max(0.0)
}

fn update_tips_drag(
    mut actions: MessageWriter<GalleryActionRequest>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut state: ResMut<TipsDragState>,
    mut lists: Query<
        (&mut ScrollPosition, &ComputedNode, &UiGlobalTransform),
        (With<TipsListViewport>, Without<TipsDescriptionViewport>),
    >,
    mut descriptions: Query<
        (&mut ScrollPosition, &ComputedNode, &UiGlobalTransform),
        (With<TipsDescriptionViewport>, Without<TipsListViewport>),
    >,
    scrollbars: Query<(&TipsScrollbar, &ComputedNode, &UiGlobalTransform)>,
    items: Query<(&TipsItemAction, &Interaction)>,
    mut contents: Query<(&TipsScrollContent, &mut UiTransform)>,
) {
    const DRAG_THRESHOLD: f32 = 6.0;

    let Ok(window) = windows.single() else {
        return;
    };
    let dt = time.delta_secs().clamp(1.0 / 240.0, 1.0 / 30.0);

    if state.pointer.is_none() {
        let start = touches
            .iter_just_pressed()
            .next()
            .map(|touch| {
                (
                    GalleryPointer::Touch(touch.id()),
                    touch.position() * window.scale_factor(),
                )
            })
            .or_else(|| {
                (mouse.just_pressed(MouseButton::Left))
                    .then(|| {
                        window
                            .physical_cursor_position()
                            .map(|position| (GalleryPointer::Mouse, position))
                    })
                    .flatten()
            });
        if let Some((pointer, position)) = start {
            let scrollbar_target = scrollbars
                .iter()
                .find(|(_, node, transform)| {
                    tips_scrollbar_contains_point(node, transform, position)
                })
                .map(|(scrollbar, _, _)| scrollbar.0);
            let viewport_target = if scrollbar_target.is_some() {
                None
            } else if lists
                .iter()
                .any(|(_, node, transform)| node.contains_point(*transform, position))
            {
                Some(TipsDragTarget::List)
            } else if descriptions
                .iter()
                .any(|(_, node, transform)| node.contains_point(*transform, position))
            {
                Some(TipsDragTarget::Description)
            } else {
                None
            };

            if let Some(target) = scrollbar_target.or(viewport_target) {
                state.target = Some(target);
                state.pointer = Some(pointer);
                state.scrollbar = scrollbar_target.is_some();
                state.start_y = position.y;
                state.last_y = position.y;
                state.dragged = state.scrollbar;
                state.pending_action = if target == TipsDragTarget::List && !state.scrollbar {
                    items.iter().find_map(|(action, interaction)| {
                        (*interaction == Interaction::Pressed).then_some(action.0)
                    })
                } else {
                    None
                };
                state.velocity_y = 0.0;
            }
        }
    }

    let mut content_update = None;
    if let Some(pointer) = state.pointer {
        let (position, released) = match pointer {
            GalleryPointer::Mouse => (
                window.physical_cursor_position(),
                mouse.just_released(MouseButton::Left) || !mouse.pressed(MouseButton::Left),
            ),
            GalleryPointer::Touch(id) => {
                let pressed = touches.get_pressed(id);
                let released_touch = touches.get_released(id);
                (
                    pressed
                        .map(|touch| touch.position() * window.scale_factor())
                        .or_else(|| {
                            released_touch.map(|touch| touch.position() * window.scale_factor())
                        }),
                    released_touch.is_some() || pressed.is_none(),
                )
            }
        };

        if let Some(position) = position {
            if state.scrollbar {
                if let Some(target) = state.target
                    && let Some(progress) =
                        tips_scrollbar_pointer_progress(target, position, &scrollbars)
                {
                    match target {
                        TipsDragTarget::List => {
                            for (mut scroll, computed, _) in &mut lists {
                                scroll.y = progress * gallery_max_scroll(computed);
                            }
                        }
                        TipsDragTarget::Description => {
                            for (mut scroll, computed, _) in &mut descriptions {
                                scroll.y = progress * gallery_max_scroll(computed);
                            }
                        }
                    }
                    content_update = Some((target, 0.0));
                }
            } else {
                let total_delta = position.y - state.start_y;
                let drag_delta = if state.dragged {
                    position.y - state.last_y
                } else if total_delta.abs() >= DRAG_THRESHOLD {
                    state.dragged = true;
                    state.pending_action = None;
                    total_delta
                } else {
                    0.0
                };
                state.last_y = position.y;

                if drag_delta != 0.0 {
                    match state.target {
                        Some(TipsDragTarget::List) => {
                            for (mut scroll, computed, _) in &mut lists {
                                let max_y = gallery_max_scroll(computed);
                                let previous = scroll.y;
                                scroll.y = gallery_drag_position(
                                    previous,
                                    drag_delta * computed.inverse_scale_factor(),
                                    max_y,
                                );
                                state.velocity_y = gallery_drag_velocity(
                                    state.velocity_y,
                                    scroll.y - previous,
                                    dt,
                                );
                                content_update = Some((
                                    TipsDragTarget::List,
                                    gallery_overscroll_translation(scroll.y, max_y),
                                ));
                            }
                        }
                        Some(TipsDragTarget::Description) => {
                            for (mut scroll, computed, _) in &mut descriptions {
                                let max_y = gallery_max_scroll(computed);
                                let previous = scroll.y;
                                scroll.y = gallery_drag_position(
                                    previous,
                                    drag_delta * computed.inverse_scale_factor(),
                                    max_y,
                                );
                                state.velocity_y = gallery_drag_velocity(
                                    state.velocity_y,
                                    scroll.y - previous,
                                    dt,
                                );
                                content_update = Some((
                                    TipsDragTarget::Description,
                                    gallery_overscroll_translation(scroll.y, max_y),
                                ));
                            }
                        }
                        None => {}
                    }
                }
            }
        }

        if released {
            if !state.dragged
                && let Some(action) = state.pending_action
            {
                actions.write(GalleryActionRequest(action));
            }
            state.pointer = None;
            state.pending_action = None;
            if state.scrollbar {
                state.target = None;
                state.scrollbar = false;
            }
        }
    }

    if state.pointer.is_none()
        && !state.scrollbar
        && let Some(target) = state.target
    {
        let mut found = false;
        let mut settled = false;
        match target {
            TipsDragTarget::List => {
                for (mut scroll, computed, _) in &mut lists {
                    found = true;
                    let max_y = gallery_max_scroll(computed);
                    (scroll.y, state.velocity_y, settled) =
                        gallery_inertia_step(scroll.y, state.velocity_y, max_y, dt);
                    content_update =
                        Some((target, gallery_overscroll_translation(scroll.y, max_y)));
                }
            }
            TipsDragTarget::Description => {
                for (mut scroll, computed, _) in &mut descriptions {
                    found = true;
                    let max_y = gallery_max_scroll(computed);
                    (scroll.y, state.velocity_y, settled) =
                        gallery_inertia_step(scroll.y, state.velocity_y, max_y, dt);
                    content_update =
                        Some((target, gallery_overscroll_translation(scroll.y, max_y)));
                }
            }
        }
        if !found || settled {
            state.target = None;
        }
    }

    if let Some((target, offset)) = content_update {
        for (content, mut transform) in &mut contents {
            if content.0 == target {
                transform.translation.y = px(offset);
            }
        }
    }
}

fn tips_scrollbar_contains_point(
    computed: &ComputedNode,
    transform: &UiGlobalTransform,
    pointer: Vec2,
) -> bool {
    let Some(local) = transform
        .try_inverse()
        .map(|inverse| inverse.transform_point2(pointer))
    else {
        return false;
    };
    // A8's thumb is wider than A7's rail. Use a slightly wider touch target
    // so the entire visible thumb (and a small finger-friendly margin) works.
    let hit_width =
        (48.0 * UNITY_UI_SCALE / computed.inverse_scale_factor()).max(computed.size().x);
    local.x.abs() <= hit_width * 0.5 && local.y.abs() <= computed.size().y * 0.5
}

fn tips_scrollbar_pointer_progress(
    target: TipsDragTarget,
    pointer: Vec2,
    scrollbars: &Query<(&TipsScrollbar, &ComputedNode, &UiGlobalTransform)>,
) -> Option<f32> {
    const THUMB_HEIGHT: f32 = 36.0 * UNITY_UI_SCALE;
    let (_, computed, transform) = scrollbars
        .iter()
        .find(|(scrollbar, _, _)| scrollbar.0 == target)?;
    let local = transform.try_inverse()?.transform_point2(pointer);
    let inverse_scale = computed.inverse_scale_factor();
    let track_height = computed.size().y * inverse_scale;
    let pointer_y = (local.y + computed.size().y * 0.5) * inverse_scale;
    Some(tips_scrollbar_progress(
        pointer_y,
        track_height,
        THUMB_HEIGHT,
    ))
}

fn tips_scrollbar_progress(pointer_y: f32, track_height: f32, thumb_height: f32) -> f32 {
    ((pointer_y - thumb_height * 0.5) / (track_height - thumb_height).max(1.0)).clamp(0.0, 1.0)
}

fn update_tips_scroll(
    mut wheel: MessageReader<MouseWheel>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut state: ResMut<TipsDragState>,
    mut lists: Query<
        (&mut ScrollPosition, &ComputedNode, &UiGlobalTransform),
        With<TipsListViewport>,
    >,
    mut descriptions: Query<
        (&mut ScrollPosition, &ComputedNode, &UiGlobalTransform),
        (With<TipsDescriptionViewport>, Without<TipsListViewport>),
    >,
    mut list_thumbs: Query<
        &mut Node,
        (
            With<TipsListScrollThumb>,
            Without<TipsDescriptionScrollThumb>,
        ),
    >,
    mut description_thumbs: Query<
        &mut Node,
        (
            With<TipsDescriptionScrollThumb>,
            Without<TipsListScrollThumb>,
        ),
    >,
    mut contents: Query<(&TipsScrollContent, &mut UiTransform)>,
) {
    let wheel_delta = wheel
        .read()
        .map(|event| match event.unit {
            MouseScrollUnit::Line => event.y * 60.0,
            MouseScrollUnit::Pixel => event.y,
        })
        .sum::<f32>();
    let cursor = windows
        .single()
        .ok()
        .and_then(Window::physical_cursor_position);

    for (mut scroll, computed, transform) in &mut lists {
        let logical_size = computed.size() * computed.inverse_scale_factor();
        let logical_content = computed.content_size() * computed.inverse_scale_factor();
        let max_y = (logical_content.y - logical_size.y).max(0.0);
        let hovered = cursor.is_some_and(|position| computed.contains_point(*transform, position));
        if state.pointer.is_none() && hovered && wheel_delta != 0.0 {
            scroll.y = backlog_scroll_offset(scroll.y, wheel_delta, max_y);
            state.target = None;
            state.velocity_y = 0.0;
            for (content, mut transform) in &mut contents {
                if content.0 == TipsDragTarget::List {
                    transform.translation.y = px(0);
                }
            }
        } else if state.target != Some(TipsDragTarget::List) {
            scroll.y = scroll.y.clamp(0.0, max_y);
        }
        let progress = if max_y <= 0.0 {
            0.0
        } else {
            (scroll.y / max_y).clamp(0.0, 1.0)
        };
        for mut thumb in &mut list_thumbs {
            thumb.height = px(36.0 * UNITY_UI_SCALE);
            thumb.top = px(progress * (logical_size.y - 36.0 * UNITY_UI_SCALE).max(0.0));
        }
    }
    for (mut scroll, computed, transform) in &mut descriptions {
        let logical_size = computed.size() * computed.inverse_scale_factor();
        let logical_content = computed.content_size() * computed.inverse_scale_factor();
        let max_y = (logical_content.y - logical_size.y).max(0.0);
        let hovered = cursor.is_some_and(|position| computed.contains_point(*transform, position));
        if state.pointer.is_none() && hovered && wheel_delta != 0.0 {
            scroll.y = backlog_scroll_offset(scroll.y, wheel_delta, max_y);
            state.target = None;
            state.velocity_y = 0.0;
            for (content, mut transform) in &mut contents {
                if content.0 == TipsDragTarget::Description {
                    transform.translation.y = px(0);
                }
            }
        } else if state.target != Some(TipsDragTarget::Description) {
            scroll.y = scroll.y.clamp(0.0, max_y);
        }
        let progress = if max_y <= 0.0 {
            0.0
        } else {
            (scroll.y / max_y).clamp(0.0, 1.0)
        };
        for mut thumb in &mut description_thumbs {
            thumb.height = px(36.0 * UNITY_UI_SCALE);
            thumb.top = px(progress * (logical_size.y - 36.0 * UNITY_UI_SCALE).max(0.0));
        }
    }
}

fn tips_list_item_visuals(
    selected: Query<&TipsDetailRoot, Added<TipsDetailRoot>>,
    mut frames: Query<(&TipsItemAction, &mut ImageNode), Without<DisabledButton>>,
    items: Query<
        (&Interaction, &Children, Option<&DisabledButton>),
        (Changed<Interaction>, With<TipsListItemButton>),
    >,
    mut labels: Query<&mut TextColor>,
) {
    if let Some(detail) = selected.iter().last() {
        for (action, mut frame) in &mut frames {
            frame.color = if matches!(action.0, UiAction::ViewTip(i, _) if i == detail.0) {
                Color::srgb_u8(193, 221, 250)
            } else {
                Color::WHITE
            };
        }
    }
    for (interaction, children, disabled) in &items {
        let color = tips_list_text_color(*interaction, disabled.is_some());
        for child in children.iter() {
            if let Ok(mut label) = labels.get_mut(child) {
                label.0 = color;
            }
        }
    }
}

fn tips_list_text_color(interaction: Interaction, disabled: bool) -> Color {
    let (multiplier, alpha) = if disabled {
        (0.784_313_74, 0.501_960_8)
    } else {
        match interaction {
            Interaction::None => (1.0, 1.0),
            Interaction::Hovered => (0.960_784_3, 1.0),
            Interaction::Pressed => (0.784_313_74, 1.0),
        }
    };
    Color::srgba(
        0.149_019_61 * multiplier,
        0.333_333_34 * multiplier,
        0.607_843_16 * multiplier,
        alpha,
    )
}

fn backlog_scroll_offset(current: f32, wheel_delta: f32, max: f32) -> f32 {
    (current - wheel_delta).clamp(0.0, max.max(0.0))
}

fn chapter_title(product: ChapterProduct, locale: Locale) -> &'static str {
    match locale {
        Locale::Chinese => product.title_zh,
        Locale::TraditionalChinese => crate::traditional::ui(product.title_zh),
        Locale::Japanese => product.title_ja,
        Locale::Mongolian => product.title_mn,
        Locale::MongolianCyrillic => product.title_mn_cyrl,
        Locale::English => crate::english::ui(product.title_zh),
        Locale::Russian => crate::russian::ui(product.title_zh),
    }
}

fn chapter_display_price(locale: Locale, product: ChapterProduct) -> String {
    if locale == Locale::Mongolian {
        product.price.to_string()
    } else {
        product.price.replacen('¥', "￥", 1)
    }
}

const PAYWALL_PAPER: Color = Color::srgba(244.0 / 255.0, 239.0 / 255.0, 228.0 / 255.0, 1.0);
const PAYWALL_FRAME_TINT: Color = Color::srgba(255.0 / 255.0, 248.0 / 255.0, 234.0 / 255.0, 1.0);
const PAYWALL_PRICE_PAPER: Color = Color::srgba(255.0 / 255.0, 249.0 / 255.0, 239.0 / 255.0, 1.0);
const PAYWALL_PARCHMENT: Color = Color::srgba(237.0 / 255.0, 225.0 / 255.0, 201.0 / 255.0, 1.0);
const PAYWALL_PRESSED_PARCHMENT: Color =
    Color::srgba(223.0 / 255.0, 206.0 / 255.0, 175.0 / 255.0, 1.0);
const PAYWALL_COBALT: Color = Color::srgba(36.0 / 255.0, 75.0 / 255.0, 130.0 / 255.0, 1.0);
const PAYWALL_HOVER_COBALT: Color = Color::srgba(45.0 / 255.0, 90.0 / 255.0, 148.0 / 255.0, 1.0);
const PAYWALL_INK: Color = Color::srgba(26.0 / 255.0, 43.0 / 255.0, 69.0 / 255.0, 1.0);
const PAYWALL_SECONDARY_INK: Color = Color::srgba(66.0 / 255.0, 81.0 / 255.0, 103.0 / 255.0, 1.0);
const PAYWALL_SLATE: Color = Color::srgba(100.0 / 255.0, 117.0 / 255.0, 138.0 / 255.0, 1.0);
const PAYWALL_GOLD: Color = Color::srgba(200.0 / 255.0, 155.0 / 255.0, 75.0 / 255.0, 1.0);
const PAYWALL_BUSY_FILL: Color = Color::srgba(227.0 / 255.0, 218.0 / 255.0, 200.0 / 255.0, 1.0);
const PAYWALL_BUSY_INK: Color = Color::srgba(69.0 / 255.0, 85.0 / 255.0, 107.0 / 255.0, 1.0);
const PAYWALL_SCRIM: Color = Color::srgba(18.0 / 255.0, 24.0 / 255.0, 33.0 / 255.0, 0.86);
const PAYWALL_PATTERN_TINT: Color = Color::srgba(140.0 / 255.0, 115.0 / 255.0, 76.0 / 255.0, 0.10);
const PAYWALL_SHADOW: Color = Color::srgba(11.0 / 255.0, 18.0 / 255.0, 32.0 / 255.0, 0.52);

#[inline]
fn paywall_u(v: f32) -> Val {
    px(v * UNITY_UI_SCALE)
}

fn paywall_button_colors(
    style: PaywallButtonStyle,
    interaction: Interaction,
    busy: bool,
) -> (Color, Color, Color) {
    if busy && style.disables_when_busy {
        return (PAYWALL_BUSY_FILL, PAYWALL_SLATE, PAYWALL_BUSY_INK);
    }
    match (style.kind, interaction) {
        (PaywallButtonKind::Purchase, Interaction::None) => {
            (PAYWALL_COBALT, PAYWALL_GOLD, PAYWALL_PAPER)
        }
        (PaywallButtonKind::Purchase, Interaction::Hovered) => {
            (PAYWALL_HOVER_COBALT, PAYWALL_GOLD, PAYWALL_PAPER)
        }
        (PaywallButtonKind::Purchase, Interaction::Pressed) => {
            (PAYWALL_INK, PAYWALL_GOLD, PAYWALL_PAPER)
        }
        (PaywallButtonKind::Dismiss, Interaction::None) => {
            (PAYWALL_PAPER, PAYWALL_SLATE, PAYWALL_SECONDARY_INK)
        }
        (PaywallButtonKind::Dismiss, Interaction::Hovered) => {
            (PAYWALL_PARCHMENT, PAYWALL_COBALT, PAYWALL_INK)
        }
        (PaywallButtonKind::Dismiss, Interaction::Pressed) => {
            (PAYWALL_PRESSED_PARCHMENT, PAYWALL_INK, PAYWALL_INK)
        }
    }
}

fn set_descendant_text_color(
    entity: Entity,
    color: Color,
    children_query: &Query<&Children>,
    text_colors: &mut Query<&mut TextColor>,
) {
    if let Ok(mut tc) = text_colors.get_mut(entity) {
        tc.0 = color;
    }
    if let Ok(children) = children_query.get(entity) {
        for child in children.iter() {
            set_descendant_text_color(child, color, children_query, text_colors);
        }
    }
}

fn paywall_button_visuals(
    iap: Res<crate::iap::IapService>,
    mut buttons: Query<
        (
            Entity,
            &Interaction,
            &PaywallButtonStyle,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        Or<(Changed<Interaction>, Added<PaywallButtonStyle>)>,
    >,
    children_query: Query<&Children>,
    mut text_colors: Query<&mut TextColor>,
) {
    for (entity, interaction, style, mut bg, mut border) in &mut buttons {
        let (fill, outline, ink) = paywall_button_colors(*style, *interaction, iap.busy);
        bg.0 = fill;
        *border = BorderColor::all(outline);
        set_descendant_text_color(entity, ink, &children_query, &mut text_colors);
    }
}

fn sync_paywall_runtime_state(
    mut commands: Commands,
    iap: Res<crate::iap::IapService>,
    mut prev_busy: Local<bool>,
    mut price_texts: Query<(
        &PaywallPriceText,
        &PaywallPriceLocale,
        &mut Text,
        &mut TextFont,
        &mut bevy::text::LineHeight,
    )>,
    mut buttons: Query<(
        Entity,
        &Interaction,
        &PaywallButtonStyle,
        Option<&DisabledButton>,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
    children_query: Query<&Children>,
    mut text_colors: Query<&mut TextColor>,
) {
    for (sku, price_locale, mut text, mut font, mut line_height) in &mut price_texts {
        if let Some(live) = iap.display_price(sku.0) {
            if text.0 != live {
                let (font_px, lh_px) = paywall_price_metrics(&live);
                text.0 = live;
                font.font_size = font_px * UNITY_UI_SCALE;
                *line_height = bevy::text::LineHeight::Px(lh_px * UNITY_UI_SCALE);
            }
        } else {
            let _ = price_locale;
        }
    }

    if *prev_busy != iap.busy {
        *prev_busy = iap.busy;
        for (entity, interaction, style, disabled, mut bg, mut border) in &mut buttons {
            if style.disables_when_busy {
                if iap.busy && disabled.is_none() {
                    commands.entity(entity).insert(DisabledButton);
                } else if !iap.busy && disabled.is_some() {
                    commands.entity(entity).remove::<DisabledButton>();
                }
            }
            let (fill, outline, ink) = paywall_button_colors(*style, *interaction, iap.busy);
            bg.0 = fill;
            *border = BorderColor::all(outline);
            set_descendant_text_color(entity, ink, &children_query, &mut text_colors);
        }
    }
}

fn paywall_price_metrics(label: &str) -> (f32, f32) {
    let chars = label.chars().count();
    if chars <= 8 {
        (52.0, 60.0)
    } else if chars <= 12 {
        (44.0, 52.0)
    } else if chars <= 16 {
        (36.0, 44.0)
    } else {
        (24.0, 30.0)
    }
}

fn paywall_title_metrics(title: &str) -> (f32, f32) {
    if title.chars().count() > 20 {
        (36.0, 46.0)
    } else {
        (44.0, 54.0)
    }
}

fn paywall_price_copy_for_store(
    locale: Locale,
    product: ChapterProduct,
    live_price: Option<&str>,
    is_android: bool,
    is_ios: bool,
) -> String {
    if let Some(price) = live_price.map(str::trim).filter(|s| !s.is_empty()) {
        return price.to_string();
    }
    if is_ios {
        return match locale {
            Locale::Japanese => "App Store にて価格を確認",
            Locale::TraditionalChinese => "價格以 App Store 為準",
            Locale::English => "See price in the App Store",
            Locale::Russian => "Цена в App Store",
            Locale::MongolianCyrillic => "App Store үнээр",
            Locale::Mongolian => "App Store ᠶᠢᠨ ᠦᠨ᠎ᠡ ᠪᠡᠷ",
            Locale::Chinese => "价格以 App Store 为准",
        }
        .to_string();
    }
    if is_android {
        return match locale {
            Locale::Japanese => "Google Play にて価格を確認",
            Locale::TraditionalChinese => "價格以 Google Play 為準",
            Locale::English => "See price in Google Play",
            Locale::Russian => "Цена в Google Play",
            Locale::MongolianCyrillic => "Google Play үнээр",
            Locale::Mongolian => "Google Play ᠶᠢᠨ ᠦᠨ᠎ᠡ ᠪᠡᠷ",
            Locale::Chinese => "价格以 Google Play 为准",
        }
        .to_string();
    }
    chapter_display_price(locale, product)
}

fn paywall_price_copy(
    locale: Locale,
    product: ChapterProduct,
    live_price: Option<&str>,
) -> String {
    paywall_price_copy_for_store(
        locale,
        product,
        live_price,
        cfg!(target_os = "android"),
        crate::build_mode::apple_store_iap_enabled(),
    )
}

fn paywall_localized_copy(
    locale: Locale,
    product: ChapterProduct,
    in_story_gate: bool,
    save_succeeded: bool,
) -> (
    &'static str,
    String,
    &'static str,
    [&'static str; 3],
    &'static str,
    &'static str,
    &'static str,
) {
    paywall_localized_copy_for_store(
        locale,
        product,
        in_story_gate,
        save_succeeded,
        crate::build_mode::apple_store_iap_enabled(),
    )
}

fn paywall_localized_copy_for_store(
    locale: Locale,
    product: ChapterProduct,
    in_story_gate: bool,
    save_succeeded: bool,
    is_ios: bool,
) -> (
    &'static str,
    String,
    &'static str,
    [&'static str; 3],
    &'static str,
    &'static str,
    &'static str,
) {
    let kicker = if is_ios {
        match locale {
            Locale::Japanese => "チャプター解放 · App Store",
            Locale::TraditionalChinese => "章節解鎖 · App Store",
            Locale::English => "Chapter unlock · App Store",
            Locale::Russian => "Открытие главы · App Store",
            Locale::MongolianCyrillic => "Бүлэг нээх · App Store",
            Locale::Mongolian => "ᠪᠦᠯᠦᠭ ᠨᠡᠭᠡᠭᠡᠬᠦ · App Store",
            Locale::Chinese => "章节解锁 · App Store",
        }
    } else {
        match locale {
            Locale::Japanese => "チャプター解放 · Google Play",
            Locale::TraditionalChinese => "章節解鎖 · Google Play",
            Locale::English => "Chapter unlock · Google Play",
            Locale::Russian => "Открытие главы · Google Play",
            Locale::MongolianCyrillic => "Бүлэг нээх · Google Play",
            Locale::Mongolian => "ᠪᠦᠯᠦᠭ ᠨᠡᠭᠡᠭᠡᠬᠦ · Google Play",
            Locale::Chinese => "章节解锁 · Google Play",
        }
    };
    let title = chapter_title(product, locale).to_string();
    let (intro, features) = if in_story_gate && product.product_id == "full_unlock" {
        let intro = match locale {
            Locale::Japanese => "第1・2話の無料体験はここまでです。",
            Locale::TraditionalChinese => "你已完成第一、二話的免費試玩。",
            Locale::English => "You’ve finished the free trial of Chapters 1–2.",
            Locale::Russian => "Бесплатная часть (главы 1–2) пройдена.",
            Locale::MongolianCyrillic => "1–2-р бүлгийн үнэгүй хэсэг дууслаа.",
            Locale::Mongolian => "ᠡᠬᠢᠨ ᠦ ᠬᠣᠶᠠᠷ ᠪᠦᠯᠦᠭ ᠦᠨ ᠦᠨᠡᠭᠦᠢ ᠲᠤᠷᠰᠢᠯᠲᠠ ᠳᠠᠭᠤᠰᠪᠠ᠃",
            Locale::Chinese => "你已完成第一、二话的免费试玩。",
        };
        let f1 = match locale {
            Locale::Japanese => "第3話から再開し、Ep1 本編をすべて解放",
            Locale::TraditionalChinese => "從第三話繼續，解鎖 Ep1 完整劇情",
            Locale::English => "Continue from Chapter 3 and unlock the complete Ep1 story.",
            Locale::Russian => "Продолжите с 3-й главы и откройте весь Ep1.",
            Locale::MongolianCyrillic => "3-р бүлгээс үргэлжлүүлэн Ep1-ийг бүрэн нээнэ.",
            Locale::Mongolian => "ᠭᠤᠷᠪᠠᠳᠤᠭᠠᠷ ᠪᠦᠯᠦᠭ ᠡᠴᠡ ᠦᠷᠭᠦᠯᠵᠢᠯᠡᠨ᠂ Ep1 ᠪᠦᠷᠢᠨ ᠥᠭᠦᠯᠡᠯ ᠢ ᠨᠡᠭᠡᠭᠡᠨ᠎ᠡ᠃",
            Locale::Chinese => "从第三话继续，解锁 Ep1 完整剧情",
        };
        let f2 = match locale {
            Locale::Japanese => "定期購読不要・買い切り版",
            Locale::TraditionalChinese => "無需訂閱",
            Locale::English => "No subscription required.",
            Locale::Russian => "Без подписки и скрытых платежей.",
            Locale::MongolianCyrillic => "Захиалга шаардлагагүй.",
            Locale::Mongolian => "ᠵᠠᠬᠢᠶᠠᠯᠠᠭ᠎ᠠ ᠬᠡᠷᠡᠭ ᠦᠭᠡᠢ᠃",
            Locale::Chinese => "无需订阅",
        };
        let f3 = if save_succeeded {
            match locale {
                Locale::Japanese => "進行データは自動保存済み、購入後そのまま再開可能",
                Locale::TraditionalChinese => "試玩進度已自動保存，解鎖後可接著讀",
                Locale::English => "Your trial progress was saved automatically. Pick up where you left off.",
                Locale::Russian => "Прогресс сохранён — после покупки сразу продолжите чтение.",
                Locale::MongolianCyrillic => "Ахиц автоматаар хадгалагдсан тул шууд үргэлжлүүлнэ.",
                Locale::Mongolian => "ᠲᠤᠷᠰᠢᠯᠲᠠ ᠶᠢᠨ ᠠᠬᠢᠴᠠ ᠠᠦᠲ᠋ᠣᠮᠠᠲ ᠢᠶᠠᠷ ᠬᠠᠳᠠᠭᠠᠯᠠᠭᠳᠠᠪᠠ᠃",
                Locale::Chinese => "试玩进度已自动保存，解锁后可接着读",
            }
        } else {
            match locale {
                Locale::Japanese => "購入後すぐに第3話から続きを読めます",
                Locale::TraditionalChinese => "解鎖後可從第三話繼續",
                Locale::English => "Continue from Chapter 3 after unlocking.",
                Locale::Russian => "После покупки продолжите с 3-й главы.",
                Locale::MongolianCyrillic => "Нээснээр 3-р бүлгээс үргэлжлүүлнэ.",
                Locale::Mongolian => "ᠨᠡᠭᠡᠭᠡᠭᠰᠡᠨ ᠦ ᠳᠠᠷᠠᠭ᠎ᠠ ᠭᠤᠷᠪᠠᠳᠤᠭᠠᠷ ᠪᠦᠯᠦᠭ ᠡᠴᠡ ᠦᠷᠭᠦᠯᠵᠢᠯᠡᠨ᠎ᠡ᠃",
                Locale::Chinese => "解锁后可从第三话继续",
            }
        };
        (intro, [f1, f2, f3])
    } else {
        let intro = match locale {
            Locale::Japanese => "この章の本編ストーリーを解放します。",
            Locale::TraditionalChinese => "解鎖本章節的完整劇情內容。",
            Locale::English => "Unlock this chapter to read the full story.",
            Locale::Russian => "Откройте эту главу для полного прохождения.",
            Locale::MongolianCyrillic => "Энэ бүлгийн бүрэн өгүүлэлийг нээх.",
            Locale::Mongolian => "ᠡᠨᠡ ᠪᠦᠯᠦᠭ ᠦᠨ ᠪᠦᠷᠢᠨ ᠥᠭᠦᠯᠡᠯ ᠢ ᠨᠡᠭᠡᠭᠡᠬᠦ᠃",
            Locale::Chinese => "解锁本章节的完整剧情内容。",
        };
        let f1 = match locale {
            Locale::Japanese => "購入後すぐに章選択から再生可能",
            Locale::TraditionalChinese => "購買後立即從章節列表開啟閱讀",
            Locale::English => "Playable immediately from the chapter menu.",
            Locale::Russian => "Доступно сразу после покупки в выборе глав.",
            Locale::MongolianCyrillic => "Худалдан авсны дараа шууд унших боломжтой.",
            Locale::Mongolian => "ᠬᠤᠳᠠᠯᠳᠤᠨ ᠠᠪᠤᠭᠰᠠᠨ ᠤ ᠳᠠᠷᠠᠭ᠎ᠠ ᠰᠢᠭᠤᠳ ᠤᠩᠰᠢᠨ᠎ᠠ᠃",
            Locale::Chinese => "购买后立即从章节列表开启阅读",
        };
        let f2 = match locale {
            Locale::Japanese => "定期購読不要",
            Locale::TraditionalChinese => "無需訂閱",
            Locale::English => "No subscription required.",
            Locale::Russian => "Без подписки.",
            Locale::MongolianCyrillic => "Захиалга шаардлагагүй.",
            Locale::Mongolian => "ᠵᠠᠬᠢᠶᠠᠯᠠᠭ᠎ᠠ ᠬᠡᠷᠡᠭ ᠦᠭᠡᠢ᠃",
            Locale::Chinese => "无需订阅",
        };
        let f3 = if is_ios {
            match locale {
                Locale::Japanese => "Apple Account で永続的に管理されます",
                Locale::TraditionalChinese => "購買紀錄與 Apple 帳號綁定永久有效",
                Locale::English => "Linked to your Apple Account permanently.",
                Locale::Russian => "Покупка навсегда привязана к Apple Account.",
                Locale::MongolianCyrillic => "Apple бүртгэлд бүрмөсөн хадгалагдана.",
                Locale::Mongolian => "App Store ᠳᠠᠩᠰᠠᠨ ᠳᠤ ᠥᠨᠢᠳᠡ ᠬᠠᠳᠠᠭᠠᠯᠠᠭᠳᠠᠨ᠎ᠠ᠃",
                Locale::Chinese => "购买记录永久绑定至您的 Apple 账号",
            }
        } else {
            match locale {
                Locale::Japanese => "Google Play アカウントで永続的に管理されます",
                Locale::TraditionalChinese => "購買紀錄與 Google Play 帳號綁定永久有效",
                Locale::English => "Linked to your Google Play account permanently.",
                Locale::Russian => "Покупка навсегда привязана к Google Play.",
                Locale::MongolianCyrillic => "Google Play бүртгэлд бүрмөсөн хадгалагдана.",
                Locale::Mongolian => "Google Play ᠳᠠᠩᠰᠠᠨ ᠳᠤ ᠥᠨᠢᠳᠡ ᠬᠠᠳᠠᠭᠠᠯᠠᠭᠳᠠᠨ᠎ᠠ᠃",
                Locale::Chinese => "购买记录永久绑定至您的 Google Play 账号",
            }
        };
        (intro, [f1, f2, f3])
    };
    let ownership = match locale {
        Locale::Japanese => "一回買い切り · 永久保有",
        Locale::TraditionalChinese => "一次性買斷 · 永久擁有",
        Locale::English => "One-time purchase · Yours to keep",
        Locale::Russian => "Разовая покупка · Навсегда",
        Locale::MongolianCyrillic => "Нэг удаагийн төлбөр · Бүрмөсөн",
        Locale::Mongolian => "ᠨᠢᠭᠡ ᠤᠳᠠᠭ᠎ᠠ ᠬᠤᠳᠠᠯᠳᠤᠨ ᠠᠪᠴᠤ ᠥᠨᠢᠳᠡ ᠡᠵᠡᠮᠰᠢᠨ᠎ᠡ᠃",
        Locale::Chinese => "一次性买断 · 永久拥有",
    };
    let buy = match locale {
        Locale::Japanese => "今すぐ購入",
        Locale::TraditionalChinese => "立即購買",
        Locale::English => "Buy now",
        Locale::Russian => "Купить",
        Locale::MongolianCyrillic => "Худалдан авах",
        Locale::Mongolian => "ᠬᠤᠳᠠᠯᠳᠤᠨ ᠠᠪᠬᠤ",
        Locale::Chinese => "立即购买",
    };
    let dismiss = if in_story_gate {
        match locale {
            Locale::Japanese => "タイトルへ戻る",
            Locale::TraditionalChinese => "返回標題",
            Locale::English => "Return to title",
            Locale::Russian => "На титул",
            Locale::MongolianCyrillic => "Эхлэл рүү",
            Locale::Mongolian => "ᠪᠤᠴᠠᠬᠤ",
            Locale::Chinese => "返回标题",
        }
    } else {
        match locale {
            Locale::Japanese => "閉じる",
            Locale::TraditionalChinese => "關閉",
            Locale::English => "Close",
            Locale::Russian => "Закрыть",
            Locale::MongolianCyrillic => "Хаах",
            Locale::Mongolian => "ᠬᠠᠭᠠᠬᠤ",
            Locale::Chinese => "关闭",
        }
    };
    (kicker, title, intro, features, ownership, buy, dismiss)
}

fn paywall_restore_label(locale: Locale) -> &'static str {
    match locale {
        Locale::Japanese => "購入を復元",
        Locale::TraditionalChinese => "恢復購買",
        Locale::English => "Restore",
        Locale::Russian => "Восстановить",
        Locale::MongolianCyrillic => "Сэргээх",
        Locale::Mongolian => "ᠰᠡᠷᠭᠦᠭᠡᠬᠦ",
        Locale::Chinese => "恢复购买",
    }
}

fn spawn_paywall_modal(
    commands: &mut Commands,
    assets: &AssetServer,
    locale: Locale,
    product_id: &str,
    in_story_gate: bool,
    live_price: Option<&str>,
    save_succeeded: bool,
) {
    let font = assets.load(ui_font(locale));
    let product = CHAPTER_PRODUCTS
        .iter()
        .copied()
        .find(|product| product.product_id == product_id)
        .unwrap_or(CHAPTER_PRODUCTS[0]);
    let (kicker, title, intro, features, ownership, buy_label, dismiss_label) =
        paywall_localized_copy(locale, product, in_story_gate, save_succeeded);
    let price_text = paywall_price_copy(locale, product, live_price);
    let (price_font_px, price_lh_px) = paywall_price_metrics(&price_text);
    let dismiss_action = if in_story_gate {
        UiAction::DismissPaywall
    } else {
        UiAction::CloseModal
    };

    let mut frame_image = choice_frame_image(assets);
    frame_image.color = PAYWALL_FRAME_TINT;

    commands
        .spawn((
            ModalRoot,
            PaywallModalRoot,
            controller::ControllerPromptKind::Paywall,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(PAYWALL_SCRIM),
            FocusPolicy::Block,
            bevy::picking::Pickable {
                should_block_lower: true,
                is_hoverable: false,
            },
            GlobalZIndex(99),
        ))
        .with_children(|root| {
            root.spawn((
                ImageNode {
                    color: PAYWALL_PATTERN_TINT,
                    image_mode: NodeImageMode::Tiled {
                        tile_x: true,
                        tile_y: true,
                        stretch_value: 1.0,
                    },
                    ..ImageNode::new(assets.load("assets/ui/icons/pattern_bg.png"))
                },
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                FocusPolicy::Pass,
                bevy::picking::Pickable::IGNORE,
            ));

            let (shell_h, shadow_clip_top) = if locale == Locale::Mongolian {
                (508.0, 148.0)
            } else {
                (484.0, 160.0)
            };
            let shadow_clip_h = shell_h + 36.0;
            let shadow_underlay_h = shell_h + 6.0;
            root.spawn((
                ReferenceStage,
                reference_stage_node(),
                FocusPolicy::Pass,
                bevy::picking::Pickable::IGNORE,
            ))
            .with_children(|stage| {
                stage
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: paywall_u(304.0),
                            top: paywall_u(shadow_clip_top),
                            width: paywall_u(1312.0),
                            height: paywall_u(shadow_clip_h),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        FocusPolicy::Pass,
                        bevy::picking::Pickable::IGNORE,
                    ))
                    .with_children(|shadow_clip| {
                        shadow_clip.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: paywall_u(12.0),
                                top: paywall_u(20.0),
                                width: paywall_u(1288.0),
                                height: paywall_u(shadow_underlay_h),
                                border_radius: BorderRadius::all(paywall_u(8.0)),
                                ..default()
                            },
                            BackgroundColor(PAYWALL_SHADOW),
                            FocusPolicy::Pass,
                            bevy::picking::Pickable::IGNORE,
                        ));

                        shadow_clip
                            .spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: paywall_u(16.0),
                                    top: paywall_u(16.0),
                                    width: paywall_u(1280.0),
                                    height: paywall_u(shell_h),
                                    border: UiRect::all(paywall_u(2.0)),
                                    ..default()
                                },
                                BackgroundColor(PAYWALL_PAPER),
                                BorderColor::all(PAYWALL_COBALT),
                                FocusPolicy::Block,
                            ))
                            .with_children(|shell| {
                                shell.spawn((
                                    frame_image,
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(0),
                                        top: px(0),
                                        width: percent(100),
                                        height: percent(100),
                                        ..default()
                                    },
                                    FocusPolicy::Pass,
                                    bevy::picking::Pickable::IGNORE,
                                ));

                                if locale == Locale::Mongolian {
                                    spawn_mongolian_paywall_interior(
                                        shell,
                                        &font,
                                        locale,
                                        &title,
                                        intro,
                                        &features,
                                        ownership,
                                        product.product_id,
                                        &price_text,
                                        price_font_px,
                                        price_lh_px,
                                        buy_label,
                                        dismiss_label,
                                        dismiss_action,
                                    );
                                    return;
                                }

                                let (title_font_px, title_lh_px) = paywall_title_metrics(&title);

                                shell
                                    .spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: px(0),
                                            top: px(0),
                                            width: percent(100),
                                            height: percent(100),
                                            box_sizing: BoxSizing::BorderBox,
                                            padding: UiRect::new(
                                                paywall_u(56.0),
                                                paywall_u(56.0),
                                                paywall_u(26.0),
                                                paywall_u(50.0),
                                            ),
                                            flex_direction: FlexDirection::Column,
                                            row_gap: paywall_u(12.0),
                                            ..default()
                                        },
                                        FocusPolicy::Pass,
                                        bevy::picking::Pickable::IGNORE,
                                    ))
                                    .with_children(|content| {
                                        // Header (height 92)
                                        content
                                            .spawn((
                                                Node {
                                                    width: percent(100),
                                                    height: paywall_u(92.0),
                                                    flex_shrink: 0.0,
                                                    flex_direction: FlexDirection::Column,
                                                    align_items: AlignItems::FlexStart,
                                                    justify_content: JustifyContent::FlexStart,
                                                    row_gap: paywall_u(8.0),
                                                    ..default()
                                                },
                                                FocusPolicy::Pass,
                                                bevy::picking::Pickable::IGNORE,
                                            ))
                                            .with_children(|header| {
                                                header
                                                    .spawn((
                                                        Node {
                                                            height: paywall_u(30.0),
                                                            padding: UiRect::axes(
                                                                paywall_u(12.0),
                                                                px(0),
                                                            ),
                                                            border: UiRect::all(paywall_u(1.0)),
                                                            border_radius: BorderRadius::all(
                                                                paywall_u(15.0),
                                                            ),
                                                            align_items: AlignItems::Center,
                                                            justify_content:
                                                                JustifyContent::Center,
                                                            ..default()
                                                        },
                                                        BackgroundColor(PAYWALL_PARCHMENT),
                                                        BorderColor::all(PAYWALL_GOLD),
                                                        FocusPolicy::Pass,
                                                        bevy::picking::Pickable::IGNORE,
                                                    ))
                                                    .with_child((
                                                        Text::new(kicker),
                                                        TextFont {
                                                            font: font.clone(),
                                                            font_size: 19.0 * UNITY_UI_SCALE,
                                                            ..default()
                                                        },
                                                        bevy::text::LineHeight::Px(
                                                            24.0 * UNITY_UI_SCALE,
                                                        ),
                                                        TextColor(PAYWALL_COBALT),
                                                        FocusPolicy::Pass,
                                                        bevy::picking::Pickable::IGNORE,
                                                    ));

                                                header
                                                    .spawn((
                                                        Node {
                                                            width: percent(100),
                                                            height: paywall_u(54.0),
                                                            align_items: AlignItems::Center,
                                                            justify_content:
                                                                JustifyContent::FlexStart,
                                                            ..default()
                                                        },
                                                        FocusPolicy::Pass,
                                                        bevy::picking::Pickable::IGNORE,
                                                    ))
                                                    .with_child((
                                                        Text::new(title),
                                                        TextFont {
                                                            font: font.clone(),
                                                            font_size: title_font_px
                                                                * UNITY_UI_SCALE,
                                                            ..default()
                                                        },
                                                        bevy::text::LineHeight::Px(
                                                            title_lh_px * UNITY_UI_SCALE,
                                                        ),
                                                        TextColor(PAYWALL_INK),
                                                        TextLayout::new_with_justify(Justify::Left),
                                                        FocusPolicy::Pass,
                                                        bevy::picking::Pickable::IGNORE,
                                                    ));
                                            });

                                        // GoldDivider (height 2)
                                        content.spawn((
                                            Node {
                                                width: percent(100),
                                                height: paywall_u(2.0),
                                                flex_shrink: 0.0,
                                                ..default()
                                            },
                                            BackgroundColor(PAYWALL_GOLD),
                                            FocusPolicy::Pass,
                                            bevy::picking::Pickable::IGNORE,
                                        ));

                                        // MainRow (height 274)
                                        content
                                            .spawn((
                                                Node {
                                                    width: percent(100),
                                                    height: paywall_u(274.0),
                                                    flex_shrink: 0.0,
                                                    flex_direction: FlexDirection::Row,
                                                    column_gap: paywall_u(32.0),
                                                    align_items: AlignItems::FlexStart,
                                                    ..default()
                                                },
                                                FocusPolicy::Pass,
                                                bevy::picking::Pickable::IGNORE,
                                            ))
                                            .with_children(|main_row| {
                                                // StorySummary (width 676)
                                                main_row
                                                    .spawn((
                                                        Node {
                                                            width: paywall_u(676.0),
                                                            height: percent(100),
                                                            flex_shrink: 0.0,
                                                            flex_direction: FlexDirection::Column,
                                                            row_gap: paywall_u(16.0),
                                                            padding: UiRect::top(paywall_u(10.0)),
                                                            ..default()
                                                        },
                                                        FocusPolicy::Pass,
                                                        bevy::picking::Pickable::IGNORE,
                                                    ))
                                                    .with_children(|summary| {
                                                        summary
                                                            .spawn((
                                                                Node {
                                                                    width: percent(100),
                                                                    height: Val::Auto,
                                                                    align_items:
                                                                        AlignItems::FlexStart,
                                                                    ..default()
                                                                },
                                                                FocusPolicy::Pass,
                                                                bevy::picking::Pickable::IGNORE,
                                                            ))
                                                            .with_child((
                                                                Text::new(intro),
                                                                TextFont {
                                                                    font: font.clone(),
                                                                    font_size: 28.0
                                                                        * UNITY_UI_SCALE,
                                                                    ..default()
                                                                },
                                                                bevy::text::LineHeight::Px(
                                                                    36.0 * UNITY_UI_SCALE,
                                                                ),
                                                                TextColor(PAYWALL_SECONDARY_INK),
                                                                TextLayout::new_with_justify(
                                                                    Justify::Left,
                                                                ),
                                                                FocusPolicy::Pass,
                                                                bevy::picking::Pickable::IGNORE,
                                                            ));

                                                        summary
                                                            .spawn((
                                                                Node {
                                                                    width: percent(100),
                                                                    flex_direction:
                                                                        FlexDirection::Column,
                                                                    row_gap: paywall_u(12.0),
                                                                    ..default()
                                                                },
                                                                FocusPolicy::Pass,
                                                                bevy::picking::Pickable::IGNORE,
                                                            ))
                                                            .with_children(|list| {
                                                                for item in features {
                                                                    list.spawn((
                                                                        Node {
                                                                            width: percent(100),
                                                                            height: Val::Auto,
                                                                            min_height: paywall_u(
                                                                                34.0,
                                                                            ),
                                                                            flex_direction:
                                                                                FlexDirection::Row,
                                                                            column_gap:
                                                                                paywall_u(12.0),
                                                                            align_items:
                                                                                AlignItems::FlexStart,
                                                                            ..default()
                                                                        },
                                                                        FocusPolicy::Pass,
                                                                        bevy::picking::Pickable::IGNORE,
                                                                    ))
                                                                    .with_children(|row| {
                                                                        row.spawn((
                                                                            Node {
                                                                                width: paywall_u(22.0),
                                                                                height: paywall_u(32.0),
                                                                                flex_shrink: 0.0,
                                                                                align_items:
                                                                                    AlignItems::Center,
                                                                                justify_content:
                                                                                    JustifyContent::Center,
                                                                                ..default()
                                                                            },
                                                                            FocusPolicy::Pass,
                                                                            bevy::picking::Pickable::IGNORE,
                                                                        ))
                                                                        .with_child((
                                                                            Node {
                                                                                width: paywall_u(9.0),
                                                                                height: paywall_u(9.0),
                                                                                ..default()
                                                                            },
                                                                            BackgroundColor(
                                                                                PAYWALL_GOLD,
                                                                            ),
                                                                            UiTransform {
                                                                                rotation:
                                                                                    Rot2::degrees(
                                                                                        45.0,
                                                                                    ),
                                                                                ..UiTransform::IDENTITY
                                                                            },
                                                                            FocusPolicy::Pass,
                                                                            bevy::picking::Pickable::IGNORE,
                                                                        ));

                                                                        row.spawn((
                                                                            Node {
                                                                                width: paywall_u(642.0),
                                                                                ..default()
                                                                            },
                                                                            FocusPolicy::Pass,
                                                                            bevy::picking::Pickable::IGNORE,
                                                                        ))
                                                                        .with_child((
                                                                            Text::new(item),
                                                                            TextFont {
                                                                                font: font.clone(),
                                                                                font_size: 24.0
                                                                                    * UNITY_UI_SCALE,
                                                                                ..default()
                                                                            },
                                                                            bevy::text::LineHeight::Px(
                                                                                32.0 * UNITY_UI_SCALE,
                                                                            ),
                                                                            TextColor(PAYWALL_INK),
                                                                            TextLayout::new_with_justify(
                                                                                Justify::Left,
                                                                            ),
                                                                            FocusPolicy::Pass,
                                                                            bevy::picking::Pickable::IGNORE,
                                                                        ));
                                                                    });
                                                                }
                                                            });
                                                    });

                                                // Commerce column (width 460)
                                                main_row
                                                    .spawn((
                                                        Node {
                                                            width: paywall_u(460.0),
                                                            height: percent(100),
                                                            flex_shrink: 0.0,
                                                            flex_direction: FlexDirection::Column,
                                                            row_gap: paywall_u(14.0),
                                                            ..default()
                                                        },
                                                        FocusPolicy::Pass,
                                                        bevy::picking::Pickable::IGNORE,
                                                    ))
                                                    .with_children(|commerce| {
                                                        // PriceCard (460 x 108)
                                                        commerce
                                                            .spawn((
                                                                Node {
                                                                    width: paywall_u(460.0),
                                                                    height: paywall_u(108.0),
                                                                    flex_shrink: 0.0,
                                                                    box_sizing: BoxSizing::BorderBox,
                                                                    padding: UiRect::axes(
                                                                        paywall_u(20.0),
                                                                        paywall_u(10.0),
                                                                    ),
                                                                    border: UiRect::all(
                                                                        paywall_u(2.0),
                                                                    ),
                                                                    border_radius:
                                                                        BorderRadius::all(
                                                                            paywall_u(12.0),
                                                                        ),
                                                                    flex_direction:
                                                                        FlexDirection::Column,
                                                                    align_items: AlignItems::Center,
                                                                    justify_content:
                                                                        JustifyContent::Center,
                                                                    row_gap: paywall_u(6.0),
                                                                    ..default()
                                                                },
                                                                BackgroundColor(
                                                                    PAYWALL_PRICE_PAPER,
                                                                ),
                                                                BorderColor::all(PAYWALL_GOLD),
                                                                FocusPolicy::Pass,
                                                                bevy::picking::Pickable::IGNORE,
                                                            ))
                                                            .with_children(|price_card| {
                                                                price_card
                                                                    .spawn((
                                                                        Node {
                                                                            width: percent(100),
                                                                            height: paywall_u(46.0),
                                                                            align_items:
                                                                                AlignItems::Center,
                                                                            justify_content:
                                                                                JustifyContent::Center,
                                                                            ..default()
                                                                        },
                                                                        FocusPolicy::Pass,
                                                                        bevy::picking::Pickable::IGNORE,
                                                                    ))
                                                                    .with_child((
                                                                        PaywallPriceText(
                                                                            product.product_id,
                                                                        ),
                                                                        PaywallPriceLocale(locale),
                                                                        Text::new(price_text),
                                                                        TextFont {
                                                                            font: font.clone(),
                                                                            font_size: price_font_px
                                                                                * UNITY_UI_SCALE,
                                                                            ..default()
                                                                        },
                                                                        bevy::text::LineHeight::Px(
                                                                            price_lh_px
                                                                                * UNITY_UI_SCALE,
                                                                        ),
                                                                        TextColor(PAYWALL_INK),
                                                                        TextLayout::new_with_justify(
                                                                            Justify::Center,
                                                                        ),
                                                                        FocusPolicy::Pass,
                                                                        bevy::picking::Pickable::IGNORE,
                                                                    ));

                                                                price_card
                                                                    .spawn((
                                                                        Node {
                                                                            height: paywall_u(28.0),
                                                                            padding: UiRect::axes(
                                                                                paywall_u(12.0),
                                                                                px(0),
                                                                            ),
                                                                            border_radius:
                                                                                BorderRadius::all(
                                                                                    paywall_u(14.0),
                                                                                ),
                                                                            align_items:
                                                                                AlignItems::Center,
                                                                            justify_content:
                                                                                JustifyContent::Center,
                                                                            ..default()
                                                                        },
                                                                        BackgroundColor(
                                                                            PAYWALL_PARCHMENT,
                                                                        ),
                                                                        FocusPolicy::Pass,
                                                                        bevy::picking::Pickable::IGNORE,
                                                                    ))
                                                                    .with_child((
                                                                        Text::new(ownership),
                                                                        TextFont {
                                                                            font: font.clone(),
                                                                            font_size: 18.0
                                                                                * UNITY_UI_SCALE,
                                                                            ..default()
                                                                        },
                                                                        bevy::text::LineHeight::Px(
                                                                            24.0 * UNITY_UI_SCALE,
                                                                        ),
                                                                        TextColor(PAYWALL_INK),
                                                                        TextLayout::new_with_justify(
                                                                            Justify::Center,
                                                                        ),
                                                                        FocusPolicy::Pass,
                                                                        bevy::picking::Pickable::IGNORE,
                                                                    ));
                                                            });

                                                        // Primary CTA button (460 x 72)
                                                        spawn_paywall_styled_button(
                                                            commerce,
                                                            &font,
                                                            buy_label,
                                                            UiAction::PurchaseProduct(
                                                                product.product_id,
                                                            ),
                                                            PaywallButtonStyle {
                                                                kind: PaywallButtonKind::Purchase,
                                                                disables_when_busy: true,
                                                            },
                                                            460.0,
                                                            72.0,
                                                            10.0,
                                                            20.0,
                                                            28.0,
                                                            34.0,
                                                        );

                                                        // Secondary row (460 x 66): Restore Purchases + Dismiss (Apple 3.1.1).
                                                        commerce
                                                            .spawn((
                                                                Node {
                                                                    width: paywall_u(460.0),
                                                                    height: paywall_u(66.0),
                                                                    flex_shrink: 0.0,
                                                                    flex_direction:
                                                                        FlexDirection::Row,
                                                                    column_gap: paywall_u(12.0),
                                                                    ..default()
                                                                },
                                                                FocusPolicy::Pass,
                                                                bevy::picking::Pickable::IGNORE,
                                                            ))
                                                            .with_children(|row| {
                                                                spawn_paywall_styled_button(
                                                                    row,
                                                                    &font,
                                                                    paywall_restore_label(locale),
                                                                    UiAction::RestorePurchases,
                                                                    PaywallButtonStyle {
                                                                        kind: PaywallButtonKind::Dismiss,
                                                                        disables_when_busy: true,
                                                                    },
                                                                    224.0,
                                                                    66.0,
                                                                    8.0,
                                                                    10.0,
                                                                    20.0,
                                                                    26.0,
                                                                );
                                                                spawn_paywall_styled_button(
                                                                    row,
                                                                    &font,
                                                                    dismiss_label,
                                                                    dismiss_action,
                                                                    PaywallButtonStyle {
                                                                        kind: PaywallButtonKind::Dismiss,
                                                                        disables_when_busy: false,
                                                                    },
                                                                    224.0,
                                                                    66.0,
                                                                    8.0,
                                                                    10.0,
                                                                    20.0,
                                                                    26.0,
                                                                );
                                                            });
                                                    });
                                            });
                                    });
                            });
                    });
            });
        });
}

#[allow(clippy::too_many_arguments)]
fn spawn_paywall_styled_button(
    parent: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    label: &str,
    action: UiAction,
    style: PaywallButtonStyle,
    width: f32,
    height: f32,
    radius: f32,
    pad_x: f32,
    font_size: f32,
    line_height: f32,
) {
    let (fill, outline, ink) = paywall_button_colors(style, Interaction::None, false);
    parent
        .spawn((
            Button,
            action,
            style,
            Node {
                width: paywall_u(width),
                height: paywall_u(height),
                flex_shrink: 0.0,
                box_sizing: BoxSizing::BorderBox,
                padding: UiRect::axes(paywall_u(pad_x), px(0)),
                border: UiRect::all(paywall_u(2.0)),
                border_radius: BorderRadius::all(paywall_u(radius)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(fill),
            BorderColor::all(outline),
        ))
        .with_child((
            Text::new(label),
            TextFont {
                font: font.clone(),
                font_size: font_size * UNITY_UI_SCALE,
                ..default()
            },
            bevy::text::LineHeight::Px(line_height * UNITY_UI_SCALE),
            TextColor(ink),
            TextLayout::new_with_justify(Justify::Center),
            FocusPolicy::Pass,
            bevy::picking::Pickable::IGNORE,
        ));
}

#[allow(clippy::too_many_arguments)]
fn spawn_mongolian_paywall_interior(
    shell: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    locale: Locale,
    title: &str,
    intro: &str,
    features: &[&str; 3],
    ownership: &str,
    product_id: &'static str,
    price_text: &str,
    price_font_px: f32,
    price_lh_px: f32,
    buy_label: &str,
    dismiss_label: &str,
    dismiss_action: UiAction,
) {
    // Title rail (48, 28, 128, 452)
    shell
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: paywall_u(48.0),
                top: paywall_u(28.0),
                width: paywall_u(128.0),
                height: paywall_u(452.0),
                flex_direction: FlexDirection::Row,
                column_gap: paywall_u(4.0),
                overflow: Overflow::clip(),
                ..default()
            },
            FocusPolicy::Pass,
            bevy::picking::Pickable::IGNORE,
        ))
        .with_children(|cols| {
            spawn_mongolian_columns(
                cols,
                font,
                title,
                32.0 * UNITY_UI_SCALE,
                PAYWALL_INK,
                16,
                440.0 * UNITY_UI_SCALE,
                38.0 * UNITY_UI_SCALE,
            );
        });

    // Summary columns (200, 28, 512, 452)
    let summary_text = format!("{}\n{}\n{}\n{}", intro, features[0], features[1], features[2]);
    shell
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: paywall_u(200.0),
                top: paywall_u(28.0),
                width: paywall_u(512.0),
                height: paywall_u(452.0),
                flex_direction: FlexDirection::Row,
                column_gap: paywall_u(4.0),
                overflow: Overflow::clip(),
                ..default()
            },
            FocusPolicy::Pass,
            bevy::picking::Pickable::IGNORE,
        ))
        .with_children(|cols| {
            spawn_mongolian_columns(
                cols,
                font,
                &summary_text,
                24.0 * UNITY_UI_SCALE,
                PAYWALL_INK,
                22,
                440.0 * UNITY_UI_SCALE,
                32.0 * UNITY_UI_SCALE,
            );
        });

    // Price card (744, 56, 364, 126)
    shell
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: paywall_u(744.0),
                top: paywall_u(56.0),
                width: paywall_u(364.0),
                height: paywall_u(126.0),
                box_sizing: BoxSizing::BorderBox,
                padding: UiRect::axes(paywall_u(16.0), paywall_u(12.0)),
                border: UiRect::all(paywall_u(2.0)),
                border_radius: BorderRadius::all(paywall_u(12.0)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: paywall_u(6.0),
                ..default()
            },
            BackgroundColor(PAYWALL_PRICE_PAPER),
            BorderColor::all(PAYWALL_GOLD),
            FocusPolicy::Pass,
            bevy::picking::Pickable::IGNORE,
        ))
        .with_children(|card| {
            card.spawn((
                PaywallPriceText(product_id),
                PaywallPriceLocale(locale),
                Text::new(price_text),
                TextFont {
                    font: font.clone(),
                    font_size: price_font_px * UNITY_UI_SCALE,
                    ..default()
                },
                bevy::text::LineHeight::Px(price_lh_px * UNITY_UI_SCALE),
                TextColor(PAYWALL_INK),
                TextLayout::new_with_justify(Justify::Center),
                FocusPolicy::Pass,
                bevy::picking::Pickable::IGNORE,
            ));
            card.spawn((
                Text::new(mobile_store_name(crate::build_mode::apple_store_iap_enabled())),
                TextFont {
                    font: font.clone(),
                    font_size: 18.0 * UNITY_UI_SCALE,
                    ..default()
                },
                bevy::text::LineHeight::Px(22.0 * UNITY_UI_SCALE),
                TextColor(PAYWALL_COBALT),
                TextLayout::new_with_justify(Justify::Center),
                FocusPolicy::Pass,
                bevy::picking::Pickable::IGNORE,
            ));
        });

    // Ownership vertical badge (744..1108 right/above buttons or beside return)
    let _ = ownership;

    // Purchase button (744, 206, 364, 246)
    spawn_mongolian_paywall_button(
        shell,
        font,
        buy_label,
        UiAction::PurchaseProduct(product_id),
        PaywallButtonStyle {
            kind: PaywallButtonKind::Purchase,
            disables_when_busy: true,
        },
        744.0,
        206.0,
        364.0,
        246.0,
    );

    // Restore button (1132, 56, 100, 226)
    spawn_mongolian_paywall_button(
        shell,
        font,
        paywall_restore_label(Locale::Mongolian),
        UiAction::RestorePurchases,
        PaywallButtonStyle {
            kind: PaywallButtonKind::Dismiss,
            disables_when_busy: true,
        },
        1132.0,
        56.0,
        100.0,
        226.0,
    );

    // Return button (1132, 306, 100, 174)
    spawn_mongolian_paywall_button(
        shell,
        font,
        dismiss_label,
        dismiss_action,
        PaywallButtonStyle {
            kind: PaywallButtonKind::Dismiss,
            disables_when_busy: false,
        },
        1132.0,
        306.0,
        100.0,
        174.0,
    );
}

#[allow(clippy::too_many_arguments)]
fn spawn_mongolian_paywall_button(
    parent: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    label: &str,
    action: UiAction,
    style: PaywallButtonStyle,
    left: f32,
    top: f32,
    width: f32,
    height: f32,
) {
    let (fill, outline, ink) = paywall_button_colors(style, Interaction::None, false);
    parent
        .spawn((
            Button,
            action,
            style,
            Node {
                position_type: PositionType::Absolute,
                left: paywall_u(left),
                top: paywall_u(top),
                width: paywall_u(width),
                height: paywall_u(height),
                border: UiRect::all(paywall_u(2.0)),
                border_radius: BorderRadius::all(paywall_u(10.0)),
                flex_direction: FlexDirection::Row,
                column_gap: paywall_u(4.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(fill),
            BorderColor::all(outline),
        ))
        .with_children(|cols| {
            spawn_mongolian_columns(
                cols,
                font,
                label,
                24.0 * UNITY_UI_SCALE,
                ink,
                16,
                (height - 24.0) * UNITY_UI_SCALE,
                30.0 * UNITY_UI_SCALE,
            );
        });
}

const TIPS_PER_PAGE: usize = 6;
const STANDARD_TIPS_PER_PAGE: usize = 8;
// A42's lower corner ornaments occupy the bottom of the nominal Unity
// ScrollView rectangle.  Keep both the visible clip and the pointer hot zone
// above them so text and drag gestures never run across the frame artwork.
const STANDARD_TIPS_DESCRIPTION_HEIGHT: f32 = 630.0;
const STANDARD_TIPS_LIST_TEXT_WIDTH: f32 = 290.0;
const STANDARD_TIPS_LIST_MAX_FONT_SIZE: f32 = 35.0;
const STANDARD_TIPS_LIST_MIN_FONT_SIZE: f32 = 10.0;

fn standard_text_advance_units(source: &str) -> f32 {
    source
        .chars()
        .map(|character| {
            if character.is_ascii_whitespace() {
                0.35
            } else if character.is_ascii() {
                0.58
            } else if matches!(character, '\u{0400}'..='\u{052f}') {
                // Cyrillic type is substantially narrower than a square CJK
                // glyph. Measuring it as full-width made long translated
                // glossary titles hit the minimum size and still overflow.
                0.62
            } else {
                1.0
            }
        })
        .sum()
}

fn standard_tips_list_font_size(label: &str) -> f32 {
    let advances = standard_text_advance_units(label).max(1.0);
    (STANDARD_TIPS_LIST_TEXT_WIDTH / advances).clamp(
        STANDARD_TIPS_LIST_MIN_FONT_SIZE,
        STANDARD_TIPS_LIST_MAX_FONT_SIZE,
    )
}

fn standard_tip_body_height(body: &str) -> f32 {
    // Give long entries an intrinsic scroll extent, including authored line breaks.
    const GLYPH_ADVANCES_PER_LINE: f32 = 36.0;
    const LINE_HEIGHT: f32 = 54.0;
    let lines = body
        .lines()
        .map(|paragraph| {
            let advances = standard_text_advance_units(paragraph);
            (advances / GLYPH_ADVANCES_PER_LINE).ceil().max(1.0)
        })
        .sum::<f32>();
    (lines * LINE_HEIGHT).max(STANDARD_TIPS_DESCRIPTION_HEIGHT)
}

fn unlock_all_tips(session: &mut Session, library: &GameLibrary) -> usize {
    let ids = library
        .tips(session.locale)
        .into_iter()
        .map(|tip| tip.id.clone())
        .collect::<Vec<_>>();
    for id in &ids {
        session.unlocked.insert(format!("Tips/{id}"));
    }
    ids.len()
}

/// Chinese and Japanese follow the stock Unity TipsUI layout: a numbered list
/// on the left and the selected record on the right. Traditional Mongolian is
/// deliberately kept on its separate vertical-card path until its dedicated
/// interface is designed.
fn spawn_standard_tip_content(
    root: &mut ChildSpawnerCommands, assets: &AssetServer,
    library: &GameLibrary, session: &Session, index: usize,
) {
    let tips = library.tips(session.locale);
    let Some(tip) = tips.get(index) else { return; };
    if !session.unlocked.contains(&format!("Tips/{}", tip.id)) { return; }
    let font: Handle<Font> = assets.load(ui_font(session.locale));
    root.spawn((TipsDetailRoot(index), Node {
        position_type: PositionType::Absolute, left: px(0), top: px(0),
        width: percent(100), height: percent(100), ..default()
    }, Pickable::IGNORE)).with_children(|root| {
        let body_height = standard_tip_body_height(&tip.body);
        // A42's right panel spans x=560..1870. Keep the heading centered
        // independently of the lengths of the number and localized category.
        let badge = Color::srgb_u8(41, 81, 128);
        let paper = Color::srgb_u8(250, 249, 243);
        for (label, x, width, fg, bg) in [
            (format!("No. {:02}", index + 1), 648., 154., badge, Color::NONE),
            (tip.category.clone(), 1628., 166., paper, badge),
        ] {
            let size = 31_f32.min((width - 22.) / standard_text_advance_units(&label).max(1.));
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(x * UNITY_UI_SCALE), top: px(96. * UNITY_UI_SCALE),
                    width: px(width * UNITY_UI_SCALE), height: px(53. * UNITY_UI_SCALE),
                    justify_content: JustifyContent::Center, align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(px(7. * UNITY_UI_SCALE)),
                    ..default()
                },
                BackgroundColor(bg), Pickable::IGNORE,
            )).with_child((
                Text::new(label),
                TextFont { font: font.clone(), font_size: size * UNITY_UI_SCALE, ..default() },
                TextLayout::new_with_no_wrap(), TextColor(fg), Pickable::IGNORE,
            ));
        }
        root.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px((1215. - STANDARD_TIP_TITLE_WIDTH / 2.) * UNITY_UI_SCALE),
                top: px(72. * UNITY_UI_SCALE),
                width: px(STANDARD_TIP_TITLE_WIDTH * UNITY_UI_SCALE),
                height: px(100. * UNITY_UI_SCALE),
                align_items: AlignItems::Center, justify_content: JustifyContent::Center,
                overflow: Overflow::clip(), ..default()
            },
            Pickable::IGNORE,
        )).with_child((
            Text::new(tip.title.clone()),
            TextFont {
                font: if session.locale.uses_reviewed_chapter() {
                    assets.load(reviewed_display_font(session.locale, &tip.title))
                } else { font.clone() },
                font_size: standard_tip_title_font_size(session.locale, &tip.title),
                ..default()
            },
            TextColor(BLUE), TextLayout::new_with_no_wrap(), Pickable::IGNORE,
        ));
        root.spawn((
            TipsDescriptionViewport,
            ScrollPosition::default(),
            Node {
                position_type: PositionType::Absolute,
                left: px(624.0 * UNITY_UI_SCALE),
                top: px(230.0 * UNITY_UI_SCALE),
                width: px(1170.0 * UNITY_UI_SCALE),
                height: px(STANDARD_TIPS_DESCRIPTION_HEIGHT * UNITY_UI_SCALE),
                // The detail text must be clipped on the
                // horizontal axis as well as scrolled on
                // the vertical axis.  Otherwise Bevy's
                // `scroll_y()` keeps x-overflow visible and
                // glyphs can escape across the left frame.
                overflow: Overflow {
                    x: OverflowAxis::Clip,
                    y: OverflowAxis::Scroll,
                },
                ..default()
            },
        ))
        .with_child((
            TipsScrollContent(TipsDragTarget::Description),
            UiTransform::IDENTITY,
            Text::new(tip.body.clone()),
            TextFont {
                font: if session.locale.uses_reviewed_chapter() {
                    assets.load(reviewed_display_font(session.locale, &tip.body))
                } else { font.clone() },
                font_size: 31.0 * UNITY_UI_SCALE,
                ..default()
            },
            bevy::text::LineHeight::Px(54.0 * UNITY_UI_SCALE),
            TextColor(Color::srgb_u8(39, 56, 77)),
            Node {
                width: percent(100),
                min_width: px(0),
                max_width: percent(100),
                height: px(body_height * UNITY_UI_SCALE),
                // A scrollable text child must retain its
                // full measured height.  Flex shrinking it
                // to the viewport makes the scrollbar stop
                // early while the remaining glyphs spill
                // into the lower frame ornament.
                flex_shrink: 0.0,
                padding: UiRect::right(px(10.0 * UNITY_UI_SCALE)),
                ..default()
            },
            Pickable::IGNORE,
        ));

        if body_height <= STANDARD_TIPS_DESCRIPTION_HEIGHT { return; }
        root.spawn((
            TipsScrollbar(TipsDragTarget::Description),
            ImageNode::new(assets.load("assets/ui/A7.png"))
                .with_mode(NodeImageMode::Stretch),
            Node {
                position_type: PositionType::Absolute,
                left: px(1_810.0 * UNITY_UI_SCALE),
                top: px(230.0 * UNITY_UI_SCALE),
                width: px(22.0 * UNITY_UI_SCALE),
                height: px(STANDARD_TIPS_DESCRIPTION_HEIGHT * UNITY_UI_SCALE),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_child((
            TipsDescriptionScrollThumb,
            ImageNode::new(assets.load("assets/ui/A8.png"))
                .with_mode(NodeImageMode::Stretch),
            Node {
                position_type: PositionType::Absolute,
                left: px(-7.0 * UNITY_UI_SCALE),
                top: px(0),
                width: px(36.0 * UNITY_UI_SCALE),
                height: px(36.0 * UNITY_UI_SCALE),
                ..default()
            },
            Pickable::IGNORE,
        ));
    });
}

fn spawn_standard_tips_browser(
    commands: &mut Commands,
    assets: &AssetServer,
    library: &GameLibrary,
    session: &Session,
    requested_list_page: usize,
    selected: Option<(usize, usize)>,
) {
    let font: Handle<Font> = assets.load(ui_font(session.locale));
    let tips = library.tips(session.locale);
    let initial_scroll =
        requested_list_page as f32 * STANDARD_TIPS_PER_PAGE as f32 * 101.3 * UNITY_UI_SCALE;

    let tips_page_count = tips.len().div_ceil(STANDARD_TIPS_PER_PAGE).max(1);
    let current_tips_page = requested_list_page.min(tips_page_count - 1);
    commands
        .spawn((
            ModalRoot,
            controller::ControllerPromptKind::Tips,
            controller::ControllerShoulderNav {
                prev: (current_tips_page > 0).then(|| UiAction::TipsPage(current_tips_page - 1)),
                next: (current_tips_page + 1 < tips_page_count)
                    .then(|| UiAction::TipsPage(current_tips_page + 1)),
            },
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(SETTINGS_PAPER),
            GlobalZIndex(50),
        ))
        .with_children(|root| {
            // A42 contains the list and description frames, so it must scale
            // together with the controls instead of stretching independently
            // across a wide or tall viewport.
            root.spawn((
                ReferenceStage,
                ImageNode::new(assets.load("assets/ui/A42.png")).with_mode(NodeImageMode::Stretch),
                StandardTipsStage,
                reference_stage_node(),
            ))
            .with_children(|root| {
                // TipsUI.prefab: ListScrollView is x=82, top=50, width=400,
                // bottom=165.95. Unlike the previous Rust page browser, Unity
                // keeps all records in one continuously scrolling list.
                root.spawn((
                    TipsListViewport,
                    ScrollPosition(Vec2::new(0.0, initial_scroll)),
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(82.0 * UNITY_UI_SCALE),
                        top: px(50.0 * UNITY_UI_SCALE),
                        width: px(400.0 * UNITY_UI_SCALE),
                        height: px(864.050_2 * UNITY_UI_SCALE),
                        // `scroll_y()` leaves horizontal overflow visible.  A
                        // long title would consequently bleed into the detail
                        // panel, especially in a short, wide browser window.
                        overflow: Overflow {
                            x: OverflowAxis::Clip,
                            y: OverflowAxis::Scroll,
                        },
                        ..default()
                    },
                ))
                .with_children(|viewport| {
                    viewport
                        .spawn((
                            TipsScrollContent(TipsDragTarget::List),
                            UiTransform::IDENTITY,
                            Node {
                                width: percent(100),
                                height: px(tips.len() as f32 * 101.3 * UNITY_UI_SCALE),
                                padding: UiRect::horizontal(px(10.0 * UNITY_UI_SCALE)),
                                flex_direction: FlexDirection::Column,
                                ..default()
                            },
                        ))
                        .with_children(|list| {
                            for (index, tip) in tips.iter().enumerate() {
                                let unlocked =
                                    session.unlocked.contains(&format!("Tips/{}", tip.id));
                                let mut item_image =
                                    ImageNode::new(assets.load("assets/ui/A43.png"))
                                        .with_mode(NodeImageMode::Stretch);
                                if !unlocked {
                                    item_image.color = Color::WHITE.with_alpha(0.501_960_8);
                                }
                                let mut item = list.spawn((
                                    Button,
                                    ImageOnlyButton,
                                    TipsListItemButton,
                                    TipsItemAction(if unlocked {
                                        UiAction::ViewTip(index, 0)
                                    } else {
                                        UiAction::ViewTip(usize::MAX, 0)
                                    }),
                                    item_image,
                                    Node {
                                        width: percent(100),
                                        height: px(101.3 * UNITY_UI_SCALE),
                                        flex_shrink: 0.0,
                                        align_items: AlignItems::Center,
                                        padding: UiRect::new(
                                            px(38.0 * UNITY_UI_SCALE),
                                            px(50.0 * UNITY_UI_SCALE),
                                            px(0),
                                            px(0),
                                        ),
                                        ..default()
                                    },
                                    BackgroundColor(Color::NONE),
                                ));
                                if !unlocked {
                                    item.insert(DisabledButton);
                                }
                                item.with_children(|button| {
                                    let label = format!(
                                        "{}. {}",
                                        index + 1,
                                        if unlocked { tip.title.as_str() } else { "???" }
                                    );
                                    button.spawn((
                                        Text::new(label.clone()),
                                        TextFont {
                                            font: font.clone(),
                                            font_size: if session.locale == Locale::Russian {
                                                standard_tips_list_font_size(&label).max(21.0)
                                            } else { standard_tips_list_font_size(&label) }
                                                * UNITY_UI_SCALE,
                                            ..default()
                                        },
                                        TextColor(tips_list_text_color(
                                            Interaction::None,
                                            !unlocked,
                                        )),
                                        if session.locale == Locale::Russian { TextLayout::default() }
                                        else { TextLayout::new_with_no_wrap() },
                                        Node { width: if session.locale == Locale::Russian { percent(100) }
                                            else { Val::Auto }, ..default() },
                                        Pickable::IGNORE,
                                    ));
                                });
                            }
                        });
                });

                // The stock A7/A8 scrollbar is kept outside the clipped viewport.
                root.spawn((
                    TipsScrollbar(TipsDragTarget::List),
                    ImageNode::new(assets.load("assets/ui/A7.png"))
                        .with_mode(NodeImageMode::Stretch),
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(472.0 * UNITY_UI_SCALE),
                        top: px(50.0 * UNITY_UI_SCALE),
                        width: px(22.0 * UNITY_UI_SCALE),
                        height: px(864.050_2 * UNITY_UI_SCALE),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_child((
                    TipsListScrollThumb,
                    ImageNode::new(assets.load("assets/ui/A8.png"))
                        .with_mode(NodeImageMode::Stretch),
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(-7.0 * UNITY_UI_SCALE),
                        top: px(0),
                        width: px(36.0 * UNITY_UI_SCALE),
                        height: px(36.0 * UNITY_UI_SCALE),
                        ..default()
                    },
                    Pickable::IGNORE,
                ));

                if let Some((index, _)) = selected {
                    spawn_standard_tip_content(root, assets, library, session, index);
                }

                root.spawn((
                    Button,
                    UiAction::CloseModal,
                    ImageOnlyButton,
                    ImageNode::new(assets.load(save_load_return_asset(session.locale)))
                        .with_mode(NodeImageMode::Stretch),
                    Node {
                        position_type: PositionType::Absolute,
                        // TipsUI's ReturnButton is anchored to the lower-right
                        // (runtime node x=1581.5 at the 1920 reference width).
                        left: px(1_581.5 * UNITY_UI_SCALE),
                        bottom: px(44.0 * UNITY_UI_SCALE),
                        width: px(279.0 * UNITY_UI_SCALE),
                        height: px(96.0 * UNITY_UI_SCALE),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                ));
            });
        });
}

fn spawn_tips_gallery(
    commands: &mut Commands, assets: &AssetServer, library: &GameLibrary,
    session: &Session, requested_page: usize,
) {
    if session.locale == Locale::Mongolian {
        mongolian_tips::gallery(commands, assets, library, session, requested_page);
    } else {
        spawn_standard_tips_browser(commands, assets, library, session, requested_page, None);
    }
}

fn spawn_tip_detail(
    commands: &mut Commands, assets: &AssetServer, library: &GameLibrary,
    session: &Session, index: usize, requested_page: usize,
) {
    if session.locale == Locale::Mongolian {
        mongolian_tips::detail(commands, assets, library, session, index, requested_page);
    } else {
        let tips = library.tips(session.locale);
        let Some(base) = tips.get(index) else { return; };
        if !session.unlocked.contains(&format!("Tips/{}", base.id)) { return; }
        spawn_standard_tips_browser(commands, assets, library, session,
            index / STANDARD_TIPS_PER_PAGE, Some((index, requested_page)));
    }
}

fn spawn_cg_gallery(
    commands: &mut Commands,
    assets: &AssetServer,
    library: &GameLibrary,
    session: &Session,
    page: usize,
) {
    if session.locale == Locale::Mongolian {
        mongolian_gallery::cg(commands, assets, library, session, page);
        return;
    }

    let entries = sorted_cg_entries(library);
    commands
        .spawn((
            ModalRoot,
            controller::ControllerPromptKind::Gallery,
            controller::ControllerShoulderNav {
                prev: Some(UiAction::GalleryTab(GalleryMode::Bgm)),
                next: Some(UiAction::GalleryTab(GalleryMode::Bgm)),
            },
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(PAPER),
            GlobalZIndex(50),
        ))
        .with_children(|root| {
            root.spawn((
                ImageNode::new(assets.load("assets/ui/A35.png")).with_mode(NodeImageMode::Stretch),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                Pickable::IGNORE,
            ));
            root.spawn((ReferenceStage, reference_stage_node()))
                .with_children(|root| {
                    root.spawn((
                        CgGalleryViewport,
                        ScrollPosition::default(),
                        Node {
                            position_type: PositionType::Absolute,
                            // CGGalleryUI.prefab runtime bounds at 1920x1080.
                            left: px(175.3 * UNITY_UI_SCALE),
                            right: px(169.7 * UNITY_UI_SCALE),
                            top: px(141.0 * UNITY_UI_SCALE),
                            bottom: px(156.0 * UNITY_UI_SCALE),
                            overflow: Overflow::scroll_y(),
                            ..default()
                        },
                    ))
                    .with_children(|viewport| {
                        viewport
                            .spawn((
                                GalleryScrollContent(GalleryDragTarget::Cg),
                                UiTransform::IDENTITY,
                                Node {
                                    width: percent(100),
                                    display: Display::Grid,
                                    grid_template_columns: vec![RepeatedGridTrack::px(
                                        3,
                                        505.0 * UNITY_UI_SCALE,
                                    )],
                                    grid_auto_rows: vec![GridTrack::px(285.0 * UNITY_UI_SCALE)],
                                    column_gap: px(30.0 * UNITY_UI_SCALE),
                                    row_gap: px(15.0 * UNITY_UI_SCALE),
                                    padding: UiRect::top(px(10.0 * UNITY_UI_SCALE)),
                                    ..default()
                                },
                            ))
                            .with_children(|grid| {
                                for (index, (id, path, _)) in entries.iter().enumerate() {
                                    let unlocked = cg_is_unlocked(session, library, id);
                                    let mut image = if unlocked {
                                        ImageNode::new(assets.load(path.clone()))
                                            .with_mode(NodeImageMode::Stretch)
                                    } else {
                                        ImageNode::new(assets.load("assets/ui/A34.png"))
                                            .with_mode(NodeImageMode::Stretch)
                                    };
                                    if !unlocked {
                                        image.color = Color::srgb(0.72, 0.72, 0.68);
                                    }
                                    grid.spawn((
                                        Button,
                                        ImageOnlyButton,
                                        GalleryItemAction(UiAction::ViewCg(if unlocked {
                                            index
                                        } else {
                                            usize::MAX
                                        })),
                                        image,
                                        Node {
                                            width: px(504.0 * UNITY_UI_SCALE),
                                            height: px(285.0 * UNITY_UI_SCALE),
                                            border: UiRect::all(px(4.0 * UNITY_UI_SCALE)),
                                            ..default()
                                        },
                                        BorderColor::all(BLUE),
                                    ));
                                }
                            });
                    });
                    spawn_gallery_tabs(root, assets, session.locale, GalleryMode::Cg);
                    gallery_return_button(root, assets, session.locale);
                });
        });
}

fn spawn_bgm_gallery(
    commands: &mut Commands,
    assets: &AssetServer,
    library: &GameLibrary,
    session: &Session,
    selected: Option<usize>,
    page: usize,
) {
    let font = assets.load(ui_font(session.locale));
    let tracks = sorted_bgm_tracks(library, session.locale);
    if session.locale == Locale::Mongolian {
        mongolian_gallery::music(commands, assets, library, session, page, selected);
        return;
    }

    let selected = selected
        .filter(|index| {
            tracks
                .get(*index)
                .is_some_and(|(id, path, _)| !path.is_empty() && bgm_is_unlocked(session, library, id))
        })
        .or_else(|| {
            tracks
                .iter()
                .position(|(id, path, _)| !path.is_empty() && bgm_is_unlocked(session, library, id))
        });
    let current_name = selected
        .and_then(|index| tracks.get(index))
        .map(|(_, _, name)| name.as_str())
        .unwrap_or("---");
    let available_indices = tracks
        .iter()
        .enumerate()
        .filter_map(|(index, (id, path, _))| {
            (!path.is_empty() && bgm_is_unlocked(session, library, id)).then_some(index)
        })
        .collect::<Vec<_>>();
    let selected_slot =
        selected.and_then(|index| available_indices.iter().position(|v| *v == index));
    let previous_index = selected_slot.map(|slot| {
        available_indices[(slot + available_indices.len() - 1) % available_indices.len()]
    });
    let next_index =
        selected_slot.map(|slot| available_indices[(slot + 1) % available_indices.len()]);

    commands.spawn((
        ModalRoot,
        controller::ControllerPromptKind::Gallery,
        controller::ControllerShoulderNav {
            prev: Some(UiAction::GalleryTab(GalleryMode::Cg)),
            next: Some(UiAction::GalleryTab(GalleryMode::Cg)),
        },
        Node {
        position_type: PositionType::Absolute, width: percent(100), height: percent(100),
        align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default()
    }, BackgroundColor(PAPER), GlobalZIndex(50))).with_children(|root| {
        root.spawn((ImageNode::new(assets.load("assets/ui/A35.png"))
            .with_mode(NodeImageMode::Stretch), Node {
                position_type: PositionType::Absolute, width: percent(100), height: percent(100),
                ..default()
            }, Pickable::IGNORE));
        root.spawn((ReferenceStage, reference_stage_node())).with_children(|root| {
            spawn_gallery_tabs(root, assets, session.locale, GalleryMode::Bgm);
            // Both panels stay on the same aspect-preserving stage as CG/settings.
            root.spawn((Node {
                position_type: PositionType::Absolute, left: px(70), top: px(108),
                width: px(500), height: px(486), border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(14)), ..default()
            }, BackgroundColor(PAPER), BorderColor::all(BLUE))).with_children(|panel| {
                bgm_gallery_label(panel, &font,
                    format!("{}  ·  {} / {}", ui(session.locale, "已解锁曲目", "解放済みの曲", ""),
                        available_indices.len(), tracks.len()), 19.0,
                    Node { position_type: PositionType::Absolute, left: px(22), top: px(18), ..default() });
                panel.spawn((BgmGalleryViewport, ScrollPosition::default(), Node {
                    position_type: PositionType::Absolute, left: px(12), right: px(12),
                    top: px(56), bottom: px(45), padding: UiRect::all(px(4)),
                    flex_direction: FlexDirection::Column, row_gap: px(7),
                    overflow: Overflow::scroll_y(), ..default()
                })).with_children(|list| {
                    for (index, (id, path, name)) in tracks.iter().enumerate() {
                        let unlocked = !path.is_empty() && bgm_is_unlocked(session, library, id);
                        let active = selected == Some(index);
                        let mut row = list.spawn((Button, BgmGalleryRow { active },
                            GalleryScrollContent(GalleryDragTarget::Bgm), UiTransform::IDENTITY,
                            Node { width: percent(100), height: px(46), min_height: px(46),
                                flex_shrink: 0.0, align_items: AlignItems::Center,
                                padding: UiRect::horizontal(px(14)), column_gap: px(12),
                                border: UiRect::all(px(1)), border_radius: BorderRadius::all(px(8)),
                                overflow: Overflow::clip(), ..default() },
                            BackgroundColor(bgm_gallery_row_color(Interaction::None, active)),
                            BorderColor::all(BLUE.with_alpha(if active { 1.0 } else { 0.35 }))));
                        if unlocked { row.insert(GalleryItemAction(UiAction::PreviewBgm(index))); }
                        else { row.insert(DisabledButton); }
                        row.with_children(|row| {
                            bgm_gallery_label(row, &font, format!("{:02}", index + 1), 17.0,
                                Node { width: px(28), min_width: px(28), ..default() });
                            let label = if unlocked { name.clone() } else {
                                ui(session.locale, "未解锁", "未解放", "").to_string()
                            };
                            bgm_gallery_label(row, &font, label.clone(), bgm_gallery_name_size(&label, 370.0, 19.0),
                                Node { flex_grow: 1.0, min_width: px(0), ..default() });
                            if active {
                                let mut icon = ImageNode::new(assets.load("assets/ui/icons/play.png"));
                                icon.color = BLUE;
                                row.spawn((icon, Node { width: px(18), height: px(18), min_width: px(18), ..default() }, Pickable::IGNORE));
                            }
                        });
                    }
                });
                bgm_gallery_label(panel, &font,
                    ui(session.locale, "拖动或滚轮浏览曲目", "ドラッグ・ホイールでスクロール", "").to_string(),
                    14.0, Node { position_type: PositionType::Absolute, left: px(22), bottom: px(15), ..default() });
            });
            root.spawn((Node {
                position_type: PositionType::Absolute, left: px(596), right: px(70),
                top: px(108), height: px(486), border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(14)), align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column, ..default()
            }, BackgroundColor(PAPER), BorderColor::all(BLUE))).with_children(|player| {
                // Use the game's own ornament, not the unrelated sample album/blank Web cover.
                player.spawn((Node {
                    position_type: PositionType::Absolute, top: px(28), width: px(176), height: px(176),
                    border: UiRect::all(px(3)), border_radius: BorderRadius::all(percent(50)),
                    align_items: AlignItems::Center, justify_content: JustifyContent::Center,
                    overflow: Overflow::clip(), ..default()
                }, BackgroundColor(BLUE), BorderColor::all(BLUE))).with_children(|medallion| {
                    medallion.spawn((ImageNode::new(assets.load("assets/ui/A28.png")),
                        Node { width: px(138), height: px(139), ..default() }, Pickable::IGNORE));
                });
                bgm_gallery_label(player, &font,
                    ui(session.locale, "原声音乐", "サウンドトラック", "").to_string(), 17.0,
                    Node { position_type: PositionType::Absolute, top: px(225), ..default() });
                let name = if selected.is_some() { current_name } else {
                    ui(session.locale, "暂无已解锁曲目", "まだ曲が解放されていません", "")
                };
                bgm_gallery_label(player, &font, name.to_string(), bgm_gallery_name_size(name, 490.0, 28.0),
                    Node { position_type: PositionType::Absolute, top: px(263), left: px(28), right: px(28), ..default() });
                // The old player displayed fake 00:00 timestamps and inert shuffle/repeat icons.
                // Show an honest instruction band instead; retain the working track controls.
                player.spawn((Node { position_type: PositionType::Absolute, top: px(320),
                    left: px(32), right: px(32), height: px(1), ..default() }, BackgroundColor(BLUE.with_alpha(0.35))));
                bgm_gallery_label(player, &font,
                    ui(session.locale, "选择已解锁的曲目播放 · 循环播放", "解放済みの曲を選んで再生・ループ再生", "").to_string(), 15.0,
                    Node { position_type: PositionType::Absolute, top: px(341), left: px(16), right: px(16), ..default() });
                spawn_bgm_transport(player, assets, session.locale, selected, previous_index, next_index);
            });
            gallery_return_button(root, assets, session.locale);
        });
    });
}

fn spawn_gallery_tabs(
    parent: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    locale: Locale,
    active: GalleryMode,
) {
    parent
        .spawn((Node {
            position_type: PositionType::Absolute,
            left: percent(27.4),
            top: px(40.0 * UNITY_UI_SCALE),
            width: px(864.0 * UNITY_UI_SCALE),
            height: px(96.0 * UNITY_UI_SCALE),
            flex_direction: FlexDirection::Row,
            column_gap: px(36.0 * UNITY_UI_SCALE),
            ..default()
        },))
        .with_children(|tabs| {
            gallery_tab(tabs, assets, locale, GalleryMode::Cg, active);
            gallery_tab(tabs, assets, locale, GalleryMode::Bgm, active);
        });
}

fn gallery_tab(
    parent: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    locale: Locale,
    mode: GalleryMode,
    _active: GalleryMode,
) {
    let asset = gallery_tab_asset(locale, mode);
    let image = ImageNode::new(assets.load(asset)).with_mode(NodeImageMode::Stretch);
    parent.spawn((
        Button,
        ImageOnlyButton,
        UiAction::GalleryTab(mode),
        image,
        Node {
            width: px(414.0 * UNITY_UI_SCALE),
            height: px(96.0 * UNITY_UI_SCALE),
            ..default()
        },
    ));
}

fn gallery_tab_asset(locale: Locale, mode: GalleryMode) -> &'static str {
    match (locale, mode) {
        (Locale::Japanese, GalleryMode::Cg) => "assets/ui/JPA32.png",
        (Locale::Japanese, GalleryMode::Bgm) => "assets/ui/JPA33.png",
        (_, GalleryMode::Cg) => "assets/ui/A32.png",
        (_, GalleryMode::Bgm) => "assets/ui/A33.png",
    }
}

fn gallery_return_button(parent: &mut ChildSpawnerCommands, assets: &AssetServer, locale: Locale) {
    parent.spawn((
        Button,
        ImageOnlyButton,
        UiAction::CloseModal,
        ImageNode::new(assets.load(settings_return_asset(locale)))
            .with_mode(NodeImageMode::Stretch),
        Node {
            position_type: PositionType::Absolute,
            left: px(856.0 * UNITY_UI_SCALE),
            bottom: px(40.1 * UNITY_UI_SCALE),
            width: px(279.0 * UNITY_UI_SCALE),
            height: px(96.0 * UNITY_UI_SCALE),
            ..default()
        },
    ));
}

fn spawn_cg_viewer(commands: &mut Commands, assets: &AssetServer, path: &str) {
    commands
        .spawn((
            ModalRoot,
            controller::ControllerPromptKind::CgViewer,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::BLACK),
            GlobalZIndex(60),
        ))
        .with_children(|viewer| {
            viewer.spawn((
                ImageNode::new(assets.load(path.to_string())).with_mode(NodeImageMode::Auto),
                Node {
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                Pickable::IGNORE,
            ));
            viewer.spawn((
                Button,
                InvisibleButton,
                UiAction::GalleryTab(GalleryMode::Cg),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    top: px(0),
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                BackgroundColor(Color::NONE),
            ));
        });
}

fn bgm_gallery_label(parent: &mut ChildSpawnerCommands, font: &Handle<Font>, label: String, size: f32, node: Node) {
    parent.spawn((Text::new(label), TextFont { font: font.clone(), font_size: size, ..default() },
        TextColor(BLUE), TextLayout::new_with_justify(Justify::Center), node, Pickable::IGNORE));
}

fn bgm_gallery_name_size(label: &str, width: f32, preferred: f32) -> f32 {
    let units: f32 = label.chars().map(|ch| if ch.is_ascii() { 0.6 } else { 1.0 }).sum();
    preferred.min(width / units.max(1.0)).max(12.0)
}

fn spawn_bgm_transport(
    parent: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    locale: Locale,
    selected: Option<usize>,
    previous: Option<usize>,
    next: Option<usize>,
) {
    parent.spawn((Node {
        position_type: PositionType::Absolute, bottom: px(28),
        width: percent(100), height: px(56), justify_content: JustifyContent::Center,
        column_gap: px(16), ..default()
    },)).with_children(|transport| {
        for (icon, flip, label, action) in [
            ("next.png", true, ui(locale, "上一首", "前の曲", ""), previous),
            ("play.png", false, ui(locale, "播放", "再生", ""), selected),
            ("next.png", false, ui(locale, "下一首", "次の曲", ""), next),
        ] {
            let mut button = transport.spawn((Button, BgmGalleryRow { active: false },
                Node { width: px(138), height: px(56), column_gap: px(10),
                    align_items: AlignItems::Center, justify_content: JustifyContent::Center,
                    border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(12)), ..default() },
                BackgroundColor(bgm_gallery_row_color(Interaction::None, false)),
                BorderColor::all(BLUE.with_alpha(if action.is_some() { 1.0 } else { 0.35 }))));
            if let Some(index) = action { button.insert(UiAction::PreviewBgm(index)); }
            else { button.insert(DisabledButton); }
            button.with_children(|button| {
                let mut image = ImageNode::new(assets.load(format!("assets/ui/icons/{icon}")));
                image.color = BLUE.with_alpha(if action.is_some() { 1.0 } else { 0.4 });
                image.flip_x = flip;
                button.spawn((image, Node { width: px(23), height: px(23), ..default() }, Pickable::IGNORE));
                bgm_gallery_label(button, &assets.load(ui_font(locale)), label.to_string(), 17.0, Node::default());
            });
        }
    });
}

fn sorted_cg_entries(library: &GameLibrary) -> Vec<(String, String, String)> {
    let mut entries = library
        .backgrounds
        .iter()
        .filter_map(|(id, path)| {
            let parts = id.split('/').collect::<Vec<_>>();
            (parts.len() >= 3 && parts[1].eq_ignore_ascii_case("cg") && library.cg_is_enabled(id)).then(|| {
                (
                    id.clone(),
                    path.clone(),
                    parts.last().copied().unwrap_or(id).to_string(),
                )
            })
        })
        .collect::<Vec<_>>();
    entries.sort_by(|left, right| left.0.cmp(&right.0));
    entries.dedup_by(|left, right| left.1 == right.1);
    entries
}

fn cg_is_unlocked(session: &Session, library: &GameLibrary, id: &str) -> bool {
    if !library.cg_is_enabled(id) { return false; }
    let name = id.rsplit('/').next().unwrap_or(id);
    session.unlocked.iter().any(|unlocked| {
        unlocked.eq_ignore_ascii_case(id) || unlocked.eq_ignore_ascii_case(&format!("CG/{name}"))
    })
}

fn bgm_is_unlocked(session: &Session, library: &GameLibrary, id: &str) -> bool {
    if !library.bgm_is_enabled(id) { return false; }
    session
        .unlocked
        .iter()
        .any(|unlocked| unlocked.eq_ignore_ascii_case(&format!("BGM/{id}")))
}

// Assets/Resources/BGMRegistry.asset order, plus the Ep1 ending theme.
// Unimplemented placeholder script BGM IDs without audio clips are hidden from
// the player-facing Music Gallery so only real playable tracks appear.
const BGM_GALLERY_IDS: [&str; 25] = [
    "关东军压迫",
    "友情羁绊",
    "喜剧灾难",
    "宴会假笑",
    "悬疑暗影",
    "成年蒙太奇",
    "暮色诗意",
    "替换满洲娘",
    "深夜秘谈",
    "满洲之丘",
    "真结局主题",
    "神话史诗",
    "紧迫滑稽",
    "老友重逢",
    "胸针主题",
    "草原之心",
    "草原之心变奏",
    "草原挽歌",
    "荒城の月",
    "蒙疆风起",
    "赛马紧张",
    "顽童恶作剧",
    "鸟居龙藏登场",
    "崇正学堂校歌",
    "汤玉麟登场",
];

fn sorted_bgm_tracks(library: &GameLibrary, locale: Locale) -> Vec<(String, String, String)> {
    BGM_GALLERY_IDS
        .iter()
        .filter(|id| library.bgm_is_enabled(id))
        .filter_map(|id| {
            let path = library
                .audio_tracks
                .iter()
                .find(|(audio_id, _)| audio_id.eq_ignore_ascii_case(id))
                .map(|(_, path)| path.clone())?;
            if path.is_empty() {
                return None;
            }
            Some(((*id).to_string(), path, library.bgm_name(locale, id)))
        })
        .collect()
}

fn text_button(p: &mut ChildSpawnerCommands, font: &Handle<Font>, label: &str, action: UiAction) {
    p.spawn((
        Button,
        action,
        Node {
            width: percent(100),
            // Nine save slots must remain visible inside the modal at the
            // reference resolution even after adding the Chinese annotation.
            padding: UiRect::axes(px(22), px(8)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.08, 0.27, 0.55, 0.9)),
    ))
    .with_child((
        Text::new(label),
        TextFont {
            font: font.clone(),
            font_size: 23.,
            ..default()
        },
        TextColor(Color::WHITE),
    ));
}

fn test_jump_text_button(
    parent: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    label: &str,
    action: UiAction,
) {
    parent
        .spawn((
            Button,
            action,
            Node {
                width: percent(100),
                min_height: px(32),
                padding: UiRect::axes(px(16), px(5)),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.08, 0.27, 0.55, 0.9)),
        ))
        .with_child((
            Text::new(label),
            TextFont {
                font: font.clone(),
                font_size: 18.0,
                ..default()
            },
            TextColor(Color::WHITE),
            Pickable::IGNORE,
        ));
}

fn test_jump_bilingual_button(
    parent: &mut ChildSpawnerCommands,
    mongolian_font: &Handle<Font>,
    chinese_font: &Handle<Font>,
    mongolian: &str,
    chinese: &str,
    action: UiAction,
) {
    parent
        .spawn((
            Button,
            action,
            Node {
                width: percent(100),
                min_height: px(34),
                padding: UiRect::axes(px(14), px(5)),
                column_gap: px(10),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.08, 0.27, 0.55, 0.9)),
        ))
        .with_children(|button| {
            button.spawn((
                Text::new(mongolian),
                TextFont {
                    font: mongolian_font.clone(),
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                Pickable::IGNORE,
            ));
            button.spawn((
                Text::new(format!("（{chinese}）")),
                TextFont {
                    font: chinese_font.clone(),
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                Pickable::IGNORE,
            ));
        });
}

fn bilingual_text_button(
    p: &mut ChildSpawnerCommands,
    mongolian_font: &Handle<Font>,
    chinese_font: &Handle<Font>,
    mongolian: &str,
    chinese: &str,
    action: UiAction,
) {
    p.spawn((
        Button,
        action,
        Node {
            width: percent(100),
            padding: UiRect::axes(px(22), px(12)),
            column_gap: px(16),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.08, 0.27, 0.55, 0.9)),
    ))
    .with_children(|button| {
        button.spawn((
            Text::new(mongolian),
            TextFont {
                font: mongolian_font.clone(),
                font_size: 23.,
                ..default()
            },
            TextColor(Color::WHITE),
            Pickable::IGNORE,
        ));
        button.spawn((
            Text::new(format!("（{chinese}）")),
            TextFont {
                font: chinese_font.clone(),
                font_size: 19.,
                ..default()
            },
            TextColor(Color::WHITE),
            Pickable::IGNORE,
        ));
    });
}

fn bilingual_compact_button(
    p: &mut ChildSpawnerCommands,
    mongolian_font: &Handle<Font>,
    chinese_font: &Handle<Font>,
    mongolian: &str,
    chinese: &str,
    action: UiAction,
) {
    p.spawn((
        Button,
        action,
        Node {
            padding: UiRect::axes(px(20), px(9)),
            column_gap: px(10),
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(BLUE),
    ))
    .with_children(|button| {
        button.spawn((
            Text::new(mongolian),
            TextFont {
                font: mongolian_font.clone(),
                font_size: 20.,
                ..default()
            },
            TextColor(Color::WHITE),
            Pickable::IGNORE,
        ));
        button.spawn((
            Text::new(format!("（{chinese}）")),
            TextFont {
                font: chinese_font.clone(),
                font_size: 17.,
                ..default()
            },
            TextColor(Color::WHITE),
            Pickable::IGNORE,
        ));
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn portrait_floor_anchor_matches_unity_and_preserves_explicit_y() {
        assert_eq!(stage_actor_origin(None, 29.0, 42.0, false), (8.0, 0.0));
        assert_eq!(stage_actor_origin(Some([71.0, 0.0]), 50.0, 42.0, false), (50.0, 0.0));
        assert_eq!(stage_actor_origin(Some([30.0, -5.0]), 50.0, 21.0, false), (19.5, -5.0));
        assert_eq!(stage_actor_origin(Some([50.0, 12.0]), 50.0, 42.0, false), (29.0, 12.0));
    }

    #[test]
    fn floating_props_keep_their_separate_vertical_offset() {
        assert_eq!(stage_actor_origin(None, 50.0, 42.0, true), (29.0, 13.0));
        assert_eq!(stage_actor_origin(Some([45.0, 4.0]), 50.0, 42.0, true), (24.0, 17.0));
    }


    #[test]
    fn prop_card_clears_toolbar_at_original_scale_and_saved_position() {
        let slot = stage_actor_slot(0.72, true);
        let (_, origin) = stage_actor_origin(Some([50.0, -10.0]), 50.0, slot.x, true);
        let (size, inset) = fitted_stage_image(slot, Some(Vec2::new(801.0, 496.0)), true);
        for (viewport, zoom) in [(720.0, 1.0), (900.0, 1.0), (720.0, 1.1)] {
            let height = GAME_REFERENCE_HEIGHT * zoom;
            let floor = actor_stage_top(viewport, height) + height;
            let bottom = prop_card_bottom_percent(origin + inset.y, floor, height, viewport);
            let edge = floor - bottom * height / 100.0;
            assert!((viewport - TOOLBAR_BOTTOM - TOOLBAR_HEIGHT - edge - 28.0 * UNITY_UI_SCALE).abs() < 0.01);
            assert!(edge - size.y * height / 100.0 > 0.0);
            assert_eq!(prop_card_bottom_percent(50.0, floor, height, viewport), 50.0);
        }
    }

    #[test]
    fn portrait_reference_stage_reaches_viewport_floor_without_stretching() {
        for viewport_height in [720.0, 900.0, 1280.0] {
            assert_eq!(actor_stage_top(viewport_height, GAME_REFERENCE_HEIGHT)
                + GAME_REFERENCE_HEIGHT, viewport_height);
        }
        // Zoom retains its centre relative to the floor-aligned reference stage.
        assert_eq!(actor_stage_top(720.0, 864.0), -72.0);
        assert_eq!(actor_stage_top(900.0, 864.0), 108.0);
    }

    #[test]
    fn floor_anchored_portrait_size_keeps_faces_above_dialogue() {
        let slot = stage_actor_slot(1.0, false);
        assert_eq!(slot, Vec2::new(50.0, 100.0));
        // Source dimensions and calibrated mouth-area lower bounds of the
        // opening pair. The whole mouth must clear the nameplate top (428px).
        for (source, mouth_bottom_y) in [(Vec2::new(960.0, 1079.0), 639.0),
                                        (Vec2::new(2342.0, 2383.0), 1249.0)] {
            let (size, _) = fitted_stage_image(slot, Some(source), false);
            let height = size.y / 100.0 * GAME_REFERENCE_HEIGHT;
            let mouth_screen = GAME_REFERENCE_HEIGHT - height + height * mouth_bottom_y / source.y;
            assert!(mouth_screen < 428.0, "face intrudes into nameplate: {mouth_screen}");
            let ratio = size.x * GAME_REFERENCE_WIDTH / (size.y * GAME_REFERENCE_HEIGHT);
            assert!((ratio - source.x / source.y).abs() < 0.0001);
        }
        assert_eq!(stage_actor_slot(0.5, false), slot * 0.5);
        assert_eq!(stage_actor_slot(1.0, true), Vec2::new(42.0, 80.0));
    }

    use super::*;

    #[test]
    fn title_logo_preserves_new_psd_aspect_and_authored_positions() {
        assert_eq!(psd_title_logo_box(Locale::Japanese), [61.,42.,555.,373.]);
        assert_eq!(psd_title_logo_box(Locale::Mongolian), [112.,101.,555.,373.]);
        let png = game_asset_bytes!("assets/ui/title-psd/logo-r92.png", "../../../examples/mongolian-wind-demo/assets/ui/title-psd/logo-r92.png");
        assert_eq!(u32::from_be_bytes(png[16..20].try_into().unwrap()),555);
        assert_eq!(u32::from_be_bytes(png[20..24].try_into().unwrap()),373);
        for locale in [Locale::Chinese,Locale::TraditionalChinese,Locale::Japanese,
            Locale::Mongolian,Locale::MongolianCyrillic] {
            let [_,y,w,h] = psd_title_logo_box(locale);
            assert_eq!(w/h,555./373.);
            assert!(y+h <= psd_title_button_box(locale,0)[1]);
        }
    }


    #[test]
    fn dialogue_uses_blue_on_panel_and_white_on_dark_fullscreen() {
        assert_eq!(dialogue_text_color(false), Color::srgb(0.149, 0.333, 0.608));
        assert_eq!(dialogue_text_color(true), Color::WHITE);
    }


    #[test]
    fn gallery_drag_has_inertia_and_elastic_edges() {
        let overscrolled = gallery_drag_position(0.0, 120.0, 900.0);
        assert!(overscrolled < 0.0);
        assert!(overscrolled > -120.0);
        assert!(gallery_overscroll_translation(overscrolled, 900.0) > 0.0);

        let (moved, velocity, settled) = gallery_inertia_step(100.0, 1000.0, 900.0, 1.0 / 60.0);
        assert!(moved > 100.0);
        assert!(velocity > 0.0 && velocity < 1000.0);
        assert!(!settled);

        let mut position = overscrolled;
        let mut velocity = -300.0;
        let mut settled = false;
        for _ in 0..240 {
            (position, velocity, settled) =
                gallery_inertia_step(position, velocity, 900.0, 1.0 / 60.0);
            if settled {
                break;
            }
        }
        assert!(settled);
        assert_eq!(position, 0.0);
        assert_eq!(velocity, 0.0);
    }

    #[test]
    fn every_standard_setting_dropdown_has_a_selected_option() {
        let prefs = Preferences::default();
        for (dropdown, expected_count) in [
            (SettingsDropdown::Locale, 7),
            (SettingsDropdown::WindowMode, 2),
            (SettingsDropdown::Resolution, 3),
            (SettingsDropdown::Quality, 6),
            (SettingsDropdown::Live2d, 2),
            (SettingsDropdown::SkipMode, 2),
            (SettingsDropdown::FontSize, 4),
        ] {
            let options = settings_dropdown_options(dropdown, Locale::Chinese, &prefs);
            assert_eq!(options.len(), expected_count);
            assert_eq!(
                options.iter().filter(|(_, _, selected)| *selected).count(),
                1
            );
        }
        let mut traditional_prefs = prefs.clone();
        traditional_prefs.locale = Locale::TraditionalChinese;
        let options = settings_dropdown_options(SettingsDropdown::Locale, Locale::TraditionalChinese, &traditional_prefs);
        assert!(options.iter().any(|(label, _, selected)| label == "繁體中文" && *selected));
    }

    #[test]
    fn traditional_dialogue_and_glossary_font_covers_all_chinese_glyphs() {
        let font = ttf_parser::Face::parse(game_asset_bytes!("assets/fonts/NotoSansSC-Regular.otf", "../../../examples/mongolian-wind-demo/assets/fonts/NotoSansSC-Regular.otf"), 0).unwrap();
        let library = GameLibrary::default();
        let mut text = String::new();
        for ((locale, _), script) in &library.scripts {
            if *locale != Locale::TraditionalChinese { continue; }
            for line in &script.lines {
                if let mn_adv_script::Line::Text { text: source, .. } = line {
                    text.push_str(&crate::traditional::convert(source));
                }
            }
        }
        for tip in library.tips(Locale::TraditionalChinese) {
            text.push_str(&tip.title);
            text.push_str(&tip.body);
        }
        for character in text.chars().filter(|ch| ('\u{3400}'..='\u{9fff}').contains(ch)).collect::<std::collections::HashSet<_>>() {
            assert!(font.glyph_index(character).is_some(), "missing Traditional Chinese glyph {character}");
        }
    }

    #[test]
    fn stepped_settings_are_clamped_and_decimal_stable() {
        assert_eq!(stepped(0.9, 1, 0.0, 1.0, 0.1), 1.0);
        assert_eq!(stepped(1.0, 1, 0.0, 1.0, 0.1), 1.0);
        assert_eq!(stepped(0.0, -1, 0.0, 1.0, 0.1), 0.0);
        assert_eq!(stepped(2.2, -1, 0.5, 5.0, 0.5), 1.7);
    }

    #[test]
    fn settings_runtime_options_match_unity_defaults() {
        let prefs = Preferences::default();
        assert_eq!(RESOLUTIONS[prefs.resolution_index], (1920, 1080));
        assert_eq!(prefs.quality_index, 5);
        assert_eq!(prefs.quality_index, 5);
        assert_eq!(prefs.font_size_index, 2);
        assert_eq!(body_font_size(prefs.font_size_index), 45.0);
        assert_eq!(speaker_font_size(prefs.font_size_index), 45.0);
        assert_eq!(choice_font_size(prefs.font_size_index), 45.0);
        assert_eq!(prefs.voice_volume, 1.0);
    }

    #[test]
    fn read_only_skip_unlocks_each_script_position_after_it_is_seen() {
        let mut prefs = Preferences::default();
        let mut session = Session::new(Locale::Chinese, "Stage1");
        session.ip = 42;
        session.text = "已显示的台词".into();
        assert!(!can_skip_current(&prefs, &session));
        assert!(mark_current_read(&mut prefs, &session));
        assert!(!mark_current_read(&mut prefs, &session));
        assert!(can_skip_current(&prefs, &session));

        session.ip = 43;
        assert!(!can_skip_current(&prefs, &session));
        prefs.skip_mode = SkipMode::Everything;
        assert!(can_skip_current(&prefs, &session));
    }



    #[test]
    fn imported_mongolian_tips_font_covers_titles_and_details() {
        let face = ttf_parser::Face::parse(MONGOLIAN_TIPS_FONT_BYTES(), 0).unwrap();
        let library = GameLibrary::default();
        for tip in library.tips(Locale::Mongolian) {
            for source in [&tip.title, &tip.body] {
                if !is_legacy_pua_text(source) {
                    continue;
                }
                for character in source
                    .chars()
                    .filter(|character| !character.is_whitespace())
                {
                    assert!(
                        face.glyph_index(character).is_some(),
                        "Mongolian tips font misses U+{:04X} in Tips/{}",
                        character as u32,
                        tip.id
                    );
                }
            }
        }
    }

    #[test]
    fn imported_mongolian_dialogue_font_covers_every_mongolian_encoding() {
        let face = ttf_parser::Face::parse(MONGOLIAN_DIALOGUE_FONT_BYTES(), 0).unwrap();
        let library = GameLibrary::default();
        let mut saw_unicode = false;
        let mut saw_pdf_pua = false;
        for ((locale, script_name), script) in &library.scripts {
            if *locale != Locale::Mongolian {
                continue;
            }
            for line in &script.lines {
                let mn_adv_script::Line::Text { text, .. } = line else {
                    continue;
                };
                for character in text.chars().filter(|character| {
                    ('\u{1800}'..='\u{18af}').contains(character)
                        || ('\u{e000}'..='\u{f8ff}').contains(character)
                }) {
                    saw_unicode |= ('\u{1800}'..='\u{18af}').contains(&character);
                    saw_pdf_pua |= ('\u{e000}'..='\u{f8ff}').contains(&character);
                    assert!(
                        face.glyph_index(character).is_some(),
                        "Mongolian dialogue font misses U+{:04X} in {script_name}",
                        character as u32
                    );
                }
            }
        }
        assert!(saw_unicode, "test data must contain DOCX Unicode Mongolian");
        // Older translated chapters can still contain reviewed LegacyTips PUA text;
        // when present, the loop above verifies it with the same combined font.
        let _ = saw_pdf_pua;
    }


    #[test]
    fn mongolian_ui_font_covers_reviewed_pdf_labels() {
        let face = ttf_parser::Face::parse(MONGOLIAN_UI_FONT_BYTES(), 0).unwrap();
        let mut saw_mongolian = false;
        for source in [
            MN_UI_SETTINGS,
            MN_UI_SWITCH_LANGUAGE,
            MN_UI_TEXT_SPEED,
            MN_UI_AUTO_DELAY,
            MN_UI_MASTER_VOLUME,
            MN_UI_BGM_VOLUME,
            MN_UI_SFX_VOLUME,
            MN_UI_WINDOW,
            MN_UI_BACK,
            MN_UI_NEW_GAME,
            MN_UI_CONTINUE,
            MN_UI_CG_GALLERY,
            MN_UI_EXIT,
        ] {
            for character in source.chars().filter(|character| {
                ('\u{1800}'..='\u{18af}').contains(character)
                    || ('\u{e000}'..='\u{f8ff}').contains(character)
            }) {
                saw_mongolian = true;
                assert!(
                    face.glyph_index(character).is_some(),
                    "Mongolian UI font misses U+{:04X}",
                    character as u32
                );
            }
        }
        assert!(
            saw_mongolian,
            "reviewed UI labels must contain Mongolian text"
        );
    }

    #[test]
    fn reviewed_pdf_ui_labels_keep_their_format_controls() {
        // U+180E and U+202F are invisible but select different contextual
        // Mongolian glyphs. Removing or normalizing them changes the visible
        // word even though the remaining letters still look plausible.
        assert_eq!(MN_UI_SETTINGS, "ᠲᠣᠬᠢᠷᠠᠭᠤᠯᠭ\u{180e}ᠠ");
        assert_eq!(MN_UI_NEW_GAME, "ᠰᠢᠨ\u{180e}ᠡ ᠲᠣᠭᠯᠠᠭᠠᠮ");
        assert_eq!(MN_UI_SFX_VOLUME, "ᠳᠠᠭᠤᠨ\u{202f}ᠤ ᠬᠡᠮᠵᠢᠶ\u{180e}ᠡ");
        assert_eq!(ui_font(Locale::Mongolian), MONGOLIAN_UNICODE_FONT);
    }

    #[test]
    fn cg_prefix_is_not_rotated_with_the_mongolian_label() {
        assert_eq!(
            split_mongolian_latin_prefix(MN_UI_CG_GALLERY),
            (Some("CG"), "ᠰᠣᠨᠢᠷᠬᠠᠬᠤ")
        );
        assert_eq!(
            split_mongolian_latin_prefix(MN_UI_NEW_GAME),
            (None, MN_UI_NEW_GAME)
        );
    }


    #[test]
    fn untranslated_cjk_fallback_uses_real_cjk_face_and_preserves_source() {
        let source = "娜仁，这是因为我们与神明之间存在着一种古老的约定。";
        let columns = mongolian_dialogue_columns(source);
        assert!(columns.len() > 1 && columns.iter().all(|column| column.cjk));
        assert_eq!(columns.iter().map(|column| column.source.as_str()).collect::<String>(), source);
        let face = ttf_parser::Face::parse(game_asset_bytes!("assets/fonts/NotoSansSC-Regular.otf", "../../../examples/mongolian-wind-demo/assets/fonts/NotoSansSC-Regular.otf"), 0).unwrap();
        let capacity = (mongolian_column_usable_height(MONGOLIAN_DIALOGUE_COLUMN_HEIGHT) / 27.).floor() as usize;
        for column in columns {
            assert!(column.source.chars().count() <= capacity);
            assert!(column.source.chars().all(|ch| face.glyph_index(ch).is_some()));
        }
    }


    #[test]
    fn mongolian_reflow_preserves_page_and_typewriter_progress_across_breaks() {
        let source = "ᠮᠣᠩᠭᠣᠯ\nᠰᠠᠷᠠ\n中文\nᠨᠠᠷᠠ";
        let pages = |n| dialogue_pages_for_layout(source, MONGOLIAN_DIALOGUE_COLUMN_HEIGHT, n);
        let mut reveal = TextReveal { pages: pages(2), ..default() };
        assert!(reveal.next_page());
        reveal.visible = 1;
        reveal.reflow_mongolian_pages(pages(4));
        assert_eq!(reveal.page, 0);
        assert_eq!(reveal.source.chars().take(reveal.visible).collect::<String>(), "ᠮᠣᠩᠭᠣᠯ\nᠰᠠᠷᠠ\n中");
        reveal.reflow_mongolian_pages(pages(1));
        assert_eq!((reveal.page, reveal.visible), (2, 1));
        assert_eq!(reveal.source, "中文");
        reveal.visible = reveal.total();
        reveal.reflow_mongolian_pages(pages(3));
        assert!(reveal.complete() && reveal.next_page());
        assert_eq!(reveal.source, "ᠨᠠᠷᠠ");
    }

    #[test]
    fn dialogue_cjk_paging_and_mixed_script_reveal_keep_complete_text() {
        let source = "（我应该怎么回答他呢？）".repeat(15);
        let pages = mongolian_dialogue_pages(&source);
        assert!(pages.len() > 1);
        assert_eq!(pages.concat().replace('\n', ""), source);
        for page in pages { assert!(mongolian_dialogue_columns(&page).len() <= mongolian_body_capacity(None)); }
        let source = "ᠰᠠᠷᠠ 中文 \u{e277}\u{e24d}";
        for count in 1..=source.chars().count() {
            let visible = source.chars().take(count).collect::<String>();
            let columns = mongolian_dialogue_columns(&visible);
            assert_eq!(columns.iter().map(|column| column.source.as_str()).collect::<String>().trim(), visible.trim());
        }
        let native = "ᠲᠡᠷᠡᠬᠡᠨ ᠬᠤᠷᠤᠮ ᠪᠠᠷᠠᠭᠤᠨ ᠵᠦᠭ";
        let old = mongolian_columns_by_width_for_font(native, 27.,
            mongolian_column_usable_height(MONGOLIAN_DIALOGUE_COLUMN_HEIGHT), MONGOLIAN_CHARS_PER_COLUMN, MONGOLIAN_WHITE_FONT_BYTES());
        assert_eq!(mongolian_dialogue_columns(native), old.into_iter().map(|source| DialogueColumn { source, cjk:false }).collect::<Vec<_>>());
    }

    #[test]
    fn dialogue_fallback_replaces_textures_without_stale_assets() {
        let mut world = World::new();
        let root = world.spawn_empty().id();
        let mut images = Assets::<Image>::default();
        let mut state = MongolianRasterState::default();
        for source in ["ᠰᠠᠷᠠ", "ᠰᠠᠷᠠ 中文 ᠰᠠᠷᠠ", "中文", "ᠰᠠᠷᠠ", ""] {
            let mut queue = bevy::ecs::world::CommandQueue::default();
            let mut commands = Commands::new(&mut queue, &world);
            rebuild_seamless_mongolian_dialogue(&mut commands, root, source, Handle::default(), Color::WHITE, MONGOLIAN_DIALOGUE_COLUMN_HEIGHT, &mut images, &mut state);
            queue.apply(&mut world);
            let expected = mongolian_dialogue_columns(source).iter().filter(|c| !c.cjk).count();
            assert_eq!(images.len(), expected);
            assert_eq!(state.images.len(), expected);
            let text: String = world.query::<&Text>().iter(&world).map(|t| t.0.as_str()).collect();
            assert_eq!(text.trim(), if source.contains("中文") { "中文" } else { "" });
        }
    }

    #[test]
    fn bird_call_qa_exports_real_played_checkpoint_when_requested() {
        let Ok(path) = std::env::var("MN_ADV_DIALOGUE_QA_DIR") else { return; };
        let library = GameLibrary::default();
        let mut session = Session::new(Locale::Mongolian, "Stage1");
        let mut found = 0;
        for _ in 0..1000 {
            session.wait_remaining = 0.;
            session.advance(&library);
            assert!(!session.finished && session.choices.is_empty());
            if session.text.starts_with("ᠨᠡᠷᠡᠨ ᠄ ᠪᠢᠳᠡᠨ") || session.text.starts_with("ᠪᠢ ᠰᠡᠳᠬᠢᠯ") {
                std::fs::write(std::path::Path::new(&path).join(format!("bird-call-{found}.json")),
                    serde_json::to_vec_pretty(&session).unwrap()).unwrap();
                found += 1;
                if found == 2 { return; }
            }
        }
        panic!("Did not reach both authored bird-call lines");
    }

    #[test]
    fn long_mongolian_dialogue_is_paginated_without_losing_text() {
        let library = GameLibrary::default();
        let script = library.script(Locale::Mongolian, "Stage1").unwrap();
        let source = script
            .lines
            .iter()
            .filter_map(|line| match line {
                mn_adv_script::Line::Text { text, .. }
                    if text.chars().any(|character| {
                        ('\u{1800}'..='\u{18af}').contains(&character)
                            || ('\u{e000}'..='\u{f8ff}').contains(&character)
                    }) =>
                {
                    Some(text)
                }
                _ => None,
            })
            .max_by_key(|text| text.chars().count())
            .unwrap();
        // Keep the test tied to real imported glyphs while guaranteeing a
        // multi-page sample even when a revised translation is more concise.
        let source = format!("{source} {source} {source}");
        let pages = mongolian_dialogue_pages(&source);
        assert!(
            pages.len() > 1,
            "the longest imported line must exercise paging"
        );
        for page in &pages {
            let columns = mongolian_columns_by_width_for_font(
                page,
                27.0,
                MONGOLIAN_COLUMN_HEIGHT - 5.34,
                MONGOLIAN_CHARS_PER_COLUMN,
                MONGOLIAN_DIALOGUE_FONT_BYTES(),
            );
            assert!(
                columns.len() <= mongolian_body_capacity(None),
                "page contains {} columns",
                columns.len()
            );
        }
        let compact = |text: &str| {
            text.chars()
                .filter(|character| !character.is_whitespace())
                .collect::<String>()
        };
        assert_eq!(compact(&pages.join("")), compact(&source));
    }

    #[test]
    fn imported_mongolian_tips_never_split_a_word_between_columns() {
        let library = GameLibrary::default();
        for tip in library.tips(Locale::Mongolian) {
            for (source, font_size, height, fallback) in [
                (&tip.title, 25.0, 165.0 - 5.34, 18),
                (&tip.body, 19.0, 400.0 - 5.34, 22),
            ] {
                let source_words = source.split_whitespace().collect::<Vec<_>>();
                let rendered = mongolian_columns_by_width_for_font(
                    source,
                    font_size,
                    height,
                    fallback,
                    MONGOLIAN_TIPS_FONT_BYTES(),
                )
                .join(" ");
                let rendered_words = rendered.split_whitespace().collect::<Vec<_>>();
                assert_eq!(
                    rendered_words, source_words,
                    "Tips/{} split a word between vertical columns",
                    tip.id
                );
            }
        }
    }

    #[test]
    fn chapter_catalog_matches_unity_product_configuration() {
        assert_eq!(
            CHAPTER_PRODUCTS
                .iter()
                .map(|product| (product.product_id, product.script, product.price))
                .collect::<Vec<_>>(),
            vec![("full_unlock", "Stage1", "¥480")]
        );
        assert_eq!(
            chapter_display_price(Locale::Chinese, CHAPTER_PRODUCTS[0]),
            "￥480"
        );
    }

    #[test]
    fn story_paywall_modal_exposes_purchase_restore_and_dismiss_actions() {
        for locale in [Locale::Chinese, Locale::Mongolian] {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
                .init_asset::<Font>()
                .init_asset::<Image>();
            let assets = app.world().resource::<AssetServer>().clone();
            spawn_paywall_modal(
                &mut app.world_mut().commands(),
                &assets,
                locale,
                "full_unlock",
                true,
                Some("$4.99"),
                true,
            );
            app.update();
            let actions: Vec<_> = app
                .world_mut()
                .query::<&UiAction>()
                .iter(app.world())
                .copied()
                .collect();
            let texts: Vec<_> = app
                .world_mut()
                .query::<&Text>()
                .iter(app.world())
                .map(|t| t.0.clone())
                .collect();
            assert!(
                actions.iter().any(|a| matches!(a, UiAction::PurchaseProduct("full_unlock"))),
                "missing PurchaseProduct in {locale:?}"
            );
            assert!(
                actions.iter().any(|a| matches!(a, UiAction::RestorePurchases)),
                "missing RestorePurchases in {locale:?}"
            );
            assert!(
                actions.iter().any(|a| matches!(a, UiAction::DismissPaywall)),
                "missing DismissPaywall in {locale:?}"
            );
            assert!(texts.iter().any(|t| t == "$4.99"), "missing price in {locale:?}");
            if locale == Locale::Chinese {
                assert!(texts.iter().any(|t| t.contains("试玩进度已自动保存")));
            }
        }
    }

    #[test]
    fn gameplay_printer_matches_unity_reference_layout() {
        assert_eq!(312.0 * UNITY_UI_SCALE, 208.0);
        assert!((110.0 * UNITY_UI_SCALE - 73.333_336).abs() < 0.001);
        assert_eq!(
            GAME_CONTROL_ACTIONS
                .iter()
                .map(|spec| spec.normal)
                .collect::<Vec<_>>(),
            vec![
                "assets/ui/AA1.png",
                "assets/ui/AA2.png",
                "assets/ui/AA3.png",
                "assets/ui/AA4.png",
                "assets/ui/AA8.png",
                "assets/ui/AA7.png",
                "assets/ui/AA6.png",
                "assets/ui/AA5.png",
                "assets/ui/AA9.png",
                "assets/ui/AA10.png",
            ]
        );
        assert_eq!(
            GAME_CONTROL_ACTIONS
                .iter()
                .map(|spec| spec.width)
                .sum::<f32>(),
            1058.0
        );
        assert_eq!(GAME_CONTROL_ACTIONS[0].normal, "assets/ui/AA1.png");
        assert_eq!(GAME_CONTROL_ACTIONS[9].hover, "assets/ui/AB10.png");
        assert!((62.833_27 * UNITY_UI_SCALE - 41.888_847).abs() < 0.001);
        assert!((11.0 * UNITY_UI_SCALE - 7.333_333_5).abs() < 0.001);
        assert!((801.333_3 * UNITY_UI_SCALE - 534.222_2).abs() < 0.001);
        assert!((326.5 * UNITY_UI_SCALE - 217.666_67).abs() < 0.001);
        assert!((47.0 * UNITY_UI_SCALE - 31.333_334).abs() < 0.001);
    }

    #[test]
    fn invisible_click_surfaces_never_tint_the_scene() {
        for interaction in [
            Interaction::None,
            Interaction::Hovered,
            Interaction::Pressed,
        ] {
            assert_eq!(
                button_background_color(
                    interaction,
                    false,
                    false,
                    true,
                    Color::srgba(0.08, 0.28, 0.58, 0.94),
                ),
                Color::NONE
            );
        }
    }

    #[test]
    fn image_buttons_darken_only_while_pressed() {
        let mut app = App::new();
        app.add_systems(Update, pressed_image_button_visuals);
        let resting = Color::srgba(0.72, 0.72, 0.68, 0.5);
        let entity = app
            .world_mut()
            .spawn((
                Button,
                Interaction::Pressed,
                ImageNode {
                    color: resting,
                    ..default()
                },
            ))
            .id();

        app.update();
        let pressed = app
            .world()
            .get::<ImageNode>(entity)
            .unwrap()
            .color
            .to_srgba();
        assert!(pressed.red < 0.72);
        assert!(pressed.green < 0.72);
        assert!(pressed.blue < 0.68);
        assert!((pressed.alpha - 0.5).abs() < 0.000_01);
        assert!(app.world().get::<PressedImageTint>(entity).is_some());

        app.world_mut()
            .entity_mut(entity)
            .insert(Interaction::Hovered);
        app.update();
        assert_eq!(app.world().get::<ImageNode>(entity).unwrap().color, resting);
        assert!(app.world().get::<PressedImageTint>(entity).is_none());
    }

    #[test]
    fn japanese_nameplate_fits_both_ruby_and_name_without_stretching_corners() {
        assert_eq!(JAPANESE_NAMEPLATE_HEIGHT, 86.0);
        if let bevy::ui::widget::NodeImageMode::Sliced(slicer) = speaker_frame_mode(JAPANESE_NAMEPLATE_HEIGHT) {
            assert_eq!(slicer.border.min_inset.y, 54.0);
            assert_eq!(slicer.border.max_inset.y, 54.0);
            assert!((slicer.max_corner_scale * 110.0 - JAPANESE_NAMEPLATE_HEIGHT * UNITY_UI_SCALE).abs() < 0.001);
        } else { panic!("nameplate must preserve corner aspect"); }
        assert_eq!(speaker_panel_width(Locale::Japanese, "福晋（フジン）", 2), 230.0);
        assert_eq!(speaker_panel_width(Locale::Japanese, "河原操子（かわはらみさこ）", 2), 248.6);
        assert_eq!(speaker_panel_width(Locale::Chinese, "福晋", 2), 446.0);
        for index in 0..4 {
            for name in ["福晋（フジン）", "烏古廷（ウグティン）", "河原操子（かわはらみさこ）", "ナラ", "ジャクチドスチン"] {
                let width = speaker_panel_width(Locale::Japanese, name, index);
                assert!((230.0..=446.0).contains(&width));
            }
        }
    }

    #[test]
    fn japanese_furigana_uses_reviewed_readings_without_changing_other_locales() {
        assert_eq!(japanese_name_ruby(Locale::Japanese, "河原操子（かわはら　みさこ）"), ("河原操子", Some("かわはらみさこ".into())));
        assert_eq!(japanese_name_ruby(Locale::Japanese, "烏古廷（ウグティン）"), ("烏古廷", Some("ウグティン".into())));
        assert_eq!(japanese_name_ruby(Locale::Japanese, "于潔清（ ユジエチン）"), ("于潔清", Some("ユジエチン".into())));
        for locale in [Locale::Chinese, Locale::TraditionalChinese, Locale::Mongolian, Locale::MongolianCyrillic] {
            assert_eq!(japanese_name_ruby(locale, "姓名（说明）"), ("姓名（说明）", None));
        }
        for name in ["ナラ", "サラ", "校長", "阿土", "名前（補足）", "名前（かな", "甲（こう）・乙（おつ）"] {
            assert_eq!(japanese_name_ruby(Locale::Japanese, name), (name, None));
        }
    }

    #[test]
    #[cfg(not(feature = "demo"))]
    fn web_chapter_three_checkpoint_roundtrips_long_playthrough() {
        let lib = GameLibrary::default();
        let mut s = Session::new(Locale::Chinese, "Stage1");
        let mut history = RollbackHistory::default();
        let mut visits = std::collections::HashMap::new();
        for _ in 0..5000 {
            s.wait_remaining = 0.0;
            push_rollback_snapshot(&mut history, &s);
            if s.choices.is_empty() {
                s.advance(&lib);
            } else {
                let n = visits.entry((s.script_name.clone(), s.ip)).or_insert(0usize);
                let index = *n % s.choices.len();
                *n += 1;
                s.choose(index, &lib);
            }
            if s.pending_save {
                let slot = session_with_rollback(&s, &history);
                let old = serde_json::to_string_pretty(&slot).unwrap();
                let raw = crate::save::encode_web_slot(slot.clone()).unwrap();
                println!("chapter checkpoint: {} -> {} UTF16 units", old.encode_utf16().count(), raw.encode_utf16().count());
                assert!(raw.encode_utf16().count() < 125_000);
                let read = crate::save::decode_web_slot(&raw).unwrap();
                // HashSet has no stable serialization order.
                assert_eq!(read.unlocked, slot.unlocked);
                assert_eq!(read.script_name, slot.script_name);
                assert_eq!(read.ip, slot.ip);
                assert_eq!(read.saved_rollback.len(), slot.saved_rollback.len());
                for (a, b) in read.saved_rollback.iter().zip(&slot.saved_rollback) {
                    assert_eq!(a.state.ip, b.state.ip);
                    assert_eq!(a.state.unlocked, b.state.unlocked);
                    assert_eq!(a.state.text, b.state.text);
                    assert_eq!(a.history_len, b.history_len);
                    assert_eq!(a.shared_history, b.shared_history);
                    assert_eq!(a.state.history.len(), b.state.history.len());
                }
                assert_eq!(slot.saved_rollback.len(), SAVED_ROLLBACK_CAPACITY);
                if let Some(dir) = std::env::var_os("MN_ADV_QA_SAVE_FIXTURE") {
                    let root = std::path::PathBuf::from(dir);
                    std::fs::write(root.join("legacy.json"), old).unwrap();
                    std::fs::write(root.join("compact.json"), raw).unwrap();
                }
                return;
            }
            if s.finished { break; }
        }
        panic!("did not reach the chapter checkpoint");
    }

    #[test]
    fn saved_rollback_roundtrip_restores_branch_state_and_bounded_timeline() {
        let library = GameLibrary::default();
        let mut current = Session::new(Locale::Japanese, "Stage1");
        let mut history = RollbackHistory::default();
        for index in 0..80 {
            current.ip = index;
            current.text = format!("line {index}");
            current.bgm = Some("荒城の月".into());
            current.history.push(crate::model::HistoryLine { speaker: None, text: current.text.clone() });
            push_rollback_snapshot(&mut history, &current);
        }
        current.ip = 81;
        let packed = session_with_rollback(&current, &history);
        assert_eq!(packed.saved_rollback.len(), SAVED_ROLLBACK_CAPACITY);
        assert!(packed.saved_rollback.iter().all(|s| s.state.saved_rollback.is_empty() && s.state.history.is_empty()));
        let json = serde_json::to_string(&packed).unwrap();
        let mut loaded: Session = serde_json::from_str(&json).unwrap();
        let mut restored = RollbackHistory::default();
        restore_saved_rollback(&mut restored, &mut loaded, Locale::Japanese, &library);
        assert!(loaded.saved_rollback.is_empty());
        assert_eq!(restored.snapshots.front().unwrap().ip, 16);
        let previous = restored.snapshots.pop_back().unwrap();
        assert_eq!(previous.history.len(), 80);
        loaded.bgm = None;
        restore_rollback_session(&mut loaded, previous, &library);
        assert_eq!(loaded.ip, 79);
        assert_eq!(loaded.text, "line 79");
        assert_eq!(loaded.pending_bgm.as_deref(), library.audio("荒城の月"));
        assert!(!loaded.pending_save);
        // Old saves remain readable, but contain no recoverable prior states.
        let mut legacy: Session = serde_json::from_str(&serde_json::to_string(&current).unwrap()).unwrap();
        restore_saved_rollback(&mut restored, &mut legacy, Locale::Japanese, &library);
        assert!(restored.snapshots.is_empty());
    }

    #[test]
    fn rollback_save_preserves_backlog_when_current_backlog_was_trimmed() {
        let library = GameLibrary::default();
        let mut current = Session::default();
        current.history.push(crate::model::HistoryLine { speaker: None, text: "old".into() });
        let mut history = RollbackHistory::default();
        push_rollback_snapshot(&mut history, &current);
        current.history[0].text = "new after trim".into();
        let mut saved = session_with_rollback(&current, &history);
        assert!(!saved.saved_rollback[0].shared_history);
        restore_saved_rollback(&mut history, &mut saved, Locale::Chinese, &library);
        assert_eq!(history.snapshots[0].history[0].text, "old");
    }

    #[test]
    fn rollback_history_matches_unity_capacity_and_keeps_latest_states() {
        let mut history = RollbackHistory::default();
        for index in 0..(ROLLBACK_CAPACITY + 2) {
            let mut session = Session::new(Locale::Chinese, "Stage1");
            session.ip = index;
            push_rollback_snapshot(&mut history, &session);
        }
        assert_eq!(history.snapshots.len(), ROLLBACK_CAPACITY);
        assert_eq!(history.snapshots.front().unwrap().ip, 2);
        assert_eq!(history.snapshots.back().unwrap().ip, ROLLBACK_CAPACITY + 1);
        assert!((184.0 * UNITY_UI_SCALE - 122.666_67).abs() < 0.001);

        let mut targeted = RollbackHistory::default();
        for history_len in [1, 2, 2, 3] {
            let mut session = Session::new(Locale::Chinese, "Stage1");
            session.history = (0..history_len)
                .map(|index| crate::model::HistoryLine {
                    speaker: None,
                    text: index.to_string(),
                })
                .collect();
            push_rollback_snapshot(&mut targeted, &session);
        }
        assert_eq!(rollback_snapshot_position(&targeted, 2), Some(2));
        assert_eq!(rollback_snapshot_position(&targeted, 4), None);
    }


    #[test]
    fn language_switch_keeps_all_ui_and_dialogue_fonts_resident() {
        for locale in [Locale::Chinese, Locale::TraditionalChinese, Locale::Japanese,
            Locale::Mongolian, Locale::MongolianCyrillic] {
            assert!(LOCALE_FONT_PATHS.contains(&ui_font(locale)));
            assert!(LOCALE_FONT_PATHS.contains(&dialogue_font(locale)));
        }
        assert!(LOCALE_FONT_PATHS.contains(&MONGOLIAN_TIPS_FONT));
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Font>()
            .add_systems(Startup, retain_locale_fonts);
        app.update();
        let handles = &app.world().resource::<ResidentLocaleFonts>()._handles;
        assert_eq!(handles.len(), LOCALE_FONT_PATHS.len());
        assert!(handles.iter().all(|handle| matches!(handle, Handle::Strong(_))));
    }

    #[test]
    fn mongolian_settings_keep_native_labels_and_horizontal_values_without_chinese_hints() {
        for fullscreen in [false, true] {
            for tab in [SettingsTab::Basic, SettingsTab::Text, SettingsTab::Sound] {
                let mut app = App::new();
                app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
                    .init_asset::<Font>().init_asset::<Image>();
                let assets = app.world().resource::<AssetServer>().clone();
                let session = Session::new(Locale::Mongolian, "Stage1");
                let prefs = Preferences { text_speed: 120., auto_delay: 2.2, master_volume: 1., bgm_volume: 0.65, sfx_volume: 0.35, fullscreen, ..Preferences::default() };
                spawn_title_settings(&mut app.world_mut().commands(), &assets, &session, &prefs, tab);
                app.world_mut().flush();
                let world = app.world_mut();
                assert!(world.query::<&Text>().iter(world).all(|t| !t.0.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c))));
                let values: &[&str] = match tab { SettingsTab::Basic => &[], SettingsTab::Text => &["120", "2.2"], SettingsTab::Sound => &["100%", "65%", "35%"], SettingsTab::Controller => &[] };
                for value in values {
                    assert_eq!(world.query::<(&Text,&TextFont,Option<&UiTransform>)>().iter(world).filter(|(t,f,_)| t.0==*value && f.font_size==24.).map(|(_,_,transform)| {assert_eq!(transform.copied().unwrap_or(UiTransform::IDENTITY).rotation,Rot2::degrees(0.));}).count(),1);
                }
                let actions: Vec<_> = world.query::<&UiAction>().iter(world).copied().collect();
                for target in [SettingsTab::Basic, SettingsTab::Text, SettingsTab::Sound] { assert!(actions.iter().any(|a| matches!(a, UiAction::SettingsTab(t) if *t==target))); }
                assert_eq!(actions.iter().filter(|a| matches!(a,UiAction::CloseModal)).count(),1);
                match tab {
                    SettingsTab::Basic => {assert!(actions.iter().any(|a| matches!(a, UiAction::ChangeLocale))); assert!(actions.iter().any(|a| matches!(a, UiAction::SetFullscreen(false)))); assert!(actions.iter().any(|a| matches!(a, UiAction::SetFullscreen(true))));}
                    SettingsTab::Text => for d in [-1,1] {assert!(actions.iter().any(|a| matches!(a, UiAction::TextSpeed(v) if *v==d)));assert!(actions.iter().any(|a| matches!(a, UiAction::AutoDelay(v) if *v==d)));},
                    SettingsTab::Sound => for d in [-1,1] {assert!(actions.iter().any(|a| matches!(a, UiAction::MasterVolume(v) if *v==d)));assert!(actions.iter().any(|a| matches!(a, UiAction::BgmVolume(v) if *v==d)));assert!(actions.iter().any(|a| matches!(a, UiAction::SfxVolume(v) if *v==d)));},
                    SettingsTab::Controller => {}
                }
            }
        }
    }

    #[test]
    fn mongolian_pause_labels_are_native_vertical_and_keep_controller_order() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Font>().init_asset::<Image>();
        let assets = app.world().resource::<AssetServer>().clone();
        spawn_pause(&mut app.world_mut().commands(), &assets, Locale::Mongolian);
        app.world_mut().flush();
        let world = app.world_mut();
        let actions: Vec<_> = world.query::<&UiAction>().iter(world).copied().collect();
        assert_eq!(format!("{actions:?}"), format!("{:?}", PAUSE_ACTIONS.map(|(_, action)| action)));
        let nodes: Vec<_> = world.query_filtered::<&Node, With<Button>>().iter(world).collect();
        assert_eq!(nodes.len(), 6);
        for (i, node) in nodes.iter().enumerate() {
            assert_eq!((node.width, node.height), (px(84.), px(240.)));
            assert_eq!((node.left, node.top), (px(50. + i as f32 * 104.), px(40.)));
        }
        assert!(world.query_filtered::<Option<&ImageNode>, With<ModalRoot>>().iter(world).all(|image| image.is_none()));
        let face = ttf_parser::Face::parse(MONGOLIAN_UI_FONT_BYTES(), 0).unwrap();
        for label in [MN_UI_SAVE, MN_UI_LOAD, MN_UI_TIPS, MN_UI_LOG, MN_UI_TO_TITLE,
                      MN_UI_SLOT, MN_UI_SAVED, MN_UI_EMPTY] {
            for c in label.chars().filter(|c| !c.is_whitespace()) {
                assert!(face.glyph_index(c).is_some(), "missing Mongolian menu glyph {c}");
            }
        }
    }

    #[test]
    fn mongolian_save_pages_reach_all_manual_and_quick_slots_with_horizontal_numbers() {
        let store = SaveStore { root: Some(std::env::temp_dir().join(format!(
            "mn_adv-nonexistent-menu-test-{}", std::process::id()))) };
        assert!(!store.directory().exists(), "fixture must not read player saves");
        for mode in [SaveLoadMode::Save, SaveLoadMode::Load, SaveLoadMode::QuickLoad] {
            let count = if mode == SaveLoadMode::QuickLoad { QUICK_SAVE_SLOT_COUNT } else { SAVELOAD_SLOT_COUNT };
            let mut reached = Vec::new();
            for page in 0..count.div_ceil(9) {
                let mut app = App::new();
                app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
                    .init_asset::<Font>().init_asset::<Image>();
                let assets = app.world().resource::<AssetServer>().clone();
                spawn_slots(&mut app.world_mut().commands(), &assets, mode, page, &store, Locale::Mongolian);
                app.world_mut().flush();
                let world = app.world_mut();
                let actions: Vec<_> = world.query::<&UiAction>().iter(world).copied().collect();
                let mut slots = Vec::new();
                for action in &actions {
                    match (mode, action) {
                        (SaveLoadMode::Save, UiAction::Save(i)) |
                        (SaveLoadMode::Load, UiAction::Load(i)) |
                        (SaveLoadMode::QuickLoad, UiAction::QuickLoadSlot(i)) => slots.push(*i),
                        _ => (),
                    }
                }
                assert_eq!(slots, ((page * 9 + 1)..=(page * 9 + 9).min(count)).collect::<Vec<_>>());
                reached.extend(slots.iter().copied());
                assert_eq!(actions.iter().filter(|a| matches!(a, UiAction::SaveLoadPage(m, p) if *m == mode && *p == page + 1)).count(),
                    usize::from(page + 1 < count.div_ceil(9)));
                assert_eq!(actions.iter().filter(|a| matches!(a, UiAction::SaveLoadPage(m, p) if *m == mode && page > 0 && *p == page - 1)).count(),
                    usize::from(page > 0));
                for (text, transform) in world.query::<(&Text, Option<&UiTransform>)>().iter(world) {
                    assert!(!text.0.chars().any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)));
                    if text.0.chars().any(|c| c.is_ascii_digit()) {
                        assert_eq!(transform.copied().unwrap_or(UiTransform::IDENTITY).rotation, Rot2::degrees(0.0));
                    }
                }
                assert_eq!(world.query_filtered::<&Button, With<mongolian_saves::SaveCard>>().iter(world).count(), slots.len());
                assert_eq!(actions.iter().filter(|a| matches!(a, UiAction::CloseModal)).count(), 1);
            }
            assert_eq!(reached, (1..=count).collect::<Vec<_>>());
        }
    }

    #[test]
    fn mongolian_slot_saved_and_empty_labels_use_vertical_native_ink() {
        for saved in [false, true] {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
                .init_asset::<Font>().init_asset::<Image>();
            let assets = app.world().resource::<AssetServer>().clone();
            app.world_mut().commands().spawn(Node::default()).with_children(|p| {
                let snapshot = Session::new(Locale::Mongolian, "Stage1");
                mongolian_saves::card(p, &assets, 99, saved.then_some(&snapshot), SaveLoadMode::Save, UiAction::Save(99), 0., 0.);
            });
            app.world_mut().flush();
            let world = app.world_mut();
            let native: String = world.query::<(&Text, &UiTransform)>().iter(world)
                .filter(|(text, _)| text.0.chars().any(|c| ('\u{1820}'..='\u{18af}').contains(&c)))
                .map(|(text, transform)| { assert_eq!(transform.rotation, Rot2::degrees(90.0)); text.0.clone() }).collect();
            assert!(native.contains(if saved { MN_UI_SAVED } else { MN_UI_EMPTY }));
            let numbers: Vec<_> = world.query::<(&Text, Option<&UiTransform>)>().iter(world)
                .filter(|(text, _)| text.0 == "99").collect();
            assert_eq!(numbers.len(), 1);
            assert_eq!(numbers[0].1.copied().unwrap_or(UiTransform::IDENTITY).rotation, Rot2::degrees(0.0));
        }
    }

    #[test]
    fn mongolian_regular_notices_use_vertical_fading_text_that_fits_columns() {
        for label in [MN_UI_SAVED, "ᠠᠴᠢᠶᠠᠯᠠᠭᠳᠠᠪᠠ"] {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
                .init_asset::<Font>().init_asset::<Image>();
            let assets = app.world().resource::<AssetServer>().clone();
            spawn_toast(&mut app.world_mut().commands(), &assets, Locale::Mongolian,
                ToastRequest { text: label.into(), appearance: ToastAppearance::Info,
                    duration: 2.0, font_override: None, mongolian_entry_numbers: None });
            app.world_mut().flush();
            let world = app.world_mut();
            assert_eq!(world.query::<&ToastRoot>().iter(world).count(), 1);
            let text: Vec<_> = world.query_filtered::<(&Text, &TextFont, &UiTransform, &TextColor), With<ToastText>>().iter(world).collect();
            assert!(!text.is_empty());
            for (text, font, transform, color) in text {
                assert_eq!(transform.rotation, Rot2::degrees(90.0));
                assert_eq!(color.0.alpha(), 0.0);
                let ink = mongolian_text_ink_metrics(&text.0, font.font_size, MONGOLIAN_UI_FONT_BYTES()).unwrap();
                assert!(ink.ink_max_px <= mongolian_column_usable_height(154.0) + 0.01);
            }
        }
    }

    #[test]
    fn chinese_and_japanese_basic_settings_align_labels_and_keep_live2d_menu_inside_frame() {
        for (locale, desktop) in [
            (Locale::Chinese, true), (Locale::Chinese, false),
            (Locale::Japanese, true), (Locale::Japanese, false),
        ] {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
                .init_asset::<Font>().init_asset::<Image>();
            let assets = app.world().resource::<AssetServer>().clone();
            let prefs = Preferences { locale, ..default() };
            spawn_standard_settings_with_display_options(&mut app.world_mut().commands(),
                &assets, prefs.locale, &prefs, SettingsTab::Basic, desktop);
            app.world_mut().flush();
            let world = app.world_mut();
            let panel = world.query_filtered::<Entity, With<SettingsContentStage>>().single(world).unwrap();
            assert_eq!(world.get::<ImageNode>(panel).unwrap().image, assets.load::<Image>("assets/ui/A29-1.png"));
            let labels = assets.load::<Image>(if locale == Locale::Japanese { BASIC_SETTINGS_LABELS_JA } else { BASIC_SETTINGS_LABELS_CN });
            let live = assets.load::<Image>(if locale == Locale::Japanese { LIVE2D_LABEL_JA } else { LIVE2D_LABEL_CN });
            let centers: Vec<_> = world.query::<(&ImageNode, &Node)>().iter(world)
                .filter(|(image, _)| image.image == labels || image.image == live)
                .map(|(_, node)| {
                    let (Val::Px(x), Val::Px(w)) = (node.left, node.width) else { panic!() };
                    assert!((x + w / 2. - 648. * UNITY_UI_SCALE).abs() < 0.01);
                    let (Val::Px(y), Val::Px(h)) = (node.top, node.height) else { panic!() };
                    y + h / 2.
                }).collect();
            assert_eq!(centers.len(), if desktop { 5 } else { 2 });
            let mut bottom = None;
            for (action, node) in world.query::<(&UiAction, &Node)>().iter(world) {
                if let UiAction::ToggleSettingsDropdown(field) = action {
                    let (Val::Px(y), Val::Px(h)) = (node.top, node.height) else { panic!() };
                    assert!(centers.iter().any(|c| (c - (y + h / 2.)).abs() < 0.01));
                    if *field == SettingsDropdown::Live2d { bottom = Some(y + h); }
                }
            }
            if desktop == crate::build_mode::desktop_display_settings_enabled() {
                spawn_settings_dropdown(&mut world.commands(), panel, &assets, prefs.locale, &prefs, SettingsDropdown::Live2d);
                world.flush();
                let menu = world.query_filtered::<&Node, With<SettingsDropdownRoot>>().single(world).unwrap();
                let (Val::Px(y), Val::Px(h)) = (menu.top, menu.height) else { panic!() };
                assert!((y - bottom.unwrap()).abs() < 0.01);
                assert!(y + h < 870. * UNITY_UI_SCALE);
            }
        }
    }

    #[test]
    fn japanese_text_settings_fit_the_original_labels_on_the_shared_panel() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Font>().init_asset::<Image>();
        let assets = app.world().resource::<AssetServer>().clone();
        spawn_standard_settings(&mut app.world_mut().commands(), &assets,
            Locale::Japanese, &Preferences::default(), SettingsTab::Text);
        app.world_mut().flush();
        let world = app.world_mut();
        let panel = world.query_filtered::<&ImageNode, With<SettingsContentStage>>().single(world).unwrap();
        assert_eq!(panel.image, assets.load::<Image>("assets/ui/A29-1.png"));
        let labels = assets.load::<Image>(TEXT_SETTINGS_LABELS_JA);
        let mut rows = [false; 4];
        for (image, node) in world.query::<(&ImageNode, &Node)>().iter(world) {
            if image.image != labels { continue; }
            let cell = image.rect.unwrap();
            let (Val::Px(x), Val::Px(y), Val::Px(w), Val::Px(h)) =
                (node.left, node.top, node.width, node.height) else { panic!() };
            let row = TEXT_SETTINGS_ROW_TOPS.iter().position(|top|
                (y + h / 2. - (top + 25.) * UNITY_UI_SCALE).abs() < 0.01).unwrap();
            assert!(!rows[row]);
            rows[row] = true;
            assert!((x + w / 2. - 648. * UNITY_UI_SCALE).abs() < 0.01);
            assert!(w <= 360. * UNITY_UI_SCALE);
            assert!((w / h - cell.width() / cell.height()).abs() < 0.001);
            assert_eq!(w < cell.width() * UNITY_UI_SCALE, row == 2);
        }
        assert!(rows.into_iter().all(|present| present));
    }

    #[test]
    fn chinese_text_settings_place_four_independent_labels_only_on_the_chinese_tab() {
        for locale in [Locale::Chinese, Locale::TraditionalChinese, Locale::Japanese] {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
                .init_asset::<Font>().init_asset::<Image>();
            let assets = app.world().resource::<AssetServer>().clone();
            spawn_standard_settings(&mut app.world_mut().commands(), &assets,
                locale, &Preferences::default(), SettingsTab::Text);
            app.world_mut().flush();
            let world = app.world_mut();
            let labels = assets.load::<Image>(TEXT_SETTINGS_LABELS_CN);
            let rows: Vec<_> = world.query::<(&ImageNode, &Node)>().iter(world)
                .filter(|(image, _)| image.image == labels)
                .map(|(image, node)| (image.rect, node.top)).collect();
            if locale != Locale::Chinese {
                assert!(rows.is_empty());
                continue;
            }
            assert_eq!(rows.len(), 4);
            for (index, top) in TEXT_SETTINGS_ROW_TOPS.into_iter().enumerate() {
                let y = index as f32 * 50.;
                assert!(rows.contains(&(Some(Rect::new(0., y, 360., y + 50.)), px(top * UNITY_UI_SCALE))));
            }
        }
    }

    #[test]
    fn japanese_sound_settings_show_three_label_cells_and_one_voice_label() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Font>().init_asset::<Image>();
        let assets = app.world().resource::<AssetServer>().clone();
        spawn_standard_settings(&mut app.world_mut().commands(), &assets,
            Locale::Japanese, &Preferences::default(), SettingsTab::Sound);
        app.world_mut().flush();
        let world = app.world_mut();
        let panel = world.query_filtered::<&ImageNode, With<SettingsContentStage>>().single(world).unwrap();
        assert_eq!(panel.image, assets.load::<Image>("assets/ui/A29-1.png"));
        let source = assets.load::<Image>(SOUND_SETTINGS_LABELS_JA);
        let rows: Vec<_> = world.query::<(&ImageNode, &Node)>().iter(world)
            .filter(|(image, _)| image.image == source)
            .map(|(image, node)| (image.rect.unwrap(), node.top)).collect();
        assert_eq!(rows.len(), 3);
        for (y, top) in [344., 459., 578.].into_iter().zip(SOUND_SETTINGS_ROW_TOPS) {
            assert!(rows.contains(&(Rect::new(468., y, 768., y + 50.), px(top * UNITY_UI_SCALE))));
        }
        let parents: Vec<_> = world.query::<(&Text, &ChildOf)>().iter(world)
            .filter(|(text, _)| text.0 == "ボイス音量")
            .map(|(_, parent)| parent.parent()).collect();
        assert_eq!(parents.len(), 1);
        let voice = world.get::<Node>(parents[0]).unwrap();
        assert_eq!(voice.top, px(SOUND_SETTINGS_ROW_TOPS[3] * UNITY_UI_SCALE));
        assert_eq!(voice.left, px(498. * UNITY_UI_SCALE));
    }

    #[test]
    fn settings_baked_lettering_scales_with_controls_not_the_viewport() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Font>().init_asset::<Image>();
        let assets = app.world().resource::<AssetServer>().clone();
        spawn_standard_settings(&mut app.world_mut().commands(), &assets,
            Locale::Chinese, &Preferences::default(), SettingsTab::Sound);
        app.world_mut().flush();
        let world = app.world_mut();
        assert_eq!(world.query_filtered::<&ImageNode, With<ModalRoot>>().iter(world).count(), 0);
        assert_eq!(world.query_filtered::<&ImageNode, With<SettingsContentStage>>().iter(world).count(), 1);
        let background = world.query_filtered::<&ImageNode, With<SettingsContentStage>>().single(world).unwrap();
        assert_eq!(background.image, assets.load::<Image>("assets/ui/A29-1.png"));
        let source = assets.load::<Image>(SOUND_SETTINGS_LABELS_CN);
        let voice = assets.load::<Image>("assets/ui/voice-volume-cn-r70.png");
        let labels: Vec<_> = world.query::<(&ImageNode, &Node)>().iter(world)
            .filter(|(image, _)| image.image == source || image.image == voice)
            .map(|(image, node)| (image.image == voice, image.rect.unwrap(), node.top))
            .collect();
        assert_eq!(labels.len(), 4);
        for (row, top) in SOUND_SETTINGS_ROW_TOPS.into_iter().enumerate() {
            let expected_top = px((top - if row == 3 { 7.5 } else { 0. }) * UNITY_UI_SCALE);
            assert!(labels.iter().any(|&(is_voice, cell, label_top)| {
                is_voice == (row == 3) && label_top == expected_top && cell.max.y < 690.
            }));
        }
    }

    #[test]
    fn mongolian_name_sits_left_of_shorter_body_without_moving_right_edge() {
        for viewport in [1280.0, 1440.0, 1706.0] {
            let (normal_left, normal_width) = dialogue_panel_geometry(Locale::Japanese, viewport, None);
            let (left, width) = dialogue_panel_geometry(Locale::Mongolian, viewport, None);
            let reserve = MONGOLIAN_NAME_PANEL_WIDTH + MONGOLIAN_NAME_PANEL_GAP;
            assert!((left - reserve - normal_left).abs() < 0.001);
            assert!((left + width - normal_left - normal_width).abs() < 0.001);
            assert!((normal_width - width - reserve).abs() < 0.001);
            for locale in [Locale::Chinese, Locale::TraditionalChinese, Locale::Japanese, Locale::MongolianCyrillic] {
                assert_eq!(dialogue_panel_geometry(locale, viewport, None), (normal_left, normal_width));
            }
        }
    }



    #[test]
    fn japanese_font_covers_all_localized_speaker_names() {
        let face = ttf_parser::Face::parse(game_asset_bytes!("assets/fonts/NotoSansSC-Regular.otf", "../../../examples/mongolian-wind-demo/assets/fonts/NotoSansSC-Regular.otf"), 0).unwrap();
        let library = GameLibrary::default();
        for ((locale, id), name) in &library.character_names {
            if *locale != Locale::Japanese { continue; }
            for c in name.chars().filter(|c| !c.is_whitespace()) {
                assert!(face.glyph_index(c).is_some(), "missing glyph {c} for Japanese speaker {id}");
            }
        }
    }

    #[test]
    fn mongolian_name_ink_is_centered_and_paper_matches_dialogue() {
        let mut pixels = [241,241,243,204, 38,85,155,255, 0,0,0,0];
        linearize_name_frame_alpha(&mut pixels);
        assert_eq!(pixels, [241,241,243,154, 38,85,155,255, 0,0,0,0]);
        assert_eq!(MONGOLIAN_NAME_PANEL_GAP, 4.0);
        let mut app = App::new();
        let root = app.world_mut().spawn_empty().id();
        let mut images = Assets::<Image>::default();
        let mut queue = bevy::ecs::world::CommandQueue::default();
        {
            let mut commands = Commands::new(&mut queue, app.world());
            rebuild_centered_mongolian_name(&mut commands, root, "ᠨᠠᠷᠠ", &mut images, Handle::default());
        }
        queue.apply(app.world_mut());
        let world = app.world_mut();
        let (node, image) = world.query::<(&Node, &ImageNode)>().single(world).unwrap();
        let (Val::Px(left), Val::Px(top), Val::Px(width), Val::Px(height)) =
            (node.left, node.top, node.width, node.height) else { panic!("pixel geometry expected") };
        assert!((left + width * 0.5 - MONGOLIAN_COLUMN_WIDTH * 0.5).abs() < 0.001);
        assert!((top + height * 0.5 - MONGOLIAN_SPEAKER_COLUMN_HEIGHT * 0.5).abs() < 0.001);
        assert!(images.get(&image.image).is_some());
        assert!(width > 0.0 && height > 0.0);
    }

    #[test]
    fn mongolian_nameplate_stays_single_column_for_long_and_multiline_names() {
        let single = "ᠨᠠᠷᠠ";
        let double = "ᠨᠠᠷᠠ\nᠨᠠᠷᠠ";
        assert_eq!(mongolian_name_panel_width(Some(single)), 54.0);
        assert_eq!(mongolian_name_panel_width(Some(double)), 54.0);
        assert_eq!(mongolian_name_panel_width(None), 54.0);
        for name in [single, double] {
            let width = mongolian_name_panel_width(Some(name));
            let (left, body_width) = dialogue_panel_geometry(Locale::Mongolian, 1280.0, Some(name));
            assert!((left - width - MONGOLIAN_NAME_PANEL_GAP - DIALOGUE_PANEL_SIDE_MARGIN).abs() < 0.001);
            assert!((left + body_width - DIALOGUE_PANEL_SIDE_MARGIN - DIALOGUE_PANEL_WIDTH).abs() < 0.001);
        }
    }

    #[test]
    fn every_mongolian_speaker_renders_one_fitted_name_column() {
        let library = GameLibrary::default();
        for ((locale, id), name) in &library.character_names {
            if *locale != Locale::Mongolian || !mongolian_name_uses_mongolian_font(name) { continue; }
            let mut app = App::new();
            let root = app.world_mut().spawn_empty().id();
            let mut images = Assets::<Image>::default();
            let mut queue = bevy::ecs::world::CommandQueue::default();
            rebuild_centered_mongolian_name(&mut Commands::new(&mut queue, app.world()), root,
                name, &mut images, Handle::default());
            queue.apply(app.world_mut());
            let world = app.world_mut();
            let nodes = world.query::<(&ImageNode, &Node)>().iter(world).collect::<Vec<_>>();
            assert_eq!(nodes.len(), 1, "{id}: name must not wrap into another column");
            let node = nodes[0].1;
            let (Val::Px(w), Val::Px(h), Val::Px(x), Val::Px(y)) = (node.width,node.height,node.left,node.top) else {panic!("pixel geometry")};
            assert!(w <= MONGOLIAN_COLUMN_WIDTH && h <= MONGOLIAN_SPEAKER_COLUMN_HEIGHT, "{id}: {w}x{h}");
            assert!(x >= 0. && y >= 0., "{id}: name is clipped");
        }
    }

    #[test]
    fn vertical_question_presentation_form_uses_real_question_glyph() {
        let original = "ᠪᠤᠢ ︖";
        let expected = "ᠪᠤᠢ ?";
        let bytes = MONGOLIAN_WHITE_FONT_BYTES();
        let a = mongolian_text_ink_metrics(original,27.,bytes).unwrap();
        let b = mongolian_text_ink_metrics(expected,27.,bytes).unwrap();
        assert_eq!(a.ink_length_px,b.ink_length_px);
        let (a,sa)=rasterize_mongolian_column(original,27.).unwrap();
        let (b,sb)=rasterize_mongolian_column(expected,27.).unwrap();
        assert_eq!(sa,sb);assert_eq!(a.data,b.data);
        assert!(original.ends_with('\u{fe16}'), "display fallback must not rewrite the manuscript");
    }


    #[test]
    fn inset_knots_preserve_scale_and_tile_paper_without_overlap() {
        let slices = dialogue_frame_slices();
        assert_eq!(slices.len(), 21);
        let mut area = 0.0;
        for (i, (source, destination)) in slices.iter().enumerate() {
            assert!(destination.min.x >= 17.0 && destination.max.x <= 1784.0);
            assert!(destination.min.y >= 17.0 && destination.max.y <= 295.0);
            area += destination.width() * destination.height();
            if source.width() > 1.0 {
                assert_eq!(source.size(), destination.size(), "never stretch knot or curl artwork");
            }
            for (_, other) in slices.iter().skip(i + 1) {
                let overlap = destination.intersect(*other);
                assert!(overlap.width() <= 0.0 || overlap.height() <= 0.0, "paper slices must not overlap");
            }
        }
        assert_eq!(area, (1784.0 - 17.0) * (295.0 - 17.0));
        let left = slices.iter().find(|(s, _)| *s == Rect::new(17.0, 116.0, 64.0, 196.0)).unwrap().1;
        let right = slices.iter().find(|(s, _)| *s == Rect::new(1737.0, 116.0, 1784.0, 196.0)).unwrap().1;
        assert_eq!(left.min.x, 33.0);
        assert_eq!(1801.0 - right.max.x, left.min.x);
        assert!(left.min.x > DIALOGUE_SIDE_RULES[0][0] + DIALOGUE_SIDE_RULES[0][2]);
        assert!(right.max.x < DIALOGUE_SIDE_RULES[1][0]);
    }

    #[test]
    fn frame_composition_copies_rgba_without_double_blending_paper() {
        let mut original = vec![0; 1801 * 312 * 4];
        for y in 0..312 { for x in 0..1801 {
            original[(y * 1801 + x) * 4..(y * 1801 + x) * 4 + 4]
                .copy_from_slice(&[(x % 256) as u8, (y % 256) as u8, 155, 154]);
        }}
        let composed = compose_dialogue_frame(&original);
        let pixel = |data: &[u8], x: usize, y: usize| data[(y * 1801 + x) * 4..(y * 1801 + x) * 4 + 4].to_vec();
        assert_eq!(pixel(&composed, 45, 150), pixel(&original, 29, 150));
        assert_eq!(pixel(&composed, 1740, 150), pixel(&original, 1756, 150));
        assert_eq!(pixel(&composed, 28, 150), pixel(&original, 100, 150));
        assert_eq!(pixel(&composed, 24, 150), [38, 85, 155, 255]);
        assert_eq!(pixel(&composed, 22, 113), pixel(&original, 22, 113));
        assert_eq!(pixel(&composed, 900, 150), pixel(&original, 900, 150));
        assert_eq!(pixel(&composed, 16, 150), pixel(&original, 100, 150));
        for (x, y) in [
            (0, 150), (6, 150), (1794, 150), (1800, 150),
            (900, 0), (900, 6), (900, 305), (900, 311),
        ] {
            assert_eq!(pixel(&composed, x, y), pixel(&original, 100, 150));
        }
    }

    #[test]
    fn unnamed_narration_hides_rotated_nameplate_rendering() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).init_resource::<Session>()
            .add_systems(Update, sync_speaker_frame_visibility);
        let root = app.world_mut().spawn((SpeakerPanel, Node::default())).id();
        let artwork = app.world_mut().spawn((MongolianNameFrame, Node::default())).id();
        for (speaker, printer, printer_visible, expected) in [
            (None, "Dialogue", true, Visibility::Hidden),
            (Some("サラ"), "Dialogue", true, Visibility::Inherited),
            (Some(""), "Dialogue", true, Visibility::Hidden),
            (Some("サラ"), "Fullscreen", true, Visibility::Hidden),
            (Some("サラ"), "Dialogue", false, Visibility::Hidden),
            (Some("サラ"), "Dialogue", true, Visibility::Inherited),
        ] {
            let mut session = app.world_mut().resource_mut::<Session>();
            session.speaker = speaker.map(str::to_string);
            session.printer = printer.to_string();
            session.printer_visible = printer_visible;
            app.update();
            assert_eq!(*app.world().get::<Visibility>(root).unwrap(), expected);
            assert_eq!(*app.world().get::<Visibility>(artwork).unwrap(), expected);
        }
    }

    #[test]
    fn horizontal_ornament_curves_are_mirrored_and_merge_at_the_tips() {
        let mut ink = vec![0; 1801 * 312 * 4];
        draw_dialogue_horizontal_joins(&mut ink);
        let alpha = |x: usize, y: usize| ink[(y * 1801 + x) * 4 + 3];
        assert_eq!(alpha(900, 280), 255);
        assert_eq!(alpha(900, 32), 255);
        assert_eq!(alpha(900, 286), 0, "old straight side-entry must be absent");
        assert!(alpha(1686, 286) > 200, "rounded end must reach the original hook");
        assert!(alpha(1678, 280) > 0, "curve must connect continuously to the rule");
        for y in 0..312 { for x in 0..1801 {
            assert!(alpha(x, y).abs_diff(alpha(1800 - x, y)) <= 2, "horizontal mirror at {x},{y}");
            assert!(alpha(x, y).abs_diff(alpha(x, 311 - y)) <= 2, "vertical mirror at {x},{y}");
        }}
    }

    #[test]
    fn side_ornament_curves_are_mirrored_and_stay_clear_of_knots() {
        let mut ink = vec![0; 1801 * 312 * 4];
        draw_dialogue_vertical_joins(&mut ink);
        let alpha = |x: usize, y: usize| ink[(y * 1801 + x) * 4 + 3];
        assert_eq!(alpha(24, 150), 255);
        assert_eq!(alpha(24, 105), 0, "old stroke through hook must be absent");
        assert!(alpha(25, 113) > 200, "curve must start inside terminal ink");
        for y in 0..312 { for x in 0..1801 {
            assert_eq!(alpha(x, y), alpha(1800 - x, y));
            assert_eq!(alpha(x, y), alpha(x, 311 - y));
        }}
        for y in 116..196 { for x in 33..80 {
            assert_eq!(alpha(x, y), 0, "connector must not enter the knot at {x},{y}");
        }}
    }

    #[test]
    fn english_dialogue_body_keeps_symmetric_clearance_from_side_knots() {
        let (left, right) = dialogue_body_insets(Locale::English);
        assert_eq!(left, right);
        assert!(left > 80.0 * UNITY_UI_SCALE + 1.5 * UNITY_UI_SCALE);
        assert!((dialogue_body_width(Locale::English) - 1601.0 * UNITY_UI_SCALE).abs() < 0.001);
        for locale in [Locale::Chinese, Locale::TraditionalChinese, Locale::Japanese, Locale::MongolianCyrillic] {
            assert_eq!(dialogue_body_insets(locale), (100.0 * UNITY_UI_SCALE, 74.0 * UNITY_UI_SCALE));
            assert!((dialogue_body_width(locale) - 1627.0 * UNITY_UI_SCALE).abs() < 0.001);
        }
        let line = "My name is Saren. I live in the church not far from here. The priest asked me to come early to get used to the new surroundings. He said I'll be studying here from now on.";
        for size in [25.0, 30.0, 45.0, 50.0] {
            let pages = crate::english::dialogue_pages(line, size * UNITY_UI_SCALE,
                dialogue_body_width(Locale::English), 240.0 * UNITY_UI_SCALE);
            assert_eq!(pages.concat(), line);
        }
    }

    #[test]
    fn dialogue_outline_thickness_snaps_to_whole_physical_pixels() {
        for scale in [0.5, 1.0, 1.25, 1.5, 2.0, 3.0] {
            let physical = dialogue_outline_width(scale) * scale;
            assert!((physical - physical.round()).abs() < 0.0001);
        }
        assert_eq!(dialogue_outline_width(1.0), 5.0);
        assert_eq!(dialogue_outline_width(1.5) * 1.5, 7.0);
    }

    #[test]
    fn dialogue_ornament_connections_are_decorative_and_hide_in_fullscreen() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).init_resource::<Session>()
            .add_systems(Update, sync_dialogue_ornament_joins);
        app.world_mut().spawn((DialogueFrameArtwork, Node::default(), Pickable::IGNORE));
        app.world_mut().commands().spawn(Node::default()).with_children(spawn_dialogue_outer_frame);
        app.world_mut().flush();
        for (printer, expected) in [("Dialogue", Visibility::Inherited),
            ("Fullscreen", Visibility::Hidden), ("Dialogue", Visibility::Inherited)] {
            app.world_mut().resource_mut::<Session>().printer = printer.to_string();
            app.update();
            let world = app.world_mut();
            let mut query = world.query_filtered::<(&Pickable, &Visibility), With<DialogueFrameArtwork>>();
            assert_eq!(query.iter(world).count(), 1);
            for (pickable, visibility) in query.iter(world) {
                assert!(!pickable.should_block_lower && !pickable.is_hoverable);
                assert_eq!(*visibility, expected);
            }
            let mut outlines = world.query_filtered::<(&Node, &BorderColor, &Pickable, &Visibility), With<DialogueOuterFrame>>();
            let (node, color, pickable, visibility) = outlines.single(world).unwrap();
            assert_eq!(node.border, UiRect::all(px(7.0 * UNITY_UI_SCALE)));
            assert_eq!(node.width, percent(100.0));
            assert_eq!(node.height, percent(100.0));
            assert_eq!(*color, BorderColor::all(Color::srgb_u8(38, 85, 155)));
            assert!(!pickable.should_block_lower && !pickable.is_hoverable);
            assert_eq!(*visibility, expected);
        }
    }

    #[test]
    fn lake_pig_layer_is_unique_and_follows_background_fade() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Image>().init_resource::<Rendered>()
            .add_systems(Update, sync_lake_pig);
        let bg = app.world_mut().spawn((GameBackground, ImageNode::default())).id();
        app.world_mut().resource_mut::<Rendered>().lake_pig_visible = true;
        app.update();
        let tint = Color::WHITE.with_alpha(0.6);
        app.world_mut().get_mut::<ImageNode>(bg).unwrap().color = tint;
        app.update();
        let world = app.world_mut();
        let (image, parent) = world.query_filtered::<(&ImageNode, &ChildOf), With<LakePig>>()
            .single(world).unwrap();
        assert_eq!(parent.parent(), bg);
        assert_eq!(image.color, tint);
        world.resource_mut::<Rendered>().lake_pig_visible = false;
        app.update();
        let world = app.world_mut();
        assert_eq!(world.query::<&LakePig>().iter(world).count(), 0);
    }





    #[test]
    fn changing_writing_direction_rebuilds_only_dialogue_presentation() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Font>().init_asset::<Image>()
            .init_resource::<Session>().init_resource::<Preferences>()
            .init_resource::<MongolianRasterState>()
            .add_systems(Update, (sync_dialogue_writing_mode, fit_reviewed_japanese_speaker_names).chain());
        let assets = app.world().resource::<AssetServer>().clone();
        let panel = app.world_mut().spawn((DialoguePanel, DialogueWritingMode(false), Node::default())).id();
        app.world_mut().commands().entity(panel).with_children(|root| {
            spawn_dialogue_contents(root, &assets, Locale::Chinese, &Preferences::default());
        });
        app.world_mut().flush();
        let scenery = app.world_mut().spawn((GameBackground, Node::default())).id();
        for locale in [Locale::Mongolian, Locale::Japanese, Locale::Mongolian,
            Locale::MongolianCyrillic, Locale::Chinese, Locale::Mongolian] {
            app.world_mut().resource_mut::<Session>().locale = locale;
            let before = serde_json::to_value(app.world().resource::<Session>()).unwrap();
            app.update();
            let world = app.world_mut();
            let vertical = locale == Locale::Mongolian;
            assert_eq!(world.query::<&MongolianBodyRoot>().iter(world).count(), usize::from(vertical));
            assert_eq!(world.query::<&MongolianSpeakerRoot>().iter(world).count(), usize::from(vertical));
            assert_eq!(world.query::<&BodyText>().iter(world).count(), usize::from(!vertical));
            assert_eq!(world.query::<&SpeakerText>().iter(world).count(), usize::from(!vertical));
            assert_eq!(world.query::<&SpeakerPanel>().iter(world).count(), 1);
            assert_eq!(world.query::<&DialogueFrameArtwork>().iter(world).count(), 1);
            assert_eq!(world.query::<&DialogueOuterFrame>().iter(world).count(), 1);
            assert_eq!(world.query::<&MongolianNameFrame>().iter(world).count(), usize::from(vertical));
            if vertical {
                let name = world.query_filtered::<&Node, With<SpeakerPanel>>().single(world).unwrap();
                assert_eq!(name.left, px(-(MONGOLIAN_NAME_PANEL_WIDTH + MONGOLIAN_NAME_PANEL_GAP)));
                assert_eq!(name.top, px(0.0));
                assert_eq!(name.height, px(DIALOGUE_PANEL_HEIGHT));
                let (image, transform, node) = world.query_filtered::<(&ImageNode, &UiTransform, &Node), With<MongolianNameFrame>>().single(world).unwrap();
                assert_eq!(image.image, assets.load::<Image>("assets/ui/A2.png"));
                assert_eq!(image.color, Color::WHITE);
                assert_eq!(transform.rotation, Rot2::degrees(90.0));
                assert_eq!(node.width, px(DIALOGUE_PANEL_HEIGHT));
                assert_eq!(node.height, px(MONGOLIAN_NAME_PANEL_WIDTH));
                assert!(matches!(image.image_mode, bevy::ui::widget::NodeImageMode::Sliced(_)));
            }
            assert!(world.get::<DialoguePanel>(panel).is_some());
            assert!(world.get::<GameBackground>(scenery).is_some());
            assert_eq!(serde_json::to_value(world.resource::<Session>()).unwrap(), before);
        }
        app.world_mut().resource_mut::<Session>().speaker = Some("ᠨᠠᠷᠠ\nᠨᠠᠷᠠ".to_string());
        app.update();
        let world = app.world_mut();
        assert_eq!(world.query_filtered::<&Node, With<SpeakerPanel>>().single(world).unwrap().width, px(MONGOLIAN_NAME_PANEL_WIDTH));
        assert_eq!(world.query_filtered::<&Node, With<MongolianNameFrame>>().single(world).unwrap().height, px(MONGOLIAN_NAME_PANEL_WIDTH));
        assert_eq!(world.query_filtered::<&Node, With<MongolianSpeakerRoot>>().single(world).unwrap().width, px(MONGOLIAN_COLUMN_WIDTH));
    }

    #[test]
    fn standard_live2d_controls_do_not_overlap_return_and_reflect_preferences() {
        for locale in [Locale::Chinese, Locale::TraditionalChinese, Locale::Japanese,
            Locale::English, Locale::Russian, Locale::MongolianCyrillic] {
            for desktop in [true, false] {
                for enabled in [true, false] {
                    let mut app = App::new();
                    app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
                        .init_asset::<Font>().init_asset::<Image>();
                    let assets = app.world().resource::<AssetServer>().clone();
                    let prefs = Preferences { locale, live2d_enabled: enabled, ..default() };
                    spawn_standard_settings_with_display_options(&mut app.world_mut().commands(),
                        &assets, locale, &prefs, SettingsTab::Basic, desktop);
                    app.world_mut().flush();
                    let world = app.world_mut();
                    let mut toggle_bottom = None;
                    let mut return_top = None;
                    for (action,node) in world.query::<(&UiAction,&Node)>().iter(world) {
                        match action {
                            UiAction::ToggleSettingsDropdown(SettingsDropdown::Live2d) => {
                                let (Val::Px(y),Val::Px(h)) = (node.top,node.height) else {panic!()};
                                assert!(toggle_bottom.replace(y+h).is_none());
                            }
                            UiAction::SetLive2d(_) => panic!("collapsed field must only open the menu"),
                            UiAction::CloseModal => {
                                let (Val::Px(bottom),Val::Px(h)) = (node.bottom,node.height) else {panic!()};
                                return_top=Some(720.-bottom-h);
                            }
                            _=>{}
                        }
                    }
                    assert!(toggle_bottom.unwrap()+8. <= return_top.unwrap(), "{locale:?}, desktop={desktop}");
                    let expected = match (locale, enabled) {
                        (Locale::Chinese, true) => "开启",
                        (Locale::Chinese, false) => "关闭",
                        (Locale::TraditionalChinese, true) => "開啟",
                        (Locale::TraditionalChinese, false) => "關閉",
                        (_, true) => "ON",
                        (_, false) => "OFF",
                    };
                    assert!(world.query::<&Text>().iter(world).any(|t| t.0 == expected));
                    let options = settings_dropdown_options(SettingsDropdown::Live2d, locale, &prefs);
                    assert_eq!(options.len(), 2);
                    for ((label, action, selected), value) in options.iter().zip([true, false]) {
                        assert!(matches!(action, UiAction::SetLive2d(target) if *target == value));
                        assert_eq!(*selected, value == enabled);
                        if *selected { assert_eq!(label, expected); }
                    }
                    if matches!(locale, Locale::Chinese | Locale::Japanese) {
                        let label = assets.load::<Image>(if locale == Locale::Japanese { LIVE2D_LABEL_JA } else { LIVE2D_LABEL_CN });
                        assert!(world.query::<&ImageNode>().iter(world).any(|image| image.image == label));
                        assert!(!world.query::<&Text>().iter(world).any(|t| t.0 == "Live2D"));
                    } else if locale == Locale::TraditionalChinese {
                        assert!(world.query::<&Text>().iter(world).any(|t| t.0 == "立繪動畫"));
                    }
                }
            }
        }
    }

    #[test]
    fn android_basic_settings_hides_live2d_controls_across_all_standard_locales() {
        for locale in [
            Locale::Chinese,
            Locale::TraditionalChinese,
            Locale::Japanese,
            Locale::English,
            Locale::Russian,
            Locale::MongolianCyrillic,
        ] {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
                .init_asset::<Font>()
                .init_asset::<Image>();
            let assets = app.world().resource::<AssetServer>().clone();
            let prefs = Preferences { locale, ..default() };
            spawn_standard_settings_with_options(
                &mut app.world_mut().commands(),
                &assets,
                locale,
                &prefs,
                SettingsTab::Basic,
                false,
                false,
            );
            app.world_mut().flush();
            let world = app.world_mut();
            let actions: Vec<_> = world.query::<&UiAction>().iter(world).copied().collect();
            assert!(
                actions.iter().any(|a| matches!(a, UiAction::ToggleSettingsDropdown(SettingsDropdown::Locale))),
                "locale selector missing for {locale:?}"
            );
            assert!(
                !actions.iter().any(|a| matches!(a, UiAction::ToggleSettingsDropdown(SettingsDropdown::Live2d) | UiAction::SetLive2d(_))),
                "unexpected Live2D action in {locale:?}"
            );
            let live_cn = assets.load::<Image>(LIVE2D_LABEL_CN);
            let live_ja = assets.load::<Image>(LIVE2D_LABEL_JA);
            assert!(
                !world.query::<&ImageNode>().iter(world).any(|img| img.image == live_cn || img.image == live_ja),
                "unexpected Live2D art label in {locale:?}"
            );
            assert!(
                !world.query::<&Text>().iter(world).any(|t| t.0 == "Live2D" || t.0 == "立繪動畫"),
                "unexpected Live2D text label in {locale:?}"
            );
        }
    }

    #[test]
    fn chinese_settings_translate_every_enum_without_changing_actions_or_selection() {
        let labels = [
            (SettingsDropdown::WindowMode, vec!["窗口模式", "无边框全屏"], vec!["視窗模式", "無邊框全螢幕"]),
            (SettingsDropdown::Quality, vec!["最低", "低", "中", "高", "很高", "超高"], vec!["最低", "低", "中", "高", "很高", "超高"]),
            (SettingsDropdown::Live2d, vec!["开启", "关闭"], vec!["開啟", "關閉"]),
            (SettingsDropdown::SkipMode, vec!["仅已读", "全部"], vec!["僅已讀", "全部"]),
            (SettingsDropdown::FontSize, vec!["小", "标准", "大", "特大"], vec!["小", "標準", "大", "特大"]),
        ];
        let bytes = game_asset_bytes!("assets/fonts/NotoSansSC-Regular.otf", "../../../examples/mongolian-wind-demo/assets/fonts/NotoSansSC-Regular.otf");
        let face = ttf_parser::Face::parse(bytes, 0).unwrap();
        for locale in [Locale::Chinese, Locale::TraditionalChinese] {
            for alternate in [false, true] {
                let prefs = Preferences { locale, fullscreen: alternate, quality_index: if alternate {5} else {2},
                    font_size_index: if alternate {3} else {1}, skip_mode: if alternate {SkipMode::Everything} else {SkipMode::ReadOnly},
                    ..default() };
                for (dropdown, simplified, traditional) in &labels {
                    let raw = raw_settings_dropdown_options(*dropdown, locale, &prefs);
                    let localized = settings_dropdown_options(*dropdown, locale, &prefs);
                    let expected = if locale == Locale::Chinese { simplified } else { traditional };
                    assert_eq!(localized.len(), expected.len());
                    for ((source, action, selected), ((label, localized_action, localized_selected), expected)) in
                        raw.iter().zip(localized.iter().zip(expected)) {
                        assert_eq!(label, expected);
                        assert_eq!(format!("{action:?}"), format!("{localized_action:?}"));
                        assert_eq!(selected, localized_selected);
                        assert_eq!(settings_value_label(locale, source), label);
                        assert!(!label.chars().any(|ch| ch.is_ascii_alphabetic()));
                        assert!(label.chars().all(|ch| face.glyph_index(ch).is_some()), "missing glyph: {label}");
                    }
                    assert_eq!(localized.iter().filter(|(_, _, selected)| *selected).count(), 1);
                }
                for dropdown in [SettingsDropdown::Locale, SettingsDropdown::Resolution] {
                    let raw = raw_settings_dropdown_options(dropdown, locale, &prefs);
                    let localized = settings_dropdown_options(dropdown, locale, &prefs);
                    assert_eq!(format!("{raw:?}"), format!("{localized:?}"));
                }
            }
            assert_eq!(settings_value_label(locale, "1920 x 1080 @ 60Hz"), "1920 x 1080 @ 60Hz");
        }
    }

    #[test]
    fn chinese_settings_render_localized_selected_values() {
        for locale in [Locale::Chinese, Locale::TraditionalChinese] {
            for tab in [SettingsTab::Basic, SettingsTab::Text] {
                let mut app = App::new();
                app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default())).init_asset::<Font>().init_asset::<Image>();
                let assets = app.world().resource::<AssetServer>().clone();
                let prefs = Preferences { locale, fullscreen: false, quality_index: 2, font_size_index: 2,
                    skip_mode: SkipMode::ReadOnly, ..default() };
                spawn_standard_settings(&mut app.world_mut().commands(), &assets, locale, &prefs, tab);
                app.world_mut().flush();
                let world = app.world_mut();
                let labels = world.query::<&Text>().iter(world).map(|text| text.0.clone()).collect::<Vec<_>>();
                let expected = match (locale, tab) {
                    (Locale::Chinese, SettingsTab::Basic) => ["窗口模式", "中"],
                    (Locale::TraditionalChinese, SettingsTab::Basic) => ["視窗模式", "中"],
                    (Locale::Chinese, _) => ["仅已读", "大"],
                    _ => ["僅已讀", "大"],
                };
                for label in expected { assert!(labels.iter().any(|text| text == label), "missing rendered value: {label}"); }
                for raw in ["Windowed", "Medium", "Read Only", "Large"] { assert!(!labels.iter().any(|text| text == raw)); }
            }
        }
    }

    #[test]
    fn mobile_basic_settings_hides_desktop_window_resolution_and_quality() {
        for locale in [
            Locale::Chinese,
            Locale::Japanese,
            Locale::TraditionalChinese,
            Locale::English,
            Locale::Russian,
            Locale::MongolianCyrillic,
        ] {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
                .init_asset::<Font>()
                .init_asset::<Image>();
            let assets = app.world().resource::<AssetServer>().clone();
            let prefs = Preferences { locale, ..default() };
            spawn_standard_settings_with_display_options(
                &mut app.world_mut().commands(),
                &assets,
                locale,
                &prefs,
                SettingsTab::Basic,
                false,
            );
            app.world_mut().flush();
            let world = app.world_mut();
            let actions = world.query::<&UiAction>().iter(world).cloned().collect::<Vec<_>>();
            assert!(
                actions.iter().any(|a| matches!(a, UiAction::ToggleSettingsDropdown(SettingsDropdown::Locale))),
                "missing language selector for {locale:?}"
            );
            assert!(
                !actions.iter().any(|a| matches!(
                    a,
                    UiAction::ToggleSettingsDropdown(
                        SettingsDropdown::WindowMode | SettingsDropdown::Resolution | SettingsDropdown::Quality
                    ) | UiAction::SetFullscreen(_)
                        | UiAction::SetResolution(_)
                        | UiAction::SetQuality(_)
                )),
                "unexpected desktop display action for {locale:?}"
            );
            let texts = world.query::<&Text>().iter(world).map(|t| t.0.clone()).collect::<Vec<_>>();
            for forbidden in [
                "@ 60Hz",
                "Windowed",
                "Borderless",
                "窗口模式",
                "无边框全屏",
                "視窗模式",
                "無邊框全螢幕",
                "ウィンドウ",
                "顯示模式",
                "解析度",
                "畫質",
                crate::english::ui("显示模式"),
                crate::english::ui("分辨率"),
                crate::english::ui("画质"),
                crate::russian::ui("显示模式"),
                crate::russian::ui("分辨率"),
                crate::russian::ui("画质"),
                cyrillic_ui("显示模式"),
                cyrillic_ui("分辨率"),
                cyrillic_ui("画质"),
            ] {
                assert!(
                    !texts.iter().any(|t| t.contains(forbidden)),
                    "unexpected mobile basic settings text `{forbidden}` for {locale:?}: {texts:?}"
                );
            }
        }
    }

    #[test]
    fn japanese_setting_options_are_translated_and_keep_selection() {
        let prefs = Preferences::default();
        for dropdown in [SettingsDropdown::WindowMode, SettingsDropdown::Quality,
            SettingsDropdown::SkipMode, SettingsDropdown::FontSize] {
            let source = raw_settings_dropdown_options(dropdown, Locale::Chinese, &prefs);
            let translated = settings_dropdown_options(dropdown, Locale::Japanese, &prefs);
            assert_eq!(source.len(), translated.len());
            for ((original, _, selected), (label, _, localized_selected)) in source.iter().zip(&translated) {
                assert_ne!(original, label);
                assert!(!label.chars().any(|ch| ch.is_ascii_alphabetic()), "untranslated option: {label}");
                assert_eq!(selected, localized_selected);
                assert_eq!(settings_value_label(Locale::Japanese, original), label);
            }
        }
        assert_eq!(settings_value_label(Locale::Japanese, "1920 x 1080 @ 60Hz"), "1920 x 1080 @ 60Hz");
    }



    #[test]
    fn saving_any_manual_slot_returns_to_its_original_page() {
        for slot in 1..=SAVELOAD_SLOT_COUNT {
            assert_eq!(manual_save_page(slot), (slot - 1) / SAVELOAD_ITEMS_PER_PAGE);
        }
        assert_eq!(manual_save_page(19), 2);
        assert_eq!(manual_save_page(99), 10);
        assert_eq!(manual_save_page(0), 0);
        assert_eq!(manual_save_page(usize::MAX), 10);
    }

    #[test]
    fn pause_menu_matches_unity_button_order_and_size() {
        assert_eq!(210.0 * UNITY_UI_SCALE, 140.0);
        assert!((275.0 * UNITY_UI_SCALE - 183.333_34).abs() < 0.001);
        assert_eq!(
            PAUSE_ACTIONS
                .iter()
                .map(|(label, _)| *label)
                .collect::<Vec<_>>(),
            vec!["SAVE", "LOAD", "TIPS", "LOG", "SETTINGS", "TITLE"]
        );
    }

    #[test]
    fn confirmation_panel_matches_unity_reference_layout() {
        assert_eq!(600.0 * UNITY_UI_SCALE, 400.0);
        assert!((50.0 * UNITY_UI_SCALE - 33.333_336).abs() < 0.001);
        assert!((25.0 * UNITY_UI_SCALE - 16.666_668).abs() < 0.001);
        assert!(
            confirmation_message(Locale::Chinese, ConfirmationAction::ToTitle).contains("未保存")
        );
        assert!(
            confirmation_message(
                Locale::Japanese,
                ConfirmationAction::OverwriteSave { slot: 1, page: 0 }
            )
            .contains("上書き")
        );
    }

    #[test]
    fn demo_store_prompt_gate_and_localized_copy() {
        assert!(should_prompt_demo_store(true, true, "https://example.com/app/1/"));
        assert!(!should_prompt_demo_store(false, true, "https://example.com/app/1/"));
        assert!(!should_prompt_demo_store(true, false, "https://example.com/app/1/"));
        assert!(!should_prompt_demo_store(true, true, ""));
        assert!(!should_prompt_demo_store(true, true, "javascript:alert(1)"));

        let face = ttf_parser::Face::parse(CYRILLIC_FONT_BYTES(), 0).unwrap();
        for locale in [
            Locale::Chinese,
            Locale::TraditionalChinese,
            Locale::Japanese,
            Locale::English,
            Locale::Russian,
            Locale::Mongolian,
            Locale::MongolianCyrillic,
        ] {
            let msg = confirmation_message(locale, ConfirmationAction::OpenStoreUrl);
            assert!(!msg.trim().is_empty(), "empty OpenStoreUrl message for {locale:?}");
            if matches!(locale, Locale::Russian | Locale::MongolianCyrillic) {
                for ch in msg.chars().filter(|ch| !ch.is_whitespace()) {
                    assert!(
                        face.glyph_index(ch).is_some(),
                        "missing LiberationSans glyph {ch:?} in {locale:?}: {msg}"
                    );
                }
            }
        }
    }

    #[test]
    fn backlog_matches_unity_viewport_and_capacity() {
        assert_eq!(BACKLOG_CAPACITY, 100);
        assert_eq!(BACKLOG_SIDE_MARGIN * UNITY_UI_SCALE, 100.0);
        assert!((BACKLOG_TOP_MARGIN * UNITY_UI_SCALE - 33.333_336).abs() < 0.001);
        assert!((BACKLOG_BOTTOM_MARGIN * UNITY_UI_SCALE - 73.333_336).abs() < 0.001);
        assert_eq!(50.0 * UNITY_UI_SCALE, 33.333_336);
        assert_eq!(backlog_scroll_offset(500.0, 40.0, 900.0), 460.0);
        assert_eq!(backlog_scroll_offset(20.0, 40.0, 900.0), 0.0);
        assert_eq!(backlog_scroll_offset(880.0, -40.0, 900.0), 900.0);
    }

    #[test]
    fn horizontal_backlog_reserves_scrollbar_clearance_without_changing_copy() {
        for locale in [Locale::Chinese, Locale::TraditionalChinese, Locale::Japanese,
                       Locale::English, Locale::Russian, Locale::MongolianCyrillic] {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
                .init_asset::<Font>().init_asset::<Image>();
            let assets = app.world().resource::<AssetServer>().clone();
            let mut session = Session::new(locale, "Stage1");
            let text = "Long narration retained verbatim; 日本語の長い地の文。 ӨҮөү — Кириллица.";
            session.history.push(crate::model::HistoryLine { speaker: Some("Speaker".into()), text: text.into() });
            spawn_backlog(&mut app.world_mut().commands(), &assets, &session, &RollbackHistory::default());
            app.world_mut().flush();
            let world = app.world_mut();
            let viewport = world.query_filtered::<&Node, With<BacklogViewport>>().single(world).unwrap();
            assert_eq!(viewport.left, px(BACKLOG_SIDE_MARGIN * UNITY_UI_SCALE));
            assert_eq!(viewport.right, px((BACKLOG_SIDE_MARGIN + BACKLOG_SCROLLBAR_WIDTH + BACKLOG_SCROLLBAR_GAP) * UNITY_UI_SCALE));
            let track = world.query_filtered::<&Node, With<BacklogScrollTrack>>().single(world).unwrap();
            assert_eq!(track.right, px(BACKLOG_SIDE_MARGIN * UNITY_UI_SCALE));
            assert_eq!(track.width, px(BACKLOG_SCROLLBAR_WIDTH * UNITY_UI_SCALE));
            let matches: Vec<_> = world.query::<(&Text, &Node)>().iter(world).filter(|(t, _)| t.0 == text).collect();
            assert_eq!(matches.len(), 1);
            assert_eq!(matches[0].1.width, percent(100));
            assert_eq!(matches[0].1.min_width, px(0));
            assert_eq!(world.query::<&UiAction>().iter(world).filter(|a| matches!(a, UiAction::CloseModal)).count(), 1);
        }
    }

    #[test]
    fn mongolian_confirmations_keep_native_vertical_copy_and_both_safe_actions() {
        for (action, return_to) in [
            (ConfirmationAction::ToTitle, ConfirmationReturn::Gameplay),
            (ConfirmationAction::OverwriteSave { slot: 10, page: 1 },
                ConfirmationReturn::SavePage(1)),
            (ConfirmationAction::OpenStoreUrl, ConfirmationReturn::Title),
        ] {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
                .init_asset::<Font>().init_asset::<Image>();
            let assets = app.world().resource::<AssetServer>().clone();
            spawn_confirmation(&mut app.world_mut().commands(), &assets,
                Locale::Mongolian, action, return_to);
            app.world_mut().flush();
            let world = app.world_mut();
            let actions: Vec<_> = world.query_filtered::<&UiAction, With<ConfirmationButton>>()
                .iter(world).copied().collect();
            assert_eq!(format!("{actions:?}"),
                format!("{:?}", [UiAction::Confirm(action), UiAction::CancelConfirmation(return_to)]));
            assert_eq!(world.query_filtered::<&Button, With<mongolian_tips::StyledButton>>().iter(world).count(), 2);
            for node in world.query_filtered::<&Node, With<ConfirmationButton>>().iter(world) {
                assert_eq!((node.width, node.height), (px(48.), px(100.)));
            }
            // Captions now use the shared glyph-union rasterizer instead of
            // rotated Bevy Text; preserve their exact source and font coverage.
            let native = format!("{} ᠲᠡᠢᠢᠮᠦ ᠦᠭᠡᠢ", confirmation_message(Locale::Mongolian, action));
            let font = ttf_parser::Face::parse(MONGOLIAN_UI_FONT_BYTES(), 0).unwrap();
            for ch in native.chars().filter(|c| !c.is_whitespace()) {
                assert!(font.glyph_index(ch).is_some(), "missing confirmation glyph {ch}");
            }
            assert!(world.query_filtered::<Option<&ImageNode>, With<ModalRoot>>().iter(world).all(|image| image.is_none()));

        }
    }

    #[test]
    fn horizontal_confirmations_keep_existing_copy_and_actions() {
        for locale in [Locale::Chinese, Locale::TraditionalChinese, Locale::Japanese,
                       Locale::English, Locale::Russian, Locale::MongolianCyrillic] {
            for (action, return_to) in [
                (ConfirmationAction::ToTitle, ConfirmationReturn::Gameplay),
                (ConfirmationAction::OverwriteSave { slot: 10, page: 1 },
                    ConfirmationReturn::SavePage(1)),
                (ConfirmationAction::OpenStoreUrl, ConfirmationReturn::Title),
            ] {
                let mut app = App::new();
                app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
                    .init_asset::<Font>().init_asset::<Image>();
                let assets = app.world().resource::<AssetServer>().clone();
                spawn_confirmation(&mut app.world_mut().commands(), &assets, locale, action, return_to);
                app.world_mut().flush();
                let world = app.world_mut();
                let labels: Vec<_> = world.query::<&Text>().iter(world).map(|t| t.0.clone()).collect();
                assert_eq!(labels, [confirmation_message(locale, action),
                    ui(locale, "是", "はい", "ᠲᠡᠢᠢᠮᠦ"), ui(locale, "否", "いいえ", "ᠦᠭᠡᠢ")]);
                assert!(world.query_filtered::<&UiTransform, With<Text>>().iter(world)
                    .all(|transform| transform.rotation == Rot2::IDENTITY));
                let actions: Vec<_> = world.query_filtered::<&UiAction, With<ConfirmationButton>>()
                    .iter(world).copied().collect();
                assert_eq!(format!("{actions:?}"),
                    format!("{:?}", [UiAction::Confirm(action), UiAction::CancelConfirmation(return_to)]));
            }
        }
    }

    #[test]
    fn active_notifications_move_to_modal_gutter_and_restore_without_resetting_lifetime() {
        for locale in [Locale::Japanese, Locale::Mongolian, Locale::Russian] {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
                .init_asset::<Font>().init_asset::<Image>()
                .add_systems(Update, position_toasts);
            let assets = app.world().resource::<AssetServer>().clone();
            spawn_toast(&mut app.world_mut().commands(), &assets, locale,
                ToastRequest { text: if locale == Locale::Mongolian { MN_UI_SAVED } else { "Saved" }.into(),
                    appearance: ToastAppearance::Info, duration: 2.0,
                    font_override: None, mongolian_entry_numbers: None });
            app.world_mut().flush();
            let toast = app.world_mut().query_filtered::<Entity, With<ToastRoot>>().single(app.world()).unwrap();
            app.world_mut().get_mut::<ToastRoot>(toast).unwrap().elapsed = 0.75;
            app.update();
            let node = app.world().get::<Node>(toast).unwrap();
            assert_eq!(node.top, px(TOAST_TOP * UNITY_UI_SCALE));
            assert_eq!(node.bottom, Val::Auto);
            assert_eq!(node.right, px(TOAST_RIGHT * UNITY_UI_SCALE));
            let paywall = app.world_mut().spawn((ModalRoot, PaywallModalRoot)).id();
            app.update();
            let node = app.world().get::<Node>(toast).unwrap();
            assert_eq!(node.top, px(TOAST_TOP * UNITY_UI_SCALE));
            assert_eq!(node.bottom, Val::Auto);
            app.world_mut().despawn(paywall);
            let tips = app.world_mut().spawn((ModalRoot, controller::ControllerPromptKind::Tips)).id();
            app.update();
            let node = app.world().get::<Node>(toast).unwrap();
            assert_eq!(node.top, px(TOAST_TOP * UNITY_UI_SCALE));
            assert_eq!(node.bottom, Val::Auto);
            app.world_mut().despawn(tips);
            let modal = app.world_mut().spawn(ModalRoot).id();
            app.update();
            let node = app.world().get::<Node>(toast).unwrap();
            assert_eq!(node.top, Val::Auto);
            assert_eq!(node.bottom, px(TOAST_MODAL_BOTTOM * UNITY_UI_SCALE));
            assert_eq!(node.right, px(TOAST_RIGHT * UNITY_UI_SCALE));
            app.world_mut().despawn(modal);
            app.update();
            let node = app.world().get::<Node>(toast).unwrap();
            assert_eq!(node.top, px(TOAST_TOP * UNITY_UI_SCALE));
            assert_eq!(node.bottom, Val::Auto);
            let timer = app.world().get::<ToastRoot>(toast).unwrap();
            assert_eq!(timer.elapsed, 0.75);
            assert_eq!(timer.duration, 2.0);
        }
    }

    #[test]
    fn save_load_layout_matches_unity_configuration() {
        assert_eq!(SAVELOAD_ITEMS_PER_PAGE, 9);
        assert_eq!(SAVELOAD_SLOT_COUNT, 99);
        assert_eq!(QUICK_SAVE_SLOT_COUNT, 18);
        assert_eq!(SAVELOAD_PAGINATION_BOTTOM, 166.0);
        assert_eq!(SAVELOAD_PAGINATION_ARROW_BOTTOM, 167.0);
        assert_eq!(SAVELOAD_PREVIOUS_LEFT, 838.0);
        assert_eq!(SAVELOAD_PAGE_NUMBER_LEFT, 905.0);
        assert_eq!(SAVELOAD_NEXT_LEFT, 1032.0);
        assert_eq!(SAVELOAD_PAGE_NUMBER_WIDTH, 111.0);
        assert_eq!(SAVELOAD_PAGE_NUMBER_HEIGHT, 52.0);
        assert_eq!(SAVELOAD_PAGE_NUMBER_BORDER, 3.0);
        assert_eq!(SAVELOAD_PAGE_NUMBER_RADIUS, 12.0);
        assert_eq!(SAVELOAD_PAGE_NUMBER_TEXT_TOP_OFFSET, 11.0);
        assert_eq!(SAVELOAD_SLOT_LABEL_FONT_SIZE, 20.0);
        assert_eq!(SAVELOAD_SLOT_LABEL_HEIGHT, 35.0);
        assert_eq!(quick_save_key(1), "quick");
        assert_eq!(quick_save_key(2), "quick2");
        assert_eq!(quick_save_key(18), "quick18");
        let mut dated = Session::new(Locale::Chinese, "Stage1");
        dated.save_date_time = "2026-07-23 12:34:56".into();
        assert_eq!(
            save_slot_title(Locale::Chinese, 7, Some(&dated)),
            "7. 2026-07-23 12:34:56"
        );
        assert_eq!(save_slot_title(Locale::Chinese, 7, None), "7. 空");
        assert_eq!(
            pagination_button_color(Interaction::None, true),
            Color::WHITE
        );
        assert_eq!(
            pagination_button_color(Interaction::Hovered, true),
            Color::WHITE
        );
        assert_eq!(
            pagination_button_color(Interaction::Pressed, false),
            Color::WHITE
        );
        assert_eq!(save_slot_opacity(Interaction::None), 0.75);
        assert_eq!(save_slot_opacity(Interaction::Hovered), 1.0);
        assert_eq!(save_slot_opacity(Interaction::Pressed), 0.78);
        let pressed_white = darken_button_image(Color::WHITE).to_srgba();
        assert!((pressed_white.red - 0.78).abs() < 0.000_01);
        assert!((pressed_white.green - 0.78).abs() < 0.000_01);
        assert!((pressed_white.blue - 0.78).abs() < 0.000_01);
        assert_eq!(pressed_white.alpha, 1.0);
        let pressed_translucent = darken_button_image(Color::srgba(0.5, 0.25, 1.0, 0.4)).to_srgba();
        assert!((pressed_translucent.red - 0.39).abs() < 0.000_01);
        assert!((pressed_translucent.green - 0.195).abs() < 0.000_01);
        assert!((pressed_translucent.blue - 0.78).abs() < 0.000_01);
        assert!((pressed_translucent.alpha - 0.4).abs() < 0.000_01);
        assert_eq!(280.0 * UNITY_UI_SCALE, 186.666_67);
        assert!((236.0 * UNITY_UI_SCALE - 157.333_34).abs() < 0.001);
        assert_eq!(279.0 * UNITY_UI_SCALE, 186.0);
        assert_eq!(
            save_load_navigation_modes(SaveLoadMode::QuickLoad),
            &[SaveLoadMode::QuickLoad, SaveLoadMode::Load]
        );
        assert_eq!(
            save_load_navigation_modes(SaveLoadMode::Load),
            &[SaveLoadMode::QuickLoad, SaveLoadMode::Load]
        );
        assert_eq!(
            save_load_navigation_modes(SaveLoadMode::Save),
            &[SaveLoadMode::Save]
        );
        assert_eq!(
            save_load_tab_asset(Locale::Chinese, SaveLoadMode::Save),
            "assets/ui/A25.png"
        );
        assert_eq!(
            save_load_tab_asset(Locale::Japanese, SaveLoadMode::QuickLoad),
            "assets/ui/A43.png"
        );
        assert_eq!(
            save_load_return_asset(Locale::Japanese),
            "assets/ui/JPA5.png"
        );
        assert_eq!(choose_title_continue_mode(false, false, false), None);
        assert_eq!(
            choose_title_continue_mode(true, false, false),
            Some(SaveLoadMode::QuickLoad)
        );
        assert_eq!(
            choose_title_continue_mode(true, true, true),
            Some(SaveLoadMode::QuickLoad)
        );
        assert_eq!(
            choose_title_continue_mode(true, true, false),
            Some(SaveLoadMode::Load)
        );
        assert_eq!(
            choose_title_continue_mode(false, true, true),
            Some(SaveLoadMode::Load)
        );
    }

    #[test]
    fn japanese_quick_load_label_fits_between_ornaments() {
        let label = save_load_tab_live_label(Locale::Japanese, SaveLoadMode::QuickLoad).unwrap();
        let font = ttf_parser::Face::parse(game_asset_bytes!("assets/fonts/NotoSansSC-Regular.otf", "../../../examples/mongolian-wind-demo/assets/fonts/NotoSansSC-Regular.otf"), 0).unwrap();
        let units: u32 = label.chars().map(|c| {
            let glyph = font.glyph_index(c).expect("Japanese label glyph");
            font.glyph_hor_advance(glyph).unwrap() as u32
        }).sum();
        let width = units as f32 / font.units_per_em() as f32 * 18.0;
        assert!(width < 279.0 * UNITY_UI_SCALE * 0.72);
        assert_eq!(save_load_tab_asset(Locale::Japanese, SaveLoadMode::Load), "assets/ui/JPA26.png");
        assert_eq!(save_load_tab_asset(Locale::Japanese, SaveLoadMode::Save), "assets/ui/JPA25.png");
        assert!(save_load_tab_live_label(Locale::Japanese, SaveLoadMode::Load).is_none());
        for locale in [Locale::Chinese, Locale::English, Locale::Russian, Locale::Mongolian, Locale::MongolianCyrillic] {
            assert!(save_load_tab_live_label(locale, SaveLoadMode::QuickLoad).is_none());
            assert_eq!(save_load_tab_asset(locale, SaveLoadMode::QuickLoad), "assets/ui/A27.png");
        }
    }

    #[test]
    fn settings_layout_uses_unity_localized_panels_and_tabs() {
        assert_eq!(
            settings_background_asset(Locale::Chinese, SettingsTab::Text),
            "assets/ui/A29-1.png"
        );
        assert_eq!(
            settings_background_asset(Locale::Japanese, SettingsTab::Sound),
            "assets/ui/A29-1.png"
        );
        assert_eq!(
            settings_tab_asset(Locale::Chinese, SettingsTab::Basic),
            "assets/ui/A11.png"
        );
        assert_eq!(
            settings_tab_asset(Locale::Japanese, SettingsTab::Sound),
            "assets/ui/JPA9.png"
        );
        assert_eq!(500.0 * UNITY_UI_SCALE, 333.333_34);
        assert_eq!(279.0 * UNITY_UI_SCALE, 186.0);
    }

    #[test]
    fn settings_sliders_map_the_full_track_to_their_value_ranges() {
        let mut prefs = Preferences::default();
        assert_eq!(settings_slider_progress(-0.5), 0.0);
        assert_eq!(settings_slider_progress(0.5), 1.0);
        assert!((settings_slider_progress(0.0) - 0.5).abs() < 0.0001);
        assert_eq!(settings_slider_fill_width(0.0), 10.0);
        assert_eq!(settings_slider_fill_width(1.0), 346.31);
        assert!((settings_slider_fill_width(0.5) - 178.155).abs() < 0.001);
        assert!(set_settings_slider_value(
            SettingsSlider::TextSpeed,
            &mut prefs,
            0.0
        ));
        assert_eq!(prefs.text_speed, 20.0);
        assert_eq!(
            settings_slider_value(SettingsSlider::TextSpeed, &prefs),
            0.0
        );
        set_settings_slider_value(SettingsSlider::TextSpeed, &mut prefs, 1.0);
        assert_eq!(prefs.text_speed, 120.0);

        set_settings_slider_value(SettingsSlider::AutoDelay, &mut prefs, 0.0);
        assert_eq!(prefs.auto_delay, 0.5);
        set_settings_slider_value(SettingsSlider::AutoDelay, &mut prefs, 1.0);
        assert_eq!(prefs.auto_delay, 5.0);

        for slider in [
            SettingsSlider::MasterVolume,
            SettingsSlider::BgmVolume,
            SettingsSlider::SfxVolume,
            SettingsSlider::VoiceVolume,
        ] {
            set_settings_slider_value(slider, &mut prefs, 0.37);
            assert!((settings_slider_value(slider, &prefs) - 0.37).abs() < 0.0001);
        }
    }

    #[test]
    fn choice_frame_slicer_insets_clear_a2_corner_knots() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Image>();
        let assets = app.world().resource::<AssetServer>().clone();
        let frame = choice_frame_image(&assets);
        let NodeImageMode::Sliced(slicer) = frame.image_mode else {
            panic!("choice frame must remain 9-sliced");
        };
        assert!(slicer.border.min_inset.x >= 48.0 && slicer.border.min_inset.x <= 54.0);
        assert!(slicer.border.min_inset.y >= 48.0 && slicer.border.min_inset.y <= 54.0);
        assert!(slicer.border.max_inset.x >= 48.0 && slicer.border.max_inset.x <= 54.0);
        assert!(slicer.border.max_inset.y >= 48.0 && slicer.border.max_inset.y <= 54.0);
    }

    #[test]
    fn toast_matches_dialogue_card_style_and_preserves_queue_timing() {
        assert_eq!(TOAST_RIGHT, 50.0);
        assert_eq!(TOAST_TOP, 50.0);
        assert_eq!(TOAST_WIDTH, 660.0);
        assert_eq!(TOAST_MIN_HEIGHT, 96.0);
        assert_eq!(CHOICE_FRAME, "assets/ui/A2.png");
        assert_eq!(TOAST_FADE_TIME, 0.3);
        assert_eq!(TOAST_DEFAULT_DURATION, 5.0);
        let info = ToastRequest::info("ok");
        assert_eq!(info.appearance, ToastAppearance::Info);
        assert_eq!(info.duration, 5.0);
        assert_eq!(
            ToastRequest::warning("warn").appearance,
            ToastAppearance::Warning
        );
        assert_eq!(
            ToastRequest::error("error").appearance,
            ToastAppearance::Error
        );
        assert_eq!(save_toast(Locale::Chinese, true).text, "保存完成");
        assert_eq!(
            save_toast(Locale::Japanese, false).text,
            "セーブに失敗しました"
        );
    }

    #[test]
    fn achievement_unlocks_are_separated_from_other_gallery_unlocks() {
        let mut session = Session::new(Locale::Chinese, "Stage1");
        session.unlocked.insert("CG/caoyuan".into());
        session
            .unlocked
            .insert("Achievement/ACH_BROOCH_FOUND".into());
        session.unlocked.insert("Achievement/ACH_CH1_CLEAR".into());
        assert_eq!(
            session_achievement_ids(&session),
            vec!["ACH_BROOCH_FOUND", "ACH_CH1_CLEAR"]
        );
    }




    #[test]
    fn gallery_session_merges_global_preferences_unlocks_across_new_games() {
        let dir = std::env::temp_dir().join(format!(
            "mn_adv-gallery-prefs-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let store = SaveStore { root: Some(dir.clone()) };
        let library = GameLibrary::default();

        let mut session = Session::new(Locale::Chinese, "Stage1");
        session.unlocked.extend([
            "CG/classroom".into(),
            "BGM/草原之心".into(),
            "CG/majiu1".into(),
            "Tips/001".into(),
            "Achievement/ACH_CH1_CLEAR".into(),
        ]);

        let mut app = App::new();
        app.insert_resource(session);
        app.insert_resource(library);
        app.insert_resource(Preferences::default());
        app.insert_resource(SaveStore { root: Some(dir.clone()) });
        app.add_systems(Update, sync_gallery_unlocks);
        app.update();

        let persisted = store.load_preferences();
        assert!(persisted.unlocked_gallery.contains("CG/classroom"));
        assert!(persisted.unlocked_gallery.contains("BGM/草原之心"));
        assert!(!persisted.unlocked_gallery.contains("CG/majiu1"));
        assert!(!persisted.unlocked_gallery.contains("Tips/001"));
        assert!(!persisted.unlocked_gallery.contains("Achievement/ACH_CH1_CLEAR"));

        // Simulating returning to Title with no quick save at all.
        let fresh_title = Session::new(Locale::Japanese, "Stage1");
        let lib_after = GameLibrary::default();
        let merged = gallery_session(&AppState::Title, &store, &fresh_title, &persisted);
        assert_eq!(merged.locale, Locale::Japanese);
        assert!(cg_is_unlocked(&merged, &lib_after, "CG/classroom"));
        assert!(bgm_is_unlocked(&merged, &lib_after, "草原之心"));
        assert!(!cg_is_unlocked(&merged, &lib_after, "CG/majiu1"));

        let _ = std::fs::remove_dir_all(&dir);
    }


    #[test]
    fn cyrillic_save_notifications_and_confirmations_have_supported_glyphs() {
        let face = ttf_parser::Face::parse(CYRILLIC_FONT_BYTES(), 0).unwrap();
        let locale = Locale::MongolianCyrillic;
        let mut labels = vec![
            confirmation_message(locale, ConfirmationAction::ToTitle),
            confirmation_message(locale, ConfirmationAction::OverwriteSave { slot: 1, page: 0 }),
            confirmation_message(locale, ConfirmationAction::OpenStoreUrl),
        ];
        for source in ["快速保存完成", "快速保存失败", "快速读取完成", "读取完成",
            "读取失败", "没有可读取的快速存档", "文字速度（字/秒）",
            "购买后立即解锁本内容，永久持有。", "关闭", "是", "否"] {
            let translated = cyrillic_ui(source);
            assert_ne!(translated, source, "untranslated label: {source}");
            labels.push(translated);
        }
        for label in labels {
            assert!(!label.is_empty());
            for ch in label.chars().filter(|ch| !ch.is_whitespace()) {
                assert!(!('\u{4e00}'..='\u{9fff}').contains(&ch), "Chinese fallback: {label}");
                assert!(face.glyph_index(ch).is_some(), "missing glyph {ch} in {label}");
            }
        }
        for mode in [SaveLoadMode::Save, SaveLoadMode::Load, SaveLoadMode::QuickLoad] {
            let label = cyrillic_image_label(save_load_tab_asset(locale, mode)).unwrap();
            assert!(cyrillic_label_font_size(label, 186.0 * 0.72, 24.0) >= 12.0);
        }
    }

    #[test]
    fn cyrillic_settings_labels_and_options_are_complete_and_fit() {
        let face = ttf_parser::Face::parse(CYRILLIC_FONT_BYTES(), 0).unwrap();
        let check = |label: &str, width: f32, preferred: f32| {
            assert!(!label.chars().any(|ch| ('\u{4e00}'..='\u{9fff}').contains(&ch)), "{label}");
            let units: f32 = label.chars().map(|ch| {
                let glyph = face.glyph_index(ch).unwrap_or_else(|| panic!("missing glyph {ch} in {label}"));
                face.glyph_hor_advance(glyph).unwrap() as f32
            }).sum();
            let size = cyrillic_label_font_size(label, width, preferred);
            assert!(size >= 12.0, "unreadable label: {label}");
            assert!(units / face.units_per_em() as f32 * size <= width + 0.01, "{label}");
        };
        for tab in [SettingsTab::Basic, SettingsTab::Text, SettingsTab::Sound] {
            for (label, _) in cyrillic_settings_labels(tab) { check(label, 200.0, 24.0); }
            let label = cyrillic_image_label(settings_tab_asset(Locale::MongolianCyrillic, tab)).unwrap();
            check(label, 186.0 * 0.72, 24.0);
        }
        check(cyrillic_image_label(settings_return_asset(Locale::MongolianCyrillic)).unwrap(), 134.0, 24.0);
        for dropdown in [SettingsDropdown::WindowMode, SettingsDropdown::Resolution,
            SettingsDropdown::Quality, SettingsDropdown::SkipMode, SettingsDropdown::FontSize] {
            let original = raw_settings_dropdown_options(dropdown, Locale::Chinese, &Preferences::default());
            let translated = settings_dropdown_options(dropdown, Locale::MongolianCyrillic, &Preferences::default());
            assert_eq!(original.len(), translated.len());
            for ((source, _, selected), (label, _, localized_selected)) in original.iter().zip(&translated) {
                assert_eq!(settings_value_label(Locale::MongolianCyrillic, source), label);
                assert_eq!(selected, localized_selected);
                check(label, 215.0, 25.0 * UNITY_UI_SCALE);
                if !matches!(dropdown, SettingsDropdown::Resolution) { assert_ne!(source, label); }
            }
        }
    }



    #[test]
    fn automatic_stage_slots_avoid_explicit_positions_and_ignore_prop_cards() {
        let actor = |id: &str, x: Option<f32>| crate::model::ActorState {
            id: id.into(), appearance: "normal".into(), tint_grey: false,
            tint_rgba: None, position: x.map(|x| [x, 0.0]), scale: 1.0, look_right: None,
        };
        assert_eq!(stage_actor_centers(&[actor("zhaqi", None), actor("xizhonghe", Some(30.0))]), vec![71.0,30.0]);
        assert_eq!(stage_actor_centers(&[actor("zhaqi", None), actor("xizhonghe", Some(45.0))]), vec![71.0,45.0]);
        assert_eq!(stage_actor_centers(&[actor("yujieqing", None), actor("zhaqi", Some(45.0)), actor("xizhonghe", Some(15.0))]), vec![79.0,45.0,15.0]);
        assert_eq!(stage_actor_centers(&[actor("a", None), actor("b", None), actor("c", None)]), vec![21.0,50.0,79.0]);
        assert_eq!(stage_actor_centers(&[actor("a", None), actor("b", None), actor("guanggao", Some(50.0))]), vec![29.0,71.0,50.0]);
    }

    #[test]
    fn finishing_typewriter_updates_body_without_a_session_change() {
        for source in ["点击一次显示整段。", "クリックすると全文を表示します。", "Бүтэн өгүүлбэрийг харуулна."] {
            let mut app = App::new();
            app.insert_resource(TextReveal {
                source: source.into(), visible: 2, ..default()
            }).add_systems(Update, sync_completed_dialogue_text);
            let prefix: String = source.chars().take(2).collect();
            let body = app.world_mut().spawn((BodyText, Text::new(prefix.clone()))).id();
            app.update();
            assert_eq!(app.world().get::<Text>(body).unwrap().0, prefix);
            let mut reveal = app.world_mut().resource_mut::<TextReveal>();
            reveal.visible = reveal.total();
            app.update();
            assert_eq!(app.world().get::<Text>(body).unwrap().0, source);
            assert!(app.world().resource::<TextReveal>().complete());
        }
    }

    #[test]
    fn stage_images_keep_source_aspect_and_prop_top_edge() {
        for scale in [0.5, 0.72, 1.0, 1.4] {
            let slot = Vec2::new(42.0, 80.0) * scale;
            for source in [Vec2::new(801.0, 496.0), Vec2::new(600.0, 1600.0)] {
                let (size, inset) = fitted_stage_image(slot, Some(source), true);
                let ratio = size.x * GAME_REFERENCE_WIDTH / (size.y * GAME_REFERENCE_HEIGHT);
                assert!((ratio - source.x / source.y).abs() < 0.00001);
                assert!(size.x <= slot.x + 0.0001 && size.y <= slot.y + 0.0001);
                assert!((size.y + inset.y - slot.y).abs() < 0.0001);
                assert!((size.x + inset.x * 2.0 - slot.x).abs() < 0.0001);
                assert_eq!(fitted_stage_image(slot, Some(source), false).1.y, 0.0);
            }
        }
    }



    #[test]
    fn teahouse_silhouettes_share_a_headline_and_shoulder_height() {
        // Approximate source rows at crown and shoulder, measured in pixels.
        for (id, source, crown, shoulder) in [
            ("changkeb", Vec2::new(259., 398.), 4., 115.),
            ("changkec", Vec2::new(259., 398.), 4., 115.),
            ("xinke", Vec2::new(960., 1079.), 5., 535.),
        ] {
            let (fit, bottom) = teahouse_fit(id);
            let (size, _) = fitted_stage_image(stage_actor_slot(fit, false), Some(source), false);
            let row = |y: f32| 100. - bottom - size.y * (1. - y / source.y);
            assert!((4.0..11.0).contains(&row(crown)), "{id}");
            assert!((45.0..56.0).contains(&row(shoulder)), "{id}");
            assert!(bottom <= 0.);
        }
        assert_eq!(teahouse_fit("laoban"), (1., 0.));
    }

    #[test]
    fn paired_portraits_keep_headroom_and_comparable_face_scale() {
        // Source canvas, top of visible artwork and approximate eye line.
        let eyes = |id, source: Vec2, top: f32, eye: f32| {
            let slot = stage_actor_slot(portrait_fit(id), false);
            let (size, inset) = fitted_stage_image(slot, Some(source), false);
            assert_eq!(inset.y, 0.0);
            let headroom = 100.0 - size.y * (1.0 - top / source.y);
            assert!((3.0..12.0).contains(&headroom));
            100.0 - size.y * (1.0 - eye / source.y)
        };
        let wu = eyes("wu", Vec2::new(960., 1079.), 21., 320.);
        let elder = eyes("biligema", Vec2::new(2342., 2383.), 188., 1010.);
        assert!(wu < elder && elder - wu < 10.);
        let zhaba = eyes("zhaba", Vec2::new(2342., 2383.), 121., 645.);
        let xiba = eyes("xiba", Vec2::new(960., 1079.), 0., 280.);
        assert!((zhaba - xiba).abs() < 5.);
        assert_eq!(portrait_fit("xizhonghe"), 1.0);
    }

    #[test]
    fn village_silhouettes_keep_headroom_next_to_nephew() {
        let headroom = |id, source: Vec2, top: f32| {
            let slot = stage_actor_slot(portrait_fit(id), false);
            let (size, inset) = fitted_stage_image(slot, Some(source), false);
            assert_eq!(inset.y, 0.0);
            100.0 - size.y * (1.0 - top / source.y)
        };
        let xiao = headroom("xiao", Vec2::new(1344., 1792.), 337.);
        let daniang = headroom("daniang", Vec2::new(960., 1079.), 21.);
        let daye = headroom("daye", Vec2::new(960., 1079.), 1.);
        let changkea = headroom("changkea", Vec2::new(960., 1079.), 10.);
        assert!((14.0..20.0).contains(&daniang), "daniang headroom={daniang}");
        assert!((daniang - xiao).abs() < 4.0, "daniang={daniang}, xiao={xiao}");
        assert!((15.0..21.0).contains(&daye), "daye headroom={daye}");
        assert!((10.0..16.0).contains(&changkea), "changkea headroom={changkea}");
    }

    #[test]
    fn choice_buttons_survive_unrelated_session_updates_but_refresh_localized_content() {
        let mut session = Session::default();
        let mut prefs = Preferences::default();
        session.choices.push(crate::model::ChoiceState {
            text: "回答".into(), target: ".answer".into(), source_line: Some(10),
        });
        let original = choice_presentation_key(&session, &prefs);
        session.wait_remaining = 0.5;
        session.pending_bgm = Some("music".into());
        session.visual_revision += 1;
        assert_eq!(original, choice_presentation_key(&session, &prefs));
        session.locale = Locale::Japanese;
        assert_ne!(original, choice_presentation_key(&session, &prefs));
        let localized = choice_presentation_key(&session, &prefs);
        session.choices[0].text = "答える".into();
        assert_ne!(localized, choice_presentation_key(&session, &prefs));
        let translated = choice_presentation_key(&session, &prefs);
        session.choices[0].target = ".different".into();
        assert_ne!(translated, choice_presentation_key(&session, &prefs));
        let targeted = choice_presentation_key(&session, &prefs);
        prefs.font_size_index = (prefs.font_size_index + 1) % 4;
        assert_ne!(targeted, choice_presentation_key(&session, &prefs));
    }


    #[test]
    fn reviewed_vertical_choices_fit_compact_cards_without_reflow_or_truncation() {
        for width in [112.0, 158.0, 197.0, 320.0] {
            let slices = vertical_choice_frame_slices(width);
            assert_eq!(slices.len(), 9);
            assert_eq!(slices[0].1.size(), Vec2::new(32.0, 36.0));
            assert_eq!(slices[8].1.size(), Vec2::new(32.0, 36.0));
            let area: f32 = slices.iter().map(|(_, rect)| rect.width() * rect.height()).sum();
            assert!((area - width * VERTICAL_CHOICE_HEIGHT).abs() < 0.01);
            for (i, (_, a)) in slices.iter().enumerate() {
                for (_, b) in slices.iter().skip(i + 1) {
                    assert!(a.max.x <= b.min.x || b.max.x <= a.min.x || a.max.y <= b.min.y || b.max.y <= a.min.y);
                }
            }
        }
        let short = vertical_choice_layout("ᠮᠣᠩᠭᠣᠯ", 1);
        assert_eq!(short.width, 112.0);
        assert!(short.body_height < VERTICAL_CHOICE_COLUMN_HEIGHT);
        for font_index in 0..4 {
            let pair = ["ᠮᠣᠩᠭᠣᠯ", "ᠰᠠᠢᠨ ᠪᠠᠢᠨ᠎ᠠ ᠤᠤ᠃"];
            let widest = pair.iter().map(|text| vertical_choice_layout(text, font_index).width).fold(0.0_f32, f32::max);
            assert_eq!(vertical_choice_group_width(pair.into_iter(), font_index), widest);
            assert_eq!(vertical_choice_group_width(pair.into_iter().rev(), font_index), widest);
        }
        assert_ne!(vertical_choice_color(Interaction::None), vertical_choice_color(Interaction::Hovered));
        assert_ne!(vertical_choice_color(Interaction::Hovered), vertical_choice_color(Interaction::Pressed));
    }

    #[test]
    fn choice_cards_share_dialogue_art_and_keep_a_light_paper_background() {
        assert!(!choice_uses_vertical_text("坦白说出自己是神父带来的"));
        assert!(choice_uses_vertical_text("ᠮᠣᠩᠭᠣᠯ"));
        assert_eq!(CHOICE_FRAME, "assets/ui/A2.png");
        let normal = choice_frame_color(Interaction::None).to_srgba();
        let hovered = choice_frame_color(Interaction::Hovered).to_srgba();
        let pressed = choice_frame_color(Interaction::Pressed).to_srgba();
        assert!(normal.red > 0.99 && normal.green > 0.99 && normal.blue > 0.99);
        assert!(normal.alpha >= 0.9 && hovered.alpha == 1.0);
        assert!(pressed.red < hovered.red && pressed.red > 0.7);
        assert_eq!(dialogue_text_color(false), Color::srgb(0.149, 0.333, 0.608));
    }



    #[test]
    fn reviewed_japanese_speaker_readings_fit_the_name_frame() {
        let library = GameLibrary::default();
        let font = ttf_parser::Face::parse(game_asset_bytes!("assets/fonts/NotoSansSC-Regular.otf", "../../../examples/mongolian-wind-demo/assets/fonts/NotoSansSC-Regular.otf"), 0).unwrap();
        for ((locale, _), name) in &library.character_names {
            if *locale != Locale::Japanese { continue; }
            for index in 0..4 {
                let size = fitted_speaker_font_size(*locale, name, index);
                let units: f32 = name.chars().map(|ch| font.glyph_hor_advance(font.glyph_index(ch).unwrap()).unwrap() as f32).sum();
                assert!(units * size / font.units_per_em() as f32 <= 357.4 * UNITY_UI_SCALE, "{name}");
            }
        }
        assert_eq!(fitted_speaker_font_size(Locale::Japanese, "ナラ", 2), speaker_font_size(2) * UNITY_UI_SCALE);
    }

    #[test]
    fn toast_font_spans_are_children_of_text_and_participate_in_fade() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()));
        app.init_asset::<Image>().init_asset::<Font>();
        let assets = app.world().resource::<AssetServer>().clone();
        let mut queue = bevy::ecs::world::CommandQueue::default();
        spawn_toast(&mut Commands::new(&mut queue, app.world()), &assets,
            Locale::MongolianCyrillic, ToastRequest::info("ӨҮөү 毕力格玛"));
        queue.apply(app.world_mut());
        let spans = app.world_mut().query_filtered::<(Entity, &ChildOf, &TextSpan), With<ToastText>>()
            .iter(app.world()).map(|(e, p, text)| (e, p.parent(), text.0.clone())).collect::<Vec<_>>();
        assert!(spans.len() >= 2);
        for (entity, parent, _) in spans {
            assert!(app.world().get::<Text>(parent).is_some(), "TextSpan must belong to a Text root, not the toast frame");
            assert!(app.world().get::<TextColor>(entity).is_some());
        }
    }


    #[test]
    fn glossary_notifications_localize_and_batch_without_preview_spam() {
        let library = GameLibrary::default();
        let ids = vec!["001".to_string(), "002".to_string(), "003".to_string()];
        for locale in [Locale::Chinese, Locale::TraditionalChinese, Locale::Japanese,
            Locale::Mongolian, Locale::MongolianCyrillic] {
            let notice = tip_unlock_notice(locale, &library, &ids).unwrap();
            if locale == Locale::Japanese {
                assert!(notice.text.starts_with("用語集に「"));
                assert!(notice.text.ends_with("ほか1件を追加しました"));
                assert!(!notice.text.contains("解放"));
            } else if locale == Locale::Mongolian {
                assert_eq!(notice.text, "ᠨᠡᠭᠡᠭᠡᠭᠰᠡᠨ");
                assert_eq!(notice.mongolian_entry_numbers.as_deref(), Some("No. 1, No. 2 (+1)"));
            } else {
                assert!(notice.text.ends_with("(+1)"));
            }
            if locale == Locale::Mongolian { assert_eq!(notice.font_override, None); }
        }
        assert!(tip_unlock_notice(Locale::Chinese, &library, &["missing".to_string()]).is_none());
        assert_eq!(tip_unlock_notice(Locale::Japanese, &library, &["019".into()]).unwrap().text,
            "用語集に「ビリグマー」を追加しました");
        let mut session = Session::default();
        unlock_all_tips(&mut session, &library);
        assert!(session.pending_tip_notifications.is_empty());
        session.pending_tip_notifications.push("001".into());
        let mut rollback = RollbackHistory::default();
        push_rollback_snapshot(&mut rollback, &session);
        assert!(rollback.snapshots.back().unwrap().pending_tip_notifications.is_empty());
    }

    #[test]
    fn export_real_double_tip_unlock_checkpoint_when_requested() {
        let Ok(path) = std::env::var("MN_ADV_TOAST_QA_DIR") else { return; };
        let library = GameLibrary::default();
        let mut session = Session::new(Locale::Mongolian, "Stage1");
        for _ in 0..1000 {
            session.wait_remaining = 0.;
            // The UI drains this transient queue every frame in normal play.
            session.pending_tip_notifications.clear();
            let before = session.clone();
            session.advance(&library);
            assert!(!session.finished && session.choices.is_empty());
            if session.pending_tip_notifications == ["005", "022"] {
                assert!(!before.unlocked.contains("Tips/005") && !before.unlocked.contains("Tips/022"));
                let root = std::path::Path::new(&path);
                std::fs::write(root.join("before-005-025.json"), serde_json::to_vec_pretty(&before).unwrap()).unwrap();
                std::fs::write(root.join("after-005-025.json"), serde_json::to_vec_pretty(&session).unwrap()).unwrap();
                return;
            }
        }
        panic!("Did not reach the actual adjacent 005/022 unlock commands");
    }

    #[test]
    fn native_tip_unlocks_queue_one_number_per_card_in_script_order() {
        let library = GameLibrary::default();
        let ids = vec!["005".into(), "022".into(), "005".into(), "missing".into(), "019".into()];
        let requests = tip_unlock_notices(Locale::Mongolian, &library, &ids);
        assert_eq!(requests.len(), 3);
        assert_eq!(requests.iter().map(|r| r.mongolian_entry_numbers.as_deref().unwrap()).collect::<Vec<_>>(),
            vec!["No. 5", "No. 22", "No. 19"]);
        assert!(requests.iter().all(|r| r.text == "ᠨᠡᠭᠡᠭᠡᠭᠰᠡᠨ" && r.duration == TOAST_DEFAULT_DURATION));
        assert!(tip_unlock_notices(Locale::Mongolian, &library, &[]).is_empty());
        assert!(tip_unlock_notices(Locale::Mongolian, &library, &["missing".into()]).is_empty());
        for locale in [Locale::Chinese, Locale::Japanese, Locale::MongolianCyrillic, Locale::English, Locale::Russian] {
            let ids = vec!["005".into(), "022".into()];
            let expected = tip_unlock_notice(locale, &library, &ids).unwrap();
            let actual = tip_unlock_notices(locale, &library, &ids);
            assert_eq!(actual.len(), 1);
            assert_eq!(actual[0].text, expected.text);
            assert!(actual[0].mongolian_entry_numbers.is_none());
        }
    }

    #[test]
    fn native_tip_notification_system_preserves_shared_toast_fifo_and_unlock_data() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()));
        app.init_asset::<Image>().init_asset::<Font>();
        app.init_resource::<ToastQueue>().add_message::<ToastRequest>();
        let mut session = Session::new(Locale::Mongolian, "Stage1");
        session.unlocked.extend(["Tips/005".into(), "Tips/022".into()]);
        session.pending_tip_notifications = vec!["005".into(), "022".into()];
        let unlocked = session.unlocked.clone();
        app.insert_resource(session).insert_resource(GameLibrary::default());
        app.add_systems(Update, (sync_tip_notifications, show_toasts).chain());
        for expected in ["No.\n5", "No.\n22"] {
            app.update();
            let world = app.world_mut();
            let active = world.query_filtered::<Entity, With<ToastRoot>>().iter(world).collect::<Vec<_>>();
            assert_eq!(active.len(), 1);
            let numbers = world.query_filtered::<&Text, With<ToastText>>().iter(world)
                .filter(|t| t.0.starts_with("No.")).map(|t| t.0.clone()).collect::<Vec<_>>();
            assert_eq!(numbers, vec![expected.to_string()]);
            // While a card is still visible, another update cannot spawn or
            // consume the following entry. Simulate expiry only after checking.
            app.update();
            let world = app.world_mut();
            assert_eq!(world.resource::<Session>().unlocked, unlocked);
            assert!(world.resource::<Session>().pending_tip_notifications.is_empty());
            assert_eq!(world.query_filtered::<Entity, With<ToastRoot>>().iter(world).count(), 1);
            world.despawn(active[0]);
        }
        app.update();
        let world = app.world_mut();
        assert!(world.resource::<ToastQueue>().0.is_empty());
        assert_eq!(world.query_filtered::<Entity, With<ToastRoot>>().iter(world).count(), 0);
    }

    #[test]
    fn mongolian_glossary_notice_has_vertical_ink_and_separate_readable_numbers() {
        let library = GameLibrary::default();
        let request = tip_unlock_notice(Locale::Mongolian, &library, &["021".into(), "019".into(), "001".into()]).unwrap();
        assert_eq!(request.mongolian_entry_numbers.as_deref(), Some("No. 21, No. 19 (+1)"));
        let face = ttf_parser::Face::parse(MONGOLIAN_UI_FONT_BYTES(), 0).unwrap();
        assert!(request.text.chars().all(|ch| face.glyph_index(ch).is_some()));
        assert!(!request.text.chars().any(|ch| ('\u{4e00}'..='\u{9fff}').contains(&ch)));
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()));
        app.init_asset::<Image>().init_asset::<Font>();
        let assets = app.world().resource::<AssetServer>().clone();
        let mut queue = bevy::ecs::world::CommandQueue::default();
        spawn_toast(&mut Commands::new(&mut queue, app.world()), &assets, Locale::Mongolian, request);
        queue.apply(app.world_mut());
        let texts = app.world_mut().query_filtered::<(&Text, &TextFont, Option<&UiTransform>), With<ToastText>>()
            .iter(app.world()).map(|(text, font, transform)| (text.0.clone(), font.font_size, transform.copied())).collect::<Vec<_>>();
        assert_eq!(texts.len(), 2);
        let label = texts.iter().find(|(text, _, _)| text == "ᠨᠡᠭᠡᠭᠡᠭᠰᠡᠨ").unwrap();
        assert_eq!(label.2.unwrap().rotation, Rot2::degrees(90.0));
        let width = mongolian_column_usable_height(MONGOLIAN_TOAST_COLUMN_HEIGHT);
        let ink = mongolian_text_ink_metrics(&label.0, label.1, MONGOLIAN_UI_FONT_BYTES()).unwrap();
        assert!(ink.ink_max_px <= width + 0.01);
        let numbers = texts.iter().find(|(text, _, _)| text.starts_with("No.\n21")).unwrap();
        assert_eq!(numbers.0, "No.\n21\nNo.\n19\n(+1)");
        assert_eq!(numbers.2.unwrap_or(UiTransform::IDENTITY).rotation,
            UiTransform::IDENTITY.rotation, "Entry numbers must not be rotated");
        let card = app.world_mut().query_filtered::<&Node, With<ToastRoot>>()
            .single(app.world()).unwrap();
        assert_eq!(card.right, px(TOAST_RIGHT * UNITY_UI_SCALE));
        assert_eq!(card.width, px(MONGOLIAN_NAME_PANEL_WIDTH));
        assert_eq!(card.flex_direction, FlexDirection::Column);
        assert_eq!(card.row_gap, px(8.0));
        assert_eq!(card.height, px(268.0));
        let (node, image, transform) = app.world_mut().query_filtered::<(&Node, &ImageNode, &UiTransform), With<MongolianToastFrame>>()
            .single(app.world()).unwrap();
        assert_eq!(node.width, px(268.0));
        assert_eq!(node.height, px(MONGOLIAN_NAME_PANEL_WIDTH));
        assert_eq!(transform.rotation, Rot2::degrees(90.0));
        assert!(matches!(image.image_mode, NodeImageMode::Sliced(_)));
        assert_eq!(image.image, assets.load::<Image>("assets/ui/A2.png"));
        assert_eq!(image.color.alpha(), 0.0);
        let world = app.world_mut();
        let toast = world.query_filtered::<Entity, With<ToastRoot>>().single(world).unwrap();
        let children = world.get::<Children>(toast).unwrap();
        // Artwork is absolute; the following flow child must be the entry ID.
        assert!(world.get::<MongolianToastFrame>(children[0]).is_some());
        assert_eq!(world.get::<Text>(children[1]).unwrap().0, "No.\n21\nNo.\n19\n(+1)");
        assert!(world.get::<Text>(children[2]).is_none(), "The label's rotated column follows the numbers");
    }

    #[test]
    fn mongolian_glossary_number_stack_keeps_single_and_batched_ids_readable() {
        assert_eq!(mongolian_glossary_number_stack("No. 22"), "No.\n22");
        assert_eq!(mongolian_glossary_number_stack("No. 40, No. 46"), "No.\n40\nNo.\n46");
        assert_eq!(mongolian_glossary_number_stack("No. 1, No. 2 (+51)"), "No.\n1\nNo.\n2\n(+51)");
        assert_eq!(mongolian_glossary_number_stack(""), "");
        let library = GameLibrary::default();
        for locale in [Locale::Chinese, Locale::Japanese, Locale::MongolianCyrillic] {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
                .init_asset::<Image>().init_asset::<Font>();
            let assets = app.world().resource::<AssetServer>().clone();
            let request = tip_unlock_notice(locale, &library, &["019".into()]).unwrap();
            spawn_toast(&mut app.world_mut().commands(), &assets, locale, request);
            app.world_mut().flush();
            let card = app.world_mut().query_filtered::<&Node, With<ToastRoot>>()
                .single(app.world()).unwrap();
            assert_eq!(card.width, px(TOAST_WIDTH * UNITY_UI_SCALE));
            assert_eq!(card.flex_direction, FlexDirection::Row);
        }
    }

    #[test]
    fn save_load_tabs_reserve_controller_focus_clearance_inside_reference_stage() {
        let outline = 3.0 + 3.0; // controller.rs: width + offset, reference-stage pixels
        for (width, height) in RESOLUTIONS {
            let scale = (width as f32 / 1280.0).min(height as f32 / 720.0);
            let top = SAVELOAD_NAVIGATION_TOP * UNITY_UI_SCALE;
            let bottom = (SAVELOAD_NAVIGATION_TOP + SAVELOAD_NAVIGATION_HEIGHT) * UNITY_UI_SCALE;
            assert!((top - outline) * scale >= 0.0);
            assert!((bottom + outline) * scale <= SAVELOAD_GRID_TOP * UNITY_UI_SCALE * scale + 0.01);
        }
    }

    #[test]
    fn music_gallery_states_keep_blue_ink_legible_on_light_paper() {
        for state in [Interaction::None, Interaction::Hovered, Interaction::Pressed] {
            for active in [false, true] {
                let color = bgm_gallery_row_color(state, active).to_srgba();
                assert!(color.blue > color.red, "Music states must stay in the blue palette");
                assert!(color.red >= 0.65, "Keep blue lettering legible even while pressed");
            }
        }
    }

    #[test]
    fn music_gallery_long_titles_fit_without_changing_panel_dimensions() {
        assert_eq!(bgm_gallery_name_size("草原之心", 490.0, 28.0), 28.0);
        assert!(bgm_gallery_name_size(&"长曲目名称".repeat(6), 370.0, 19.0) < 19.0);
        assert!(bgm_gallery_name_size("", 370.0, 19.0).is_finite());
    }



    #[test]
    fn gameplay_keyboard_bindings_include_unity_defaults() {
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::NumpadEnter);
        assert!(key_just_pressed(&keys, &CONTINUE_KEYS));
        assert!(!key_just_pressed(&keys, &PAUSE_KEYS));

        keys.clear();
        keys.press(KeyCode::Backspace);
        assert!(key_just_pressed(&keys, &PAUSE_KEYS));
        assert!(!key_just_pressed(&keys, &CONTINUE_KEYS));

        keys.clear();
        keys.press(KeyCode::Space);
        assert!(key_pressed(&keys, &FAST_FORWARD_KEYS));
    }

    #[test]
    fn gameplay_control_toggles_match_session_state() {
        assert!(control_toggle_active(
            Some(ControlToggle::Auto),
            true,
            false
        ));
        assert!(!control_toggle_active(
            Some(ControlToggle::Auto),
            false,
            true
        ));
        assert!(control_toggle_active(
            Some(ControlToggle::Skip),
            false,
            true
        ));
        assert!(!control_toggle_active(None, true, true));

        let mut session = Session::new(Locale::Chinese, "Stage1");
        toggle_playback_control(&mut session, ControlToggle::Auto);
        assert!(session.auto && !session.skip);
        toggle_playback_control(&mut session, ControlToggle::Skip);
        assert!(!session.auto && session.skip);

        let active = control_image_tint(true, false).to_srgba();
        assert_eq!(active.red, active.green);
        assert_eq!(active.green, active.blue);
        assert_ne!(active, Color::srgb(1.0, 0.0, 0.0).to_srgba());

        assert_eq!(control_seam_overlap(GAME_CONTROL_ACTIONS[0].action), 0.0);
        assert!(
            GAME_CONTROL_ACTIONS[1..]
                .iter()
                .all(|spec| control_seam_overlap(spec.action) > 0.0)
        );
    }

    #[test]
    fn system_ui_selects_the_active_locale() {
        assert_eq!(ui(Locale::Chinese, "设置", "設定", "ᠲᠣᠬᠢᠷᠠᠭ᠎ᠠ"), "设置");
        assert_eq!(ui(Locale::Japanese, "设置", "設定", "ᠲᠣᠬᠢᠷᠠᠭ᠎ᠠ"), "設定");
        assert_eq!(
            ui(Locale::Mongolian, "设置", "設定", "ᠲᠣᠬᠢᠷᠠᠭ᠎ᠠ"),
            "ᠲᠣᠬᠢᠷᠠᠭ᠎ᠠ"
        );
    }

    #[test]
    fn mongolian_columns_flow_top_to_bottom_then_left_to_right() {
        assert_eq!(
            mongolian_columns("ABCD EFGH IJ", 4),
            vec!["ABCD", "EFGH", "IJ"]
        );
        assert_eq!(mongolian_columns("ABCDEFGHIJ", 4), vec!["ABCDEFGHIJ"]);
        assert_eq!(mongolian_columns("ABCD\nEF", 8), vec!["ABCD", "EF"]);
    }

    #[test]
    fn mongolian_suffix_wrap_matches_the_reported_manuscript_line() {
        let source = "ᠪᠢᠯᠢᠭᠡᠮ᠎ᠠ ᠨᠠᠰᠤᠲᠠᠨ ᠤ ᠨᠢᠳᠦ ᠨᠢ ᠭᠢᠯᠠᠯᠵᠠᠵᠤ᠂ ᠶᠠᠭ ᠯᠡ ᠡᠷᠲᠡᠨ ᠡᠳᠦᠭᠡ ᠶᠢᠨ ᠨᠢᠭᠤᠴᠠ ᠶᠢ ᠵᠠᠳᠠᠯᠠᠬᠤ ᠮᠡᠲᠦ ᠬᠠᠷᠠᠬᠳᠠᠨ᠎ᠠ᠃";
        let columns = mongolian_dialogue_columns(source);
        assert!(columns.iter().any(|c| c.source.contains("ᠨᠢᠭᠤᠴᠠ ᠶᠢ")));
        assert!(columns.iter().any(|c| c.source.contains("ᠨᠢᠳᠦ ᠨᠢ")));
        assert!(columns.iter().any(|c| c.source.contains("ᠶᠠᠭ ᠯᠡ")));
        assert!(!columns.iter().any(|c| c.source.starts_with("ᠶᠢ ")));
        for text in ["ᠡᠨᠡ 《ᠳᠦᠷᠪᠡᠨ ᠬᠦᠯᠦᠭ》 ᠤᠨ ᠲᠡᠷᠢᠭᠦᠨ", "《ᠲᠥᠪ ᠢ ᠬᠥᠮᠦᠵᠢᠭᠦᠯᠬᠦ ᠲᠠᠩᠬᠢᠮ》 ᠤᠨ ᠨᠡᠷ᠎ᠡ"] {
            let cols = mongolian_dialogue_columns(text);
            assert!(cols.iter().all(|c| !c.cjk));
            assert!(cols.iter().any(|c| c.source.contains("》 ᠤᠨ")));
        }
        assert!(mongolian_dialogue_columns("《中文书名》").iter().all(|c| c.cjk));
        // Test both the real metric path and the invalid-font fallback.
        for bytes in [MONGOLIAN_WHITE_FONT_BYTES(), &[][..]] {
            for width in [20., 88., 108., 144.66667, 210., 508.] {
                let cols = mongolian_columns_by_width_for_font(source, 27., width, 7, bytes);
                assert_eq!(cols.join("").matches('\u{202f}').count(), source.matches('\u{202f}').count());
                assert!(cols.iter().any(|c| c.contains("ᠨᠢᠭᠤᠴᠠ ᠶᠢ")));
            }
        }
        let pages = mongolian_dialogue_pages(&source.repeat(10));
        for page in pages {
            let once = mongolian_dialogue_columns(&page);
            let twice = mongolian_dialogue_columns(&once.iter().map(|c| c.source.as_str()).collect::<Vec<_>>().join("\n"));
            assert_eq!(once, twice);
        }
    }


    #[test]
    fn mongolian_quoted_particle_is_not_a_final_column_or_page_starter() {
        let source = "《ᠤᠷᠤᠰᠬᠠᠯ ᠤᠰᠤ》 ᠨᠢ ᠬᠠᠮᠢᠭ᠎ᠠ ᠪᠠᠢᠨ᠎ᠠ?";
        for size in [16., 20., 23., 24., 25., 27.] {
            for width in [40., 88., 108., 144.66667, 210., 508.] {
                let columns = mongolian_columns_by_width_for_font(source, size, width, 13, MONGOLIAN_WHITE_FONT_BYTES());
                assert!(columns.iter().any(|c| c.contains("ᠤᠰᠤ》 ᠨᠢ")));
                assert!(columns.iter().all(|c| !c.starts_with("ᠨᠢ")));
            }
        }
        for page in mongolian_dialogue_pages(&format!("{source} ").repeat(50)) {
            for column in mongolian_dialogue_columns(&page) {
                assert!(!column.source.starts_with("ᠨᠢ"));
                if column.source.contains("ᠨᠢ") { assert!(column.source.contains("ᠤᠰᠤ》 ᠨᠢ")); }
            }
        }
        let library = GameLibrary::default();
        let mut session = Session::new(Locale::Mongolian, "stage3");
        initialize_story_presentation(&mut session, &library);
        for advances in 0..2000 {
            if session.text.contains("ᠤᠰᠤ》 ᠨᠢ") {
                if let Ok(path) = std::env::var("MN_ADV_SPACING_QA_DIR") {
                    std::fs::write(std::path::Path::new(&path).join("quoted-particle-scene.json"),
                        serde_json::to_vec_pretty(&serde_json::json!({"script": "stage3", "advances": advances, "text": session.text})).unwrap()).unwrap();
                }
                return;
            }
            session.wait_remaining = 0.;
            if session.choices.is_empty() { session.advance(&library); }
            else { session.choose(0, &library); }
            if session.finished { break; }
        }
        panic!("could not reach the quoted-title particle scene");
    }


    #[test]
    fn mongolian_spacing_qa_locates_real_played_screenshot_scenes() {
        let library = GameLibrary::default();
        let mut session = Session::new(Locale::Mongolian, "Stage1");
        initialize_story_presentation(&mut session, &library);
        let mut cases = Vec::new();
        let mut found_suffix = false;
        let mut found_name = false;
        for advances in 0..2000 {
            if !found_suffix && session.text.contains("ᠨᠢᠭᠤᠴᠠ ᠶᠢ") {
                cases.push(("reported-suffix", advances)); found_suffix = true;
            }
            if !found_name && session.speaker.as_deref() == Some(library.speaker_name(Locale::Mongolian, "gongwang").as_str()) {
                cases.push(("reported-name", advances)); found_name = true;
            }
            if found_suffix && found_name { break; }
            session.wait_remaining = 0.;
            if session.choices.is_empty() { session.advance(&library); }
            else { session.choose(0, &library); }
            if session.finished { break; }
        }
        assert!(found_suffix && found_name, "must reach both reported scenes: {cases:?}");
        if let Ok(path) = std::env::var("MN_ADV_SPACING_QA_DIR") {
            std::fs::write(std::path::Path::new(&path).join("scene-advances.json"), serde_json::to_vec_pretty(&cases).unwrap()).unwrap();
        }
    }

    #[test]
    fn legacy_pua_dialogue_uses_shaped_ink_bounds_for_column_breaks() {
        let source = "\u{e2f1}\u{e26c}\u{e327}\u{e2ea}\u{e26c}\u{e301}\u{e27b} \u{e295}\u{e327}\u{e2fb}\u{e29e}\u{e2eb}\u{e275}  \u{e266}\u{e2ec}\u{e291}\u{e2fb}\u{e31d}\u{e26c}\u{e320}\u{e268}";
        let columns = mongolian_columns_by_width(
            source,
            30.0,
            mongolian_column_usable_height(MONGOLIAN_COLUMN_HEIGHT),
            13,
        );
        assert_eq!(columns.len(), 3);
        assert_eq!(
            columns.join(" ").split_whitespace().collect::<Vec<_>>(),
            source.split_whitespace().collect::<Vec<_>>()
        );
        // Oversized individual words are preserved, then fitted per column by
        // `spawn_mongolian_columns_for_font` rather than being split mid-word.
        assert!(columns.iter().all(|column| !column.contains(' ')));
    }


    #[test]
    fn standard_unicode_mongolian_is_contextually_shaped_before_measurement() {
        let source = "ᠶᠠᠪᠤᠭᠳᠠᠬᠤ";
        let metrics = mongolian_text_ink_metrics(source, 27.0, MONGOLIAN_WHITE_FONT_BYTES())
            .expect("Unicode Mongolian must be shaped by HarfRust");
        assert!(metrics.glyph_count > 0);
        assert!(metrics.ink_length_px > 0.0);
        assert!(metrics.ink_max_px <= metrics.advance_px + 5.0);

        let font = harfrust::FontRef::new(MONGOLIAN_WHITE_FONT_BYTES()).unwrap();
        let shaper_data = harfrust::ShaperData::new(&font);
        let shaper = shaper_data.shaper(&font).build();
        let mut buffer = harfrust::UnicodeBuffer::new();
        buffer.push_str(source);
        buffer.guess_segment_properties();
        let shaped = shaper.shape(buffer, &[]);
        assert!(
            shaped.glyph_infos().iter().all(|glyph| glyph.glyph_id != 0),
            "the Unicode dialogue must not rasterize .notdef boxes"
        );
    }

    #[test]
    fn vertical_mongolian_transform_keeps_glyphs_facing_the_pdf_direction() {
        let origin = vertical_glyph_point(0.0, 0.0, 0.0, 0.0, -10.0, -20.0, 1.0, 2.0);
        let font_right = vertical_glyph_point(0.0, 5.0, 0.0, 0.0, -10.0, -20.0, 1.0, 2.0);
        let next_character = vertical_glyph_point(5.0, 0.0, 0.0, 0.0, -10.0, -20.0, 1.0, 2.0);

        assert!(font_right.0 > origin.0, "font Y must point to screen-right");
        assert_eq!(font_right.1, origin.1);
        assert_eq!(next_character.0, origin.0);
        assert!(
            next_character.1 > origin.1,
            "horizontal advance must flow from top to bottom"
        );
    }

    #[test]
    fn seamless_mongolian_raster_has_no_transparent_join_rows() {
        let (image, size) = rasterize_mongolian_column("ᠬᠣᠩᠬᠣ", 27.0)
            .expect("Unicode Mongolian column must rasterize");
        let data = image.data.expect("generated image keeps its pixel data");
        let width = size.x as usize;
        let height = size.y as usize;
        let occupied_rows = (0..height)
            .map(|y| {
                (0..width)
                    .map(|x| data[(y * width + x) * 4 + 3])
                    .max()
                    .unwrap_or(0)
            })
            .collect::<Vec<_>>();
        let first = occupied_rows.iter().position(|alpha| *alpha > 0).unwrap();
        let last = occupied_rows.iter().rposition(|alpha| *alpha > 0).unwrap();
        assert!(
            occupied_rows[first..=last].iter().all(|alpha| *alpha > 0),
            "a connected Mongolian word contains a transparent internal row"
        );
    }
}

#[cfg(test)]
mod english_ui_integration_tests {
    use super::*;

    #[test]
    fn latin_and_cyrillic_glossary_headers_fit_on_one_line() {
        let library = GameLibrary::default();
        let face = ttf_parser::Face::parse(CYRILLIC_FONT_BYTES(), 0).unwrap();
        for locale in [Locale::English, Locale::Russian, Locale::MongolianCyrillic] {
            for tip in library.tips(locale) {
                if locale.uses_reviewed_chapter() && reviewed_display_font(locale, &tip.title) != CYRILLIC_FONT { continue; }
                let units: f32 = tip.title.chars().filter_map(|ch| face.glyph_index(ch))
                    .filter_map(|id| face.glyph_hor_advance(id)).map(|n| n as f32).sum();
                let width = units / face.units_per_em() as f32 * standard_tip_title_font_size(locale, &tip.title);
                assert!(width <= STANDARD_TIP_TITLE_WIDTH * UNITY_UI_SCALE * 0.901,
                    "title does not fit: {:?} {}", locale, tip.title);
            }
        }
        let long = library.tip(Locale::MongolianCyrillic, "050").unwrap();
        assert!(standard_tip_title_font_size(Locale::MongolianCyrillic, &long.title) < 65.0 * UNITY_UI_SCALE);
    }


    #[test]
    fn loading_a_choice_checkpoint_never_skips_the_player_decision() {
        let library = GameLibrary::default();
        for locale in [Locale::Chinese, Locale::TraditionalChinese, Locale::Japanese,
                       Locale::English, Locale::Mongolian, Locale::MongolianCyrillic] {
            let mut session = Session::new(locale, "Stage1");
            for _ in 0..2000 {
                session.wait_remaining = 0.0;
                if !session.choices.is_empty() { break; }
                session.advance(&library);
            }
            assert!(!session.choices.is_empty());
            let before = serde_json::to_value(&session).unwrap();
            initialize_story_presentation(&mut session, &library);
            assert_eq!(serde_json::to_value(&session).unwrap(), before);
        }
        let mut fresh = Session::new(Locale::English, "Stage1");
        initialize_story_presentation(&mut fresh, &library);
        assert!(fresh.ip > 0);
    }

    #[test]
    fn english_settings_and_menu_use_reviewed_copy_and_latin_font() {
        let prefs = Preferences { locale: Locale::English, locale_selected: true, ..default() };
        for (source, expected) in [("新游戏", "New Game"), ("保存", "Save"),
            ("对话记录", "Dialogue History"), ("设置", "Settings")] {
            assert_eq!(ui(Locale::English, source, "", ""), expected);
        }
        assert_eq!(ui_font(Locale::English), CYRILLIC_FONT);
        assert_eq!(dialogue_font(Locale::English), CYRILLIC_FONT);
        assert!(settings_dropdown_options(SettingsDropdown::Locale, Locale::English, &prefs)
            .iter().any(|(label, action, selected)| label == "English" && *selected
                && matches!(action, UiAction::SelectLocale(Locale::English))));
        for tab in [SettingsTab::Basic, SettingsTab::Text, SettingsTab::Sound] {
            for (label, _) in english_settings_labels(tab) {
                assert!(label.is_ascii(), "{label}");
            }
        }
        assert_eq!(english_image_label("assets/ui/A27.png"), Some("Quick Load"));
        assert_eq!(english_image_label("assets/ui/A33.png"), Some("Music Gallery"));
        let size = fitted_speaker_font_size(Locale::English, "Another Middle-Aged Man", 3);
        assert!(size < speaker_font_size(3) * UNITY_UI_SCALE);
    }

    #[test]
    fn english_glossary_notice_and_fonts_cover_display_copy() {
        let library = GameLibrary::default();
        let message = tip_unlock_notice(Locale::English, &library, &["001".into()]).unwrap();
        assert!(message.text.starts_with("Glossary Entry Unlocked: "));
        for tip in library.tips(Locale::English) {
            for text in [&tip.title, &tip.category, &tip.body] {
                let bytes: &[u8] = if english_display_font(text) == FONT {
                    game_asset_bytes!("assets/fonts/NotoSansSC-Regular.otf", "../../../examples/mongolian-wind-demo/assets/fonts/NotoSansSC-Regular.otf")
                } else { CYRILLIC_FONT_BYTES() };
                let face = ttf_parser::Face::parse(bytes, 0).unwrap();
                assert!(text.chars().all(|ch| ch.is_whitespace() || face.glyph_index(ch).is_some()),
                    "missing glyph in English tip{}", tip.id);
            }
        }
    }
    #[test]
    fn english_cross_language_loading_rehydrates_display_and_rejects_later_saves() {
        let library = GameLibrary::default();
        let mut saved = Session::new(Locale::Japanese, "Stage1");
        for _ in 0..3000 {
            saved.wait_remaining = 0.0;
            saved.advance(&library);
            if !saved.text.is_empty() { break; }
        }
        let ip = saved.ip;
        assert!(prepare_loaded_english_locale(&mut saved, Locale::English, &library));
        assert_eq!(saved.locale, Locale::English);
        assert_eq!(saved.ip, ip);
        assert!(saved.text.starts_with("Chapter 1:"));
        let mut later = Session::new(Locale::Japanese, "stage_ep2");
        let before = serde_json::to_string(&later).unwrap();
        assert!(!prepare_loaded_english_locale(&mut later, Locale::English, &library));
        assert_eq!(serde_json::to_string(&later).unwrap(), before);
    }

    #[test]
    fn chapter_overlay_hides_dialogue_and_toolbar_until_fade_finishes() {
        let mut session = Session::default();
        for idx in 1..=5 {
            session.background = Some(format!("chapter-title:{idx}"));
            assert_eq!(dialogue_displays(&session, true), (Display::None, Display::None));
            session.background = Some("CG/classroom".into());
            assert_eq!(dialogue_displays(&session, true), (Display::None, Display::None));
            assert_eq!(dialogue_displays(&session, false), (Display::Flex, Display::Flex));
        }
        session.printer = "Fullscreen".into();
        assert_eq!(dialogue_displays(&session, true), (Display::None, Display::None));
        assert_eq!(dialogue_displays(&session, false), (Display::Flex, Display::None));
        session.printer_visible = false;
        assert_eq!(dialogue_displays(&session, false), (Display::None, Display::None));
    }


    #[test]
    fn ios_store_copy_never_mentions_google_play() {
        assert_eq!(mobile_store_name(true), "App Store");
        assert_eq!(mobile_store_name(false), "Google Play");
        for locale in [
            Locale::Chinese,
            Locale::TraditionalChinese,
            Locale::Japanese,
            Locale::English,
            Locale::Russian,
            Locale::MongolianCyrillic,
            Locale::Mongolian,
        ] {
            let toast = iap_unavailable_toast_copy(locale, true);
            assert!(!toast.contains("Google Play"));
            assert!(toast.contains("App Store"));
            let price = paywall_price_copy_for_store(locale, CHAPTER_PRODUCTS[0], None, false, true);
            assert!(!price.contains("Google Play"));
            assert!(price.contains("App Store"));
            let (kicker, _, _, features, _, _, _) =
                paywall_localized_copy_for_store(locale, CHAPTER_PRODUCTS[0], true, true, true);
            assert!(kicker.contains("App Store") && !kicker.contains("Google Play"));
            for feat in features {
                assert!(!feat.contains("Google Play"));
            }
        }
    }
}
