//! Taiwan Traditional Chinese display conversion. Script IDs, labels, command
//! arguments and saved variables are never passed through this converter.
use std::{collections::HashMap, sync::LazyLock};

struct Dictionary {
    entries: HashMap<&'static str, &'static str>,
    max_chars: usize,
}

impl Dictionary {
    fn new(files: &[&'static str]) -> Self {
        let mut entries = HashMap::new();
        for file in files {
            for line in file.lines().filter(|line| !line.starts_with('#')) {
                if let Some((source, targets)) = line.split_once('\t') {
                    if let Some(target) = targets.split_whitespace().next() {
                        entries.entry(source).or_insert(target);
                    }
                }
            }
        }
        let max_chars = entries.keys().map(|key| key.chars().count()).max().unwrap_or(1);
        Self { entries, max_chars }
    }

    fn convert(&self, source: &str) -> String {
        let mut output = String::with_capacity(source.len());
        let mut offsets = source.char_indices().map(|(index, _)| index).collect::<Vec<_>>();
        offsets.push(source.len());
        let mut start = 0;
        while start + 1 < offsets.len() {
            let end = (start + self.max_chars).min(offsets.len() - 1);
            let found = (start + 1..=end).rev().find_map(|end| {
                self.entries.get(&source[offsets[start]..offsets[end]]).map(|text| (end, *text))
            });
            if let Some((end, text)) = found {
                output.push_str(text);
                start = end;
            } else {
                output.push_str(&source[offsets[start]..offsets[start + 1]]);
                start += 1;
            }
        }
        output
    }
}

static ST: LazyLock<Dictionary> = LazyLock::new(|| Dictionary::new(&[
    // Personal names use transliteration 里, not the location word 裡.
    game_asset_text!("crates/game/data/traditional_names.txt", "../data/traditional_names.txt"),
    game_asset_text!("crates/game/data/opencc/STPhrases.txt", "../data/opencc/STPhrases.txt"),
    game_asset_text!("crates/game/data/opencc/STCharacters.txt", "../data/opencc/STCharacters.txt"),
]));
static TW_PHRASES: LazyLock<Dictionary> = LazyLock::new(|| Dictionary::new(&[
    // Prevent IT/software jargon in TWPhrases from corrupting 1910s historical prose.
    // UI strings still use Taiwan IT vocabulary via `traditional_ui.json`.
    concat!(
        "安全局勢\t安全局勢\n",
        "溢出\t溢出\n",
        "茶樓窗口\t茶樓窗口\n",
        "隊列\t隊列\n",
        "的連接\t的連結\n",
        "觸摸\t觸摸\n",
        "通過了\t通過了\n",
        "的聯繫\t的聯繫\n",
        "整理着文件\t整理着文件\n",
        "整理著文件\t整理著文件\n",
        "打開\t打開\n",
    ),
    game_asset_text!("crates/game/data/opencc/TWPhrases.txt", "../data/opencc/TWPhrases.txt"),
]));
static TW_VARIANTS: LazyLock<Dictionary> = LazyLock::new(|| Dictionary::new(&[
    game_asset_text!("crates/game/data/opencc/TWVariants.txt", "../data/opencc/TWVariants.txt"),
]));

pub fn convert(source: &str) -> String {
    // Keep regional changes context-aware: e.g. 頭髮/發展 and 軟體/滑鼠.
    TW_VARIANTS.convert(&TW_PHRASES.convert(&ST.convert(source)))
}

static UI: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    serde_json::from_str(game_asset_text!("crates/game/data/traditional_ui.json", "../data/traditional_ui.json")).expect("valid Traditional UI catalogue")
});

pub fn ui(source: &str) -> &str {
    UI.get(source).map(String::as_str).unwrap_or(source)
}

pub fn display(source: &str) -> String {
    UI.get(source).cloned().unwrap_or_else(|| convert(source))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversion_uses_context_and_taiwan_vocabulary() {
        assert_eq!(convert("头发发展，后台里面的鼠标和软件"), "頭髮發展，後臺裡面的滑鼠和軟體");
        assert_eq!(convert("河原操子与希里萨嘎拉"), "河原操子與希里薩嘎拉");
        assert_eq!(convert("于洁清和王二娘"), "于潔清和王二娘");
        assert_eq!(ui("设置"), "設定");
        assert_eq!(ui("保存完成"), "儲存完成");
        assert_eq!(ui("窗口"), "視窗");
    }

    #[test]
    fn historical_prose_avoids_it_jargon_and_one_to_many_errors() {
        assert_eq!(convert("安全局势"), "安全局勢");
        assert_eq!(convert("阳光从云层缝隙中溢出"), "陽光從雲層縫隙中溢出");
        assert_eq!(convert("藉着茶楼窗口透出的光"), "藉著茶樓窗口透出的光");
        assert_eq!(convert("整片队列像风吹过的麦田"), "整片隊列像風吹過的麥田");
        assert_eq!(convert("与这片土地的连接"), "與這片土地的連結");
        assert_eq!(convert("看得见，却触摸不到"), "看得見，卻觸摸不到");
        assert_eq!(convert("我通过了你的“友谊考验”"), "我通過了你的“友誼考驗”");
        assert_eq!(convert("胸针和宝石的联系"), "胸針和寶石的聯繫");
        assert_eq!(convert("整理着文件"), "整理著文件");
        assert_eq!(convert("打开木盒后里面有一件"), "打開木盒後裡面有一件");
        assert_eq!(convert("遇师长须行礼致敬"), "遇師長須行禮致敬");
        assert_eq!(convert("希里萨嘎拉抚须微笑"), "希里薩嘎拉撫鬚微笑");
        assert_eq!(convert("油面"), "油面");
        assert_eq!(convert("可能是他干的"), "可能是他幹的");
        assert_eq!(convert("这是学生干的？"), "這是學生幹的？");
        assert_eq!(convert("几把干奶渣"), "幾把乾奶渣");
        assert_eq!(convert("他的得力干将吗"), "他的得力幹將嗎");
        assert_eq!(convert("是只属于我的彩霞"), "是只屬於我的彩霞");
        assert_eq!(convert("账本里面"), "帳本裡面");
        assert_eq!(convert("在日语里"), "在日語裡");
        assert_eq!(convert("不在剧本里"), "不在劇本裡");
        assert_eq!(convert("更复杂"), "更複雜");
        assert_eq!(convert("拳头紧了又松"), "拳頭緊了又鬆");
        assert_eq!(convert("准其充当"), "准其充當");
        assert_eq!(convert("手工制的银器"), "手工製的銀器");
        assert_eq!(convert("游牧"), "游牧");
        assert_eq!(convert("一顿面饭"), "一頓麵飯");
        assert_eq!(convert("离校10里以内"), "離校10里以內");
        assert_eq!(convert("游牧民族"), "游牧民族");
        assert_eq!(convert("他的想象力"), "他的想像力");
    }
}
