//! `org.w3c.css.util.Messages` for the English locale, loaded from the same
//! `Messages.properties.en` file the Java validator ships.

use std::collections::HashMap;
use std::sync::OnceLock;

fn table() -> &'static HashMap<String, String> {
    static TABLE: OnceLock<HashMap<String, String>> = OnceLock::new();
    TABLE.get_or_init(|| load(include_str!("../../resources/Messages.properties.en")))
}

/// `java.util.Properties.load` (as `Utf8Properties` does it): `#`/`!`
/// comments, `key: value` / `key = value` / `key value`, backslash line
/// continuations, and `\uXXXX`, `\t`, `\n` escapes.
fn load(text: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut logical = String::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let line = line.trim_start_matches([' ', '\t', '\u{c}']);
        if logical.is_empty() && (line.is_empty() || line.starts_with('#') || line.starts_with('!'))
        {
            continue;
        }
        let trailing = line.chars().rev().take_while(|&c| c == '\\').count();
        if trailing % 2 == 1 {
            logical.push_str(&line[..line.len() - 1]);
            continue;
        }
        logical.push_str(line);
        let (key, value) = split_entry(&logical);
        map.insert(unescape(&key), unescape(&value));
        logical.clear();
    }
    map
}

fn split_entry(line: &str) -> (String, String) {
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    let mut key = String::new();
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' && i + 1 < chars.len() {
            key.push(c);
            key.push(chars[i + 1]);
            i += 2;
            continue;
        }
        if matches!(c, ':' | '=' | ' ' | '\t' | '\u{c}') {
            break;
        }
        key.push(c);
        i += 1;
    }
    while i < chars.len() && matches!(chars[i], ' ' | '\t' | '\u{c}') {
        i += 1;
    }
    if i < chars.len() && matches!(chars[i], ':' | '=') {
        i += 1;
    }
    while i < chars.len() && matches!(chars[i], ' ' | '\t' | '\u{c}') {
        i += 1;
    }
    (key, chars[i..].iter().collect())
}

fn unescape(s: &str) -> String {
    let mut out = String::new();
    let mut units: Vec<u16> = Vec::new();
    let mut chars = s.chars().peekable();
    let flush = |units: &mut Vec<u16>, out: &mut String| {
        out.push_str(&String::from_utf16_lossy(units));
        units.clear();
    };
    while let Some(c) = chars.next() {
        if c != '\\' {
            flush(&mut units, &mut out);
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('u') => {
                let hex: String = chars.by_ref().take(4).collect();
                units.push(u16::from_str_radix(&hex, 16).unwrap_or(0xfffd));
            }
            Some(e) => {
                flush(&mut units, &mut out);
                out.push(match e {
                    't' => '\t',
                    'n' => '\n',
                    'r' => '\r',
                    'f' => '\u{c}',
                    other => other,
                });
            }
            None => {}
        }
    }
    flush(&mut units, &mut out);
    out
}

/// `Messages.getString`.
pub fn get_string(key: &str) -> Option<&'static str> {
    table().get(key).map(String::as_str)
}

/// `Messages.getErrorString`.
pub fn error_string(key: &str) -> Option<&'static str> {
    get_string(&format!("error.{key}"))
}

/// `Messages.getGeneratorString`.
pub fn generator_string(key: &str) -> Option<&'static str> {
    get_string(&format!("generator.{key}"))
}

/// `Messages.getString(String, ArrayList)`: each `%s` takes the next param.
pub fn get_string_with(key: &str, params: &[&str]) -> String {
    let Some(text) = get_string(key) else {
        return "null".to_string();
    };
    if params.is_empty() {
        return text.to_string();
    }
    let mut parts = text.split("%s");
    let mut out = parts.next().unwrap_or_default().to_string();
    let mut params = params.iter();
    for part in parts {
        if let Some(p) = params.next() {
            out.push_str(p);
        }
        out.push_str(part);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_english_messages() {
        assert_eq!(
            error_string("value"),
            Some("\u{201c}%s\u{201d} is not a \u{201c}%s\u{201d} value")
        );
        assert_eq!(generator_string("unrecognize"), Some("Parse Error"));
        assert!(
            get_string("parser.charset")
                .unwrap()
                .contains("only occur at the start")
        );
    }
}
