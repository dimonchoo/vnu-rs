//! Datatypes without a grammar of their own: `Id`, `Idref`, `Idrefs`, the strings,
//! `HashName`, the browsing contexts, `Zero`, `SimpleColor`, `KeyLabelList`, and the
//! types that accept anything (`Color`, `EmailAddress`, `EmailAddressList`).

use super::{Html5Datatype, bad, bad_literal, is_whitespace};
use vnu_relaxng::DatatypeException;

/// `Id` (name "id") and `Idref` (name "id reference").
pub struct Id(pub &'static str);

impl Html5Datatype for Id {
    fn name(&self) -> &'static str {
        self.0
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        if s.is_empty() {
            return Err(bad(self.0, "An ID must not be the empty string."));
        }
        if s.chars().any(is_whitespace) {
            return Err(bad(self.0, "An ID must not contain whitespace."));
        }
        Ok(())
    }
}

pub struct Idrefs;

impl Html5Datatype for Idrefs {
    fn name(&self) -> &'static str {
        "id references"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        if s.chars().all(is_whitespace) {
            return Err(bad(
                self.name(),
                "An IDREFS value must contain at least one non-whitespace character.",
            ));
        }
        Ok(())
    }
}

pub struct AsciiCaseInsensitiveString;

impl Html5Datatype for AsciiCaseInsensitiveString {
    fn name(&self) -> &'static str {
        "ASCII-case-insensitive string"
    }

    fn check(&self, _s: &str) -> Result<(), DatatypeException> {
        Ok(())
    }

    fn value(&self, s: &str) -> String {
        s.to_ascii_lowercase()
    }
}

pub struct NonEmptyString;

impl Html5Datatype for NonEmptyString {
    fn name(&self) -> &'static str {
        "non-empty string"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        if s.is_empty() {
            return Err(bad(self.name(), "Must not be empty."));
        }
        Ok(())
    }
}

pub struct StringWithoutLineBreaks;

impl Html5Datatype for StringWithoutLineBreaks {
    fn name(&self) -> &'static str {
        "string without line breaks"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        for c in s.chars() {
            match c {
                '\n' => return Err(bad(self.name(), "Line feed not allowed.")),
                '\r' => return Err(bad(self.name(), "Carriage return not allowed.")),
                _ => {}
            }
        }
        Ok(())
    }
}

pub struct HashName;

impl Html5Datatype for HashName {
    fn name(&self) -> &'static str {
        "hash-name reference"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        if s.is_empty() {
            Err(bad(
                self.name(),
                "The empty string is not a valid hash-name reference.",
            ))
        } else if !s.starts_with('#') {
            Err(bad(
                self.name(),
                "A hash-name reference must start with “#”.",
            ))
        } else if s.len() == 1 {
            Err(bad(
                self.name(),
                "A hash-name reference must have at least one character after “#”.",
            ))
        } else {
            Ok(())
        }
    }
}

pub struct BrowsingContext;

impl Html5Datatype for BrowsingContext {
    fn name(&self) -> &'static str {
        "browsing context name"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        if s.is_empty() {
            return Err(bad(
                self.name(),
                "Browsing context name must be at least one character long.",
            ));
        }
        if s.starts_with('_') {
            return Err(bad(
                self.name(),
                "Browsing context name started with the underscore.",
            ));
        }
        Ok(())
    }
}

pub struct BrowsingContextOrKeyword;

impl Html5Datatype for BrowsingContextOrKeyword {
    fn name(&self) -> &'static str {
        "browsing context name or keyword"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        if s.is_empty() {
            return Err(bad(
                self.name(),
                "Browsing context name must be at least one character long.",
            ));
        }
        if let Some(rest) = s.strip_prefix('_') {
            let kw = rest.to_ascii_lowercase();
            if !matches!(kw.as_str(), "blank" | "self" | "top" | "parent") {
                return Err(bad_literal(self.name(), "Reserved keyword ", kw, " used."));
            }
        }
        Ok(())
    }
}

pub struct Zero;

impl Html5Datatype for Zero {
    fn name(&self) -> &'static str {
        "zero"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        if s != "0" {
            return Err(bad(self.name(), "Only “0” is a permitted zero literal."));
        }
        Ok(())
    }
}

pub struct SimpleColor;

impl Html5Datatype for SimpleColor {
    fn name(&self) -> &'static str {
        "simple color"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        let chars: Vec<char> = s.encode_utf16().map(java_char).collect();
        if chars.len() != 7 {
            return Err(bad(self.name(), "Incorrect length for color string."));
        }
        if chars[0] != '#' {
            return Err(bad_literal(
                self.name(),
                "Color starts with incorrect character ",
                chars[0],
                ". Expected the number sign.",
            ));
        }
        for &c in &chars[1..] {
            if !c.is_ascii_hexdigit() {
                return Err(bad_literal(
                    self.name(),
                    "",
                    c,
                    " is not a valid hexadecimal digit.",
                ));
            }
        }
        Ok(())
    }
}

/// A UTF-16 code unit as Java's `char`; a lone surrogate becomes U+FFFD.
fn java_char(u: u16) -> char {
    char::from_u32(u32::from(u)).unwrap_or('\u{fffd}')
}

pub struct KeyLabelList;

impl Html5Datatype for KeyLabelList {
    fn name(&self) -> &'static str {
        "key label list"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        // `literal.split("\\s+")`: a leading separator gives an empty first label,
        // trailing empty labels are dropped.
        let mut labels: Vec<&str> = s
            .split(is_java_space)
            .enumerate()
            .filter(|(i, l)| *i == 0 || !l.is_empty())
            .map(|(_, l)| l)
            .collect();
        while labels.last() == Some(&"") && (labels.len() > 1 || !s.is_empty()) {
            labels.pop();
        }
        let mut labels: Vec<Vec<u16>> = labels.iter().map(|l| l.encode_utf16().collect()).collect();
        labels.sort();
        for (i, label) in labels.iter().enumerate() {
            if i > 0 && *label == labels[i - 1] {
                return Err(bad(
                    self.name(),
                    "Duplicate key label. Each key label must be unique.",
                ));
            }
            let multiple = match label.len() {
                2 => {
                    !((0xD800..0xDC00).contains(&label[0]) && (0xDC00..0xE000).contains(&label[1]))
                }
                n => n > 2,
            };
            if multiple {
                return Err(bad(
                    self.name(),
                    "Key label has multiple characters. Each key label must be a single character.",
                ));
            }
        }
        Ok(())
    }
}

/// Java regex `\s`: `[ \t\n\x0B\f\r]`.
fn is_java_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\u{b}' | '\u{c}' | '\r')
}

/// `Color`, `EmailAddress`, `EmailAddressList`: their `checkValid` accepts anything.
pub struct AnyValue(pub &'static str);

impl Html5Datatype for AnyValue {
    fn name(&self) -> &'static str {
        self.0
    }

    fn check(&self, _s: &str) -> Result<(), DatatypeException> {
        Ok(())
    }
}
