use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Value {
    Bool(bool),
    Number(f64),
    Text(String),
}

impl Default for Value {
    fn default() -> Self {
        Self::Bool(false)
    }
}

impl Value {
    pub fn truthy(&self) -> bool {
        match self {
            Value::Bool(v) => *v,
            Value::Number(v) => *v != 0.0,
            Value::Text(v) => !v.is_empty(),
        }
    }
    fn display(&self) -> String {
        match self {
            Value::Bool(v) => v.to_string(),
            Value::Number(v) => {
                if v.fract() == 0.0 {
                    format!("{v:.0}")
                } else {
                    v.to_string()
                }
            }
            Value::Text(v) => v.clone(),
        }
    }
}

pub type Variables = BTreeMap<String, Value>;

pub fn interpolate(text: &str, vars: &Variables) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        if let Some(close) = rest[open + 1..].find('}') {
            let key = &rest[open + 1..open + 1 + close];
            out.push_str(
                &vars
                    .get(key)
                    .map(Value::display)
                    .unwrap_or_else(|| format!("{{{key}}}"))
                    .to_string(),
            );
            rest = &rest[open + 2 + close..];
        } else {
            out.push_str(&rest[open..]);
            return out;
        }
    }
    out.push_str(rest);
    out
}

pub fn parse_assignment(source: &str, vars: &mut Variables) -> bool {
    for op in ["+=", "-=", "="] {
        if let Some((name, rhs)) = source.split_once(op) {
            let name = name.trim();
            let rhs = rhs.trim();
            let value = parse_value(rhs, vars);
            match op {
                "+=" => {
                    let add = match value {
                        Value::Number(v) => v,
                        _ => 0.0,
                    };
                    let old = match vars.get(name) {
                        Some(Value::Number(v)) => *v,
                        _ => 0.0,
                    };
                    vars.insert(name.into(), Value::Number(old + add));
                }
                "-=" => {
                    let add = match value {
                        Value::Number(v) => v,
                        _ => 0.0,
                    };
                    let old = match vars.get(name) {
                        Some(Value::Number(v)) => *v,
                        _ => 0.0,
                    };
                    vars.insert(name.into(), Value::Number(old - add));
                }
                _ => {
                    vars.insert(name.into(), value);
                }
            }
            return true;
        }
    }
    false
}

fn parse_value(source: &str, vars: &Variables) -> Value {
    let s = source.trim();
    if let Some(v) = vars.get(s) {
        return v.clone();
    }
    if s.eq_ignore_ascii_case("true") {
        return Value::Bool(true);
    }
    if s.eq_ignore_ascii_case("false") {
        return Value::Bool(false);
    }
    if let Ok(v) = s.parse::<f64>() {
        return Value::Number(v);
    }
    if let Some((left, right)) = s.rsplit_once('+') {
        return match (parse_value(left, vars), parse_value(right, vars)) {
            (Value::Number(a), Value::Number(b)) => Value::Number(a + b),
            (a, b) => Value::Text(format!("{}{}", a.display(), b.display())),
        };
    }
    if let Some((left, right)) = s.rsplit_once('-') {
        if let (Value::Number(a), Value::Number(b)) =
            (parse_value(left, vars), parse_value(right, vars))
        {
            return Value::Number(a - b);
        }
    }
    Value::Text(s.trim_matches('"').to_string())
}

pub fn eval_condition(source: &str, vars: &Variables) -> bool {
    let source = source.trim();
    if let Some(parts) = split_bool(source, "||") {
        return parts.into_iter().any(|p| eval_condition(p, vars));
    }
    if let Some(parts) = split_bool(source, "&&") {
        return parts.into_iter().all(|p| eval_condition(p, vars));
    }
    let source = source
        .trim()
        .trim_start_matches('(')
        .trim_end_matches(')')
        .trim();
    if let Some(rest) = source.strip_prefix('!') {
        return !eval_condition(rest, vars);
    }
    for op in ["==", "!=", ">=", "<=", ">", "<"] {
        if let Some((a, b)) = source.split_once(op) {
            let a = parse_value(a.trim(), vars);
            let b = parse_value(b.trim(), vars);
            return match (a, b, op) {
                (Value::Number(a), Value::Number(b), "==") => a == b,
                (Value::Number(a), Value::Number(b), "!=") => a != b,
                (Value::Number(a), Value::Number(b), ">=") => a >= b,
                (Value::Number(a), Value::Number(b), "<=") => a <= b,
                (Value::Number(a), Value::Number(b), ">") => a > b,
                (Value::Number(a), Value::Number(b), "<") => a < b,
                (a, b, "==") => a.display() == b.display(),
                (a, b, "!=") => a.display() != b.display(),
                _ => false,
            };
        }
    }
    parse_value(source, vars).truthy()
}

fn split_bool<'a>(s: &'a str, op: &str) -> Option<Vec<&'a str>> {
    if s.contains(op) {
        Some(s.split(op).map(str::trim).collect())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn variables_work() {
        let mut v = Variables::new();
        assert!(parse_assignment("A=2", &mut v));
        parse_assignment("A+=3", &mut v);
        parse_assignment("A=A+2", &mut v);
        assert!(eval_condition("A>=7 && A!=9", &v));
    }
}
