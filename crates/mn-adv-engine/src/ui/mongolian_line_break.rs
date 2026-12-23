//! Shared word-boundary policy for every vertical Mongolian surface.
//!
//! NNBSP/MVS belong to the word (including its suffixes), not to the set of
//! line-break opportunities: https://www.w3.org/TR/mlreq/#line-breaking
//! Keep the authored encoding: replacing or trimming these controls changes
//! shaping. Legacy manuscript imports also contain ordinary-space suffixes.

fn layout_space(ch: char) -> bool {
    matches!(ch, ' ' | '\t' | '\r')
}

fn glue(ch: char) -> bool {
    matches!(ch, '\u{202f}' | '\u{00a0}' | '\u{180e}' | '\u{2060}' | '\u{feff}')
}

fn variant(ch: char) -> bool {
    matches!(ch, '\u{180b}'..='\u{180d}' | '\u{180f}' | '\u{200c}' | '\u{200d}')
}

fn closing_mark(ch: char) -> bool {
    matches!(ch, '\u{1802}'..='\u{1805}' | ',' | '.' | ':' | ';' | '!' | '?'
        | '，' | '。' | '：' | '；' | '！' | '？' | '︕' | '︖'
        | ')' | ']' | '}' | '）' | '》' | '〉' | '」' | '』' | '”' | '’'
        | '︶' | '︾' | '﹀' | '﹂' | '﹄')
}

fn closing_bracket(ch: char) -> bool {
    matches!(ch, ')' | ']' | '}' | '）' | '》' | '〉' | '」' | '』' | '】'
        | '”' | '’' | '︶' | '︾' | '﹀' | '﹂' | '﹄')
}

// The imported story also uses these spellings as independent possessives or
// as the first component of a personal name. They are not a reason to glue two
// sentences together. This exception must NOT apply to actual bound particles
// such as ni/yi: punctuation alone never makes those legal column starters.
fn independent_sentence_form(word: &str) -> bool {
    let word = word.split(glue).next().unwrap_or("").trim_end_matches(closing_mark);
    matches!(word, "ᠮᠢᠨᠤ" | "ᠮᠢᠨᠦ" | "ᠮᠢᠨᠢ" | "ᠴᠢᠨᠤ" | "ᠴᠢᠨᠦ" | "ᠴᠢᠨᠢ"
        | "ᠮᠠᠨᠢ" | "ᠲᠠᠨᠢ" | "ᠳ᠋ᠦ᠋" | "ᠦ᠋")
}

/// Conservative no-column-start list for legacy *ordinary-space* spellings.
/// These are layout constraints, not a translation or a general grammar parser.
/// Explicit no-break controls always work, including unknown suffixes/PUA.
fn dependent_word(word: &str) -> bool {
    let stem = word.split(glue).next().unwrap_or("");
    let stem: String = stem.trim_end_matches(closing_mark).chars()
        .filter(|ch| !variant(*ch)).collect();
    matches!(stem.as_str(),
        "ᠤ" | "ᠦ" | "ᠤᠨ" | "ᠦᠨ" | "ᠶᠢᠨ" | "ᠢ" | "ᠶᠢ"
        | "ᠳᠤ" | "ᠳᠦ" | "ᠲᠤ" | "ᠲᠦ" | "ᠠᠴᠠ" | "ᠡᠴᠡ"
        | "ᠪᠠᠷ" | "ᠪᠡᠷ" | "ᠢᠶᠠᠷ" | "ᠢᠶᠡᠷ"
        | "ᠲᠠᠢ" | "ᠲᠡᠢ" | "ᠲᠠᠶ" | "ᠲᠡᠶ"
        | "ᠪᠠᠨ" | "ᠪᠡᠨ" | "ᠢᠶᠠᠨ" | "ᠢᠶᠡᠨ"
        | "ᠳᠠᠭᠠᠨ" | "ᠳᠡᠭᠡᠨ" | "ᠳᠡᠬᠡᠨ" | "ᠲᠠᠭᠠᠨ" | "ᠲᠡᠭᠡᠨ" | "ᠲᠡᠬᠡᠨ"
        | "ᠳᠠᠬᠢ" | "ᠳᠡᠬᠢ" | "ᠬᠢ"
        | "ᠨᠢ" | "ᠢᠨᠤ" | "ᠠᠨᠤ" | "ᠮᠢᠨᠤ" | "ᠮᠢᠨᠦ" | "ᠮᠢᠨᠢ"
        | "ᠴᠢᠨᠤ" | "ᠴᠢᠨᠦ" | "ᠴᠢᠨᠢ" | "ᠮᠠᠨᠢ" | "ᠲᠠᠨᠢ"
        | "ᠴᠤ" | "ᠴᠦ" | "ᠯᠠ" | "ᠯᠡ")
}

fn joins_previous(previous: &str, next: &str) -> bool {
    let last = previous.chars().rev().find(|ch| !variant(*ch));
    let first = next.chars().find(|ch| !variant(*ch));
    if last.is_some_and(glue) || first.is_some_and(glue) {
        return true;
    }
    if next.chars().all(closing_mark) {
        return true;
    }
    // Closing a quotation/title does not end the noun + particle group.
    // Look through brackets for a genuine punctuation boundary, and permit
    // only the known independent forms there, never a bound particle.
    let before_brackets = previous.chars().rev()
        .find(|ch| !variant(*ch) && !closing_bracket(*ch) && !layout_space(*ch));
    previous.chars().any(|ch| ('\u{1820}'..='\u{18aa}').contains(&ch))
        && !(before_brackets.is_some_and(closing_mark) && independent_sentence_form(next))
        && dependent_word(next)
}

/// Return indivisible spans, retaining every intra-span space/control verbatim.
/// Indices are UTF-8 byte offsets so slicing cannot split a character/selector.
fn groups(line: &str) -> Vec<(usize, usize)> {
    let mut groups: Vec<(usize, usize)> = Vec::new();
    let mut start = None;
    let mut tokens = Vec::new();
    for (offset, ch) in line.char_indices() {
        if layout_space(ch) {
            if let Some(begin) = start.take() { tokens.push((begin, offset)); }
        } else if start.is_none() {
            start = Some(offset);
        }
    }
    if let Some(begin) = start { tokens.push((begin, line.len())); }
    for (start, end) in tokens {
        if let Some((previous_start, previous_end)) = groups.last_mut() {
            if joins_previous(&line[*previous_start..*previous_end], &line[start..end]) {
                *previous_end = end;
                continue;
            }
        }
        groups.push((start, end));
    }
    groups
}

/// Greedy wrap measured *after* grouping, never character-by-character. A word
/// plus its suffix chain can exceed the preferred height; callers already fit
/// oversized columns to their frames. Explicit newlines (including pagination
/// boundaries) are honored, making layout/reveal/re-layout stable.
pub(super) fn wrap(source: &str, fits: impl Fn(&str) -> bool) -> Vec<String> {
    let mut columns = Vec::new();
    for line in source.split('\n') {
        let mut current: Option<(usize, usize)> = None;
        for (start, end) in groups(line) {
            current = Some(match current {
                Some((begin, previous_end)) if !fits(&line[begin..end]) => {
                    columns.push(line[begin..previous_end].to_owned());
                    (start, end)
                }
                Some((begin, _)) => (begin, end),
                None => (start, end),
            });
        }
        if let Some((begin, end)) = current { columns.push(line[begin..end].to_owned()); }
    }
    columns
}

#[cfg(test)]
mod tests {
    use super::*;

    fn narrow(s: &str) -> Vec<String> { wrap(s, |s| s.chars().count() <= 3) }

    #[test]
    fn preserves_nonbreaking_spaces_and_suffix_chains() {
        for space in ["\u{202f}", "\u{00a0}", " \u{202f}", "\u{202f} ", "\u{180e}"] {
            let word = format!("ᠨᠢᠭᠤᠴᠠ{space}ᠶᠢ{space}ᠪᠠᠨ");
            assert_eq!(narrow(&format!("ᠡᠨᠡ {word} ᠦᠭᠡ")), ["ᠡᠨᠡ", &word, "ᠦᠭᠡ"]);
        }
    }

    #[test]
    fn protects_ordinary_space_particles_and_variants_without_rewriting() {
        for suffix in ["ᠶᠢ", "ᠨᠢ", "ᠳ᠋ᠦ᠋", "ᠲᠠᠢ", "ᠪᠠᠨ", "ᠶᠢᠨ", "ᠯᠡ", "ᠶᠢᠨ ᠪᠠᠨ"] {
            let word = format!("ᠨᠣᠮ  {suffix}");
            assert_eq!(narrow(&format!("ᠡᠨᠡ {word} ᠦᠭᠡ")), ["ᠡᠨᠡ", &word, "ᠦᠭᠡ"]);
        }
        assert_eq!(narrow("ᠨᠣᠮ ᠤᠨ ᠨᠢ ᠦᠭᠡ"), ["ᠨᠣᠮ ᠤᠨ ᠨᠢ", "ᠦᠭᠡ"]);
    }

    #[test]
    fn punctuation_attaches_but_sentence_start_is_not_a_suffix() {
        assert_eq!(narrow("ᠨᠣᠮ ᠶᠢ᠃ ᠨᠣᠮ"), ["ᠨᠣᠮ ᠶᠢ᠃", "ᠨᠣᠮ"]);
        assert_eq!(narrow("ᠨᠣᠮ ᠃ ᠮᠢᠨᠤ"), ["ᠨᠣᠮ ᠃", "ᠮᠢᠨᠤ"]);
        assert_eq!(narrow("ᠨᠣᠮ ᠃ ᠨᠢ"), ["ᠨᠣᠮ ᠃ ᠨᠢ"]);
        assert_eq!(narrow("ᠨᠣᠮ ᠲᠠᠢᠪᠤᠩ"), ["ᠨᠣᠮ", "ᠲᠠᠢᠪᠤᠩ"]);
    }

    #[test]
    fn quoted_noun_particles_cannot_start_a_column_or_page() {
        let source = "《ᠤᠷᠤᠰᠬᠠᠯ ᠤᠰᠤ》 ᠨᠢ ᠬᠠᠮᠢᠭ᠎ᠠ ᠪᠠᠢᠨ᠎ᠠ?";
        for limit in 1..100 {
            let columns = wrap(source, |s| s.chars().count() <= limit);
            assert!(columns.iter().any(|c| c.contains("ᠤᠰᠤ》 ᠨᠢ")));
            assert!(columns.iter().all(|c| !c.starts_with("ᠨᠢ")));
            // Even a page break after every column must not orphan ni.
            for page in &columns {
                assert_eq!(wrap(page, |s| s.chars().count() <= limit), [page.clone()]);
            }
        }
        for close in ["》", "」", "』", "）", "”", "’", "︾"] {
            let group = format!("ᠨᠣᠮ{close} ᠶᠢ ᠨᠢ");
            assert_eq!(narrow(&group), [group]);
        }
        assert_eq!(narrow("ᠨᠣᠮ᠃》 ᠮᠢᠨᠤ"), ["ᠨᠣᠮ᠃》", "ᠮᠢᠨᠤ"]);
        assert_eq!(narrow("ᠨᠣᠮ᠂ ᠳ᠋ᠦ᠋"), ["ᠨᠣᠮ᠂", "ᠳ᠋ᠦ᠋"]);
    }

    #[test]
    fn preserves_pua_and_long_words_and_hard_breaks() {
        assert_eq!(narrow("\u{e277}\u{e24d} \u{e24c}\u{e24e}\u{e24c}\u{e255}"),
            ["\u{e277}\u{e24d}", "\u{e24c}\u{e24e}\u{e24c}\u{e255}"]);
        assert_eq!(narrow("ABCD EFGH IJ"), ["ABCD", "EFGH", "IJ"]);
        assert_eq!(narrow(" ABCD\r\nEF \n\n"), ["ABCD", "EF"]);
        assert!(narrow(" \n\t").is_empty());
        assert_eq!(narrow("ᠨᠣᠮ\nᠶᠢ"), ["ᠨᠣᠮ", "ᠶᠢ"]);
    }

    #[test]
    fn reflow_is_idempotent_and_only_removes_breakable_separators() {
        let source = "ᠡᠨᠡ ᠨᠣᠮ \u{202f}ᠳ᠋ᠦ᠋ ᠨᠢ ᠦᠭᠡ\n\u{e277}\u{e24d} \u{e24c}\u{e24e}";
        let significant = |s: &str| s.chars().filter(|ch| !layout_space(*ch) && *ch != '\n').collect::<String>();
        for limit in 1..60 {
            let columns = wrap(source, |s| s.chars().count() <= limit);
            assert_eq!(significant(&columns.join("\n")), significant(source));
            assert_eq!(wrap(&columns.join("\n"), |s| s.chars().count() <= limit), columns);
        }
    }
}
