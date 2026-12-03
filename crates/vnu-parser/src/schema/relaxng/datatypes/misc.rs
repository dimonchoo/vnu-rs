//! `Charset`, `MetaCharset`, `SandboxAllowList`, `IntegrityMetadata` and
//! `CustomElementName`.

use super::charset_data::{LABELS, PREFERRED};
use super::{Html5Datatype, bad, bad_literal, is_whitespace, warning};
use vnu_csp::Hash;
use vnu_relaxng::DatatypeException;

/// The characters `Charset` and `MetaCharset` allow in an encoding name, besides
/// ASCII letters and digits.
fn is_encoding_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric()
        || matches!(
            c,
            '-' | '!' | '#' | '$' | '%' | '&' | '\'' | '+' | '_' | '`' | '{' | '}' | '~' | '^'
        )
}

pub struct Charset;

impl Html5Datatype for Charset {
    fn name(&self) -> &'static str {
        "encoding name"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        let name = self.name();
        if s.is_empty() {
            return Err(bad(
                name,
                "The empty string is not a valid character encoding name.",
            ));
        }
        if let Some(c) = s.chars().find(|&c| !is_encoding_name_char(c)) {
            return Err(bad_literal(
                name,
                "Value contained ",
                c,
                ", which is not a valid character in an encoding name.",
            ));
        }
        let label = s.to_ascii_lowercase();
        if label == "replacement" || PREFERRED.binary_search(&label.as_str()).is_err() {
            let preferred = LABELS
                .binary_search_by(|(l, _)| (*l).cmp(label.as_str()))
                .ok()
                .map(|i| LABELS[i].1);
            return Err(bad(
                name,
                match preferred {
                    None | Some("replacement") => {
                        format!("“{label}” is not a valid character encoding name.")
                    }
                    Some(p) => format!(
                        "“{label}” is not a preferred encoding name. The preferred label for this encoding is “{p}”."
                    ),
                },
            ));
        }
        Ok(())
    }
}

pub struct MetaCharset;

impl Html5Datatype for MetaCharset {
    fn name(&self) -> &'static str {
        "legacy character encoding declaration"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        let name = self.name();
        let lower = s.to_ascii_lowercase();
        if !lower.starts_with("text/html;") {
            return Err(bad_literal(
                name,
                "The legacy encoding declaration did not start with ",
                "text/html;",
                ".",
            ));
        }
        if lower.len() == 10 {
            return Err(bad(
                name,
                "The legacy encoding declaration ended prematurely.",
            ));
        }
        match extract_charset(name, &lower, 10)? {
            None => Err(bad_literal(
                name,
                "The legacy encoding declaration did not contain ",
                "charset=",
                " followed by a valid encoding name.",
            )),
            Some(enc) if enc != "utf-8" => {
                Err(bad(name, "“charset=” must be followed by “utf-8”."))
            }
            Some(_) => Ok(()),
        }
    }
}

/// `MetaCharset.extractCharset` (byte offsets; the scanned characters are ASCII).
fn extract_charset<'a>(
    name: &str,
    lower: &'a str,
    start: usize,
) -> Result<Option<&'a str>, DatatypeException> {
    let ws = |b: u8| matches!(b, b' ' | b'\t' | b'\n' | 0x0c | b'\r');
    let bytes = lower.as_bytes();
    let len = bytes.len();
    let mut pos = start;
    let empty = || {
        bad(
            name,
            "The empty string is not a valid character encoding name.",
        )
    };
    while pos < len {
        let Some(found) = lower[pos..].find("charset") else {
            return Ok(None);
        };
        pos += found + 7;
        while pos < len && ws(bytes[pos]) {
            pos += 1;
        }
        if pos >= len {
            return Ok(None);
        }
        if bytes[pos] != b'=' {
            continue;
        }
        pos += 1;
        while pos < len && ws(bytes[pos]) {
            pos += 1;
        }
        if pos >= len {
            return Err(empty());
        }
        let (value_start, value_end) = match bytes[pos] {
            q @ (b'"' | b'\'') => match lower[pos + 1..].find(q as char) {
                Some(end) => (pos + 1, pos + 1 + end),
                None => return Ok(None),
            },
            _ => {
                let mut end = pos;
                while end < len && !ws(bytes[end]) && bytes[end] != b';' {
                    end += 1;
                }
                (pos, end)
            }
        };
        if value_start == value_end {
            return Err(empty());
        }
        let encoding = &lower[value_start..value_end];
        if let Some(c) = encoding
            .chars()
            .find(|&c| c.is_ascii_uppercase() || !is_encoding_name_char(c))
        {
            return Err(bad_literal(
                name,
                "The legacy encoding contained ",
                c,
                ", which is not a valid character in an encoding name.",
            ));
        }
        return Ok(Some(encoding));
    }
    Ok(None)
}

/// Splits on `isWhitespace` the way `SandboxAllowList` and `IntegrityMetadata` do.
fn tokens(s: &str) -> impl Iterator<Item = &str> {
    s.split(is_whitespace).filter(|t| !t.is_empty())
}

const SANDBOX_KEYWORDS: &[&str] = &[
    "allow-downloads",
    "allow-forms",
    "allow-modals",
    "allow-orientation-lock",
    "allow-pointer-lock",
    "allow-popups",
    "allow-popups-to-escape-sandbox",
    "allow-presentation",
    "allow-same-origin",
    "allow-scripts",
    "allow-top-navigation",
    "allow-top-navigation-by-user-activation",
    "allow-top-navigation-to-custom-protocols",
];

pub struct SandboxAllowList;

impl Html5Datatype for SandboxAllowList {
    fn name(&self) -> &'static str {
        "sandbox allow list"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        let name = self.name();
        let mut seen: Vec<String> = Vec::new();
        for token in tokens(s) {
            let token = token.to_ascii_lowercase();
            if seen.contains(&token) {
                return Err(bad(name, format!("Duplicate keyword “{token}”.")));
            }
            if !SANDBOX_KEYWORDS.contains(&token.as_str()) {
                return Err(bad(
                    name,
                    format!("The string “{token}” is not a valid keyword."),
                ));
            }
            seen.push(token);
        }
        let has = |k: &str| seen.iter().any(|t| t == k);
        if has("allow-scripts") && has("allow-same-origin") {
            return Err(warning(bad(
                name,
                "Setting both “allow-scripts” and “allow-same-origin” is not recommended, because it effectively enables an embedded page to break out of all sandboxing.",
            )));
        }
        if has("allow-top-navigation") && has("allow-top-navigation-by-user-activation") {
            return Err(bad(
                name,
                "“allow-top-navigation-by-user-activation” and “allow-top-navigation” must not both be specified at the same time. If both are present, only “allow-top-navigation” will have effect.",
            ));
        }
        Ok(())
    }
}

pub struct IntegrityMetadata;

impl Html5Datatype for IntegrityMetadata {
    fn name(&self) -> &'static str {
        "integrity-metadata"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        for token in tokens(s) {
            if !is_integrity_token(token) {
                return Err(bad(
                    self.name(),
                    "Values must start with “sha256-” or “sha384-” or “sha512-”.",
                ));
            }
            match Hash::parse(&format!("'{token}'")) {
                Ok(Some(_)) => {}
                Ok(None) => return Err(warning(bad(self.name(), "Invalid base64 value."))),
                Err(e) => return Err(bad(self.name(), e.to_string())),
            }
        }
        Ok(())
    }
}

/// `THE_PATTERN.matcher(token).matches()`: `^(?:sha256|sha384|sha512)-(.+$)`,
/// case-insensitive. Java's `.` stops at the line terminators `isWhitespace`
/// leaves in a token.
fn is_integrity_token(token: &str) -> bool {
    let value = ["sha256-", "sha384-", "sha512-"].iter().find_map(|prefix| {
        token
            .get(..prefix.len())
            .filter(|head| head.eq_ignore_ascii_case(prefix))
            .map(|_| &token[prefix.len()..])
    });
    value.is_some_and(|v| !v.is_empty() && !v.contains(['\u{85}', '\u{2028}', '\u{2029}']))
}

const PROHIBITED_CUSTOM_ELEMENT_NAMES: &[&str] = &[
    "annotation-xml",
    "color-profile",
    "font-face",
    "font-face-format",
    "font-face-name",
    "font-face-src",
    "font-face-uri",
    "missing-glyph",
];

pub struct CustomElementName;

impl Html5Datatype for CustomElementName {
    fn name(&self) -> &'static str {
        "custom element name"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        let name = self.name();
        let mut chars = s.chars();
        match chars.next() {
            None => return Err(bad(name, "Must be non-empty.")),
            Some('a'..='z') => {}
            Some(_) => return Err(bad(name, "Must begin with a lowercase ASCII letter.")),
        }
        let mut hyphen = false;
        for c in chars {
            if c.is_ascii_uppercase() {
                return Err(bad(name, "Uppercase ASCII letters are not allowed."));
            }
            if matches!(c, ' ' | '\t' | '\n' | '\u{c}' | '\r' | '\0' | '/' | '>') {
                return Err(bad(
                    name,
                    format!("Code point “U+{:04X}” is not allowed", c as u32),
                ));
            }
            hyphen |= c == '-';
        }
        if !hyphen {
            return Err(bad(name, "Must contain \"“-”\" (hyphen)"));
        }
        if PROHIBITED_CUSTOM_ELEMENT_NAMES.contains(&s) {
            return Err(bad(name, format!("Element name “{s}” is not allowed.")));
        }
        Ok(())
    }
}
