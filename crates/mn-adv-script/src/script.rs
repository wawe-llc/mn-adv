use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fmt};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Line {
    Label(String),
    Command(Command),
    Text {
        speaker: Option<String>,
        text: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Command {
    pub name: String,
    pub positional: Vec<String>,
    pub named: Vec<(String, String)>,
}

impl Command {
    pub fn positional(&self) -> Option<&str> {
        self.positional.first().map(String::as_str)
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.named
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| v.as_str())
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Script {
    pub lines: Vec<Line>,
    pub labels: HashMap<String, usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}
impl std::error::Error for ParseError {}

pub fn parse_script(source: &str) -> Result<Script, ParseError> {
    let mut lines = Vec::new();
    let mut labels = HashMap::new();
    for (index, raw) in source.lines().enumerate() {
        let number = index + 1;
        let line = raw.trim().trim_start_matches('\u{feff}');
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        if let Some(label) = line.strip_prefix('#') {
            let label = label.trim().to_string();
            labels.insert(label.clone(), lines.len());
            lines.push(Line::Label(label));
        } else if let Some(command) = line.strip_prefix('@') {
            lines.push(Line::Command(parse_command(command, number)?));
        } else {
            let (speaker, text) = split_speaker(line);
            lines.push(Line::Text { speaker, text });
        }
    }
    Ok(Script { lines, labels })
}

fn split_speaker(line: &str) -> (Option<String>, String) {
    if let Some((prefix, body)) = line.split_once(": ") {
        if !prefix.is_empty() && !prefix.chars().any(char::is_whitespace) {
            return (Some(prefix.to_string()), body.to_string());
        }
    }
    (None, line.to_string())
}

fn parse_command(source: &str, line: usize) -> Result<Command, ParseError> {
    let tokens = tokenize(source).map_err(|message| ParseError { line, message })?;
    let Some((name, _)) = tokens.first() else {
        return Err(ParseError {
            line,
            message: "missing command name".into(),
        });
    };
    let mut positional = Vec::new();
    let mut named = Vec::new();
    for (token, starts_quoted) in tokens.iter().skip(1) {
        // Quoted dialogue may contain colons or end with an exclamation mark.
        // A named value such as author:"..." still starts with its key.
        if *starts_quoted {
            positional.push(token.clone());
            continue;
        }
        if let Some((key, value)) = token.split_once(':') {
            if !key.is_empty() {
                named.push((key.to_string(), value.to_string()));
                continue;
            }
        }
        if let Some(key) = token.strip_prefix('!') {
            named.push((key.to_string(), "false".into()));
        } else if let Some(key) = token.strip_suffix('!') {
            named.push((key.to_string(), "true".into()));
        } else {
            positional.push(token.clone());
        }
    }
    // Allow one unquoted positional argument containing spaces.
    if positional.len() > 1 {
        positional = vec![positional.join(" ")];
    }
    Ok(Command {
        name: name.clone(),
        positional,
        named,
    })
}

fn tokenize(source: &str) -> Result<Vec<(String, bool)>, String> {
    let mut result = Vec::new();
    let mut token = String::new();
    let mut quoted = false;
    let mut starts_quoted = false;
    let mut escaped = false;
    for c in source.chars() {
        if escaped {
            token.push(c);
            escaped = false;
            continue;
        }
        if c == '\\' && quoted {
            escaped = true;
            continue;
        }
        if c == '"' {
            if !quoted && token.is_empty() {
                starts_quoted = true;
            }
            quoted = !quoted;
            continue;
        }
        if c.is_whitespace() && !quoted {
            if !token.is_empty() {
                result.push((std::mem::take(&mut token), starts_quoted));
            }
            starts_quoted = false;
        } else {
            token.push(c);
        }
    }
    if quoted {
        return Err("unterminated quoted parameter".into());
    }
    if !token.is_empty() {
        result.push((token, starts_quoted));
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoted_punctuation_is_text_and_named_values_still_parse() {
        let c = parse_command(r#"print "Нараа: Хараач!" author:"biligema" wait!"#, 1).unwrap();
        assert_eq!(c.positional(), Some("Нараа: Хараач!"));
        assert_eq!(c.get("author"), Some("biligema"));
        assert_eq!(c.get("wait"), Some("true"));
    }

    #[test]
    fn parses_dialogue_commands_and_choices() {
        let s = parse_script(
            "; x\n# start\n@char guide.yhappy tint:grey\nguide: 你好\n@choice \"去看看\" goto:.yes\n",
        )
        .unwrap();
        assert_eq!(s.labels["start"], 0);
        assert_eq!(
            s.lines[2],
            Line::Text {
                speaker: Some("guide".into()),
                text: "你好".into()
            }
        );
        let Line::Command(c) = &s.lines[3] else {
            panic!()
        };
        assert_eq!(c.positional(), Some("去看看"));
        assert_eq!(c.get("goto"), Some(".yes"));
    }
}
