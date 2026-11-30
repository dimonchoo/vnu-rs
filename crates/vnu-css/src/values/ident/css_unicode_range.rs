//! `org.w3c.css.values.CssUnicodeRange`.

use std::fmt;

use crate::util::ApplContext;
use crate::values::{fixed_type, types};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CssUnicodeRange {
    value: String,
}

fixed_type!(CssUnicodeRange, types::CSS_UNICODE_RANGE);

impl CssUnicodeRange {
    pub fn new() -> CssUnicodeRange {
        CssUnicodeRange::default()
    }

    /// `new CssUnicodeRange(value)`.
    pub fn with_value(s: &str) -> CssUnicodeRange {
        CssUnicodeRange {
            value: s.to_string(),
        }
    }

    pub fn set(&mut self, s: &str, _ac: &ApplContext) {
        self.value = s.to_string();
    }

    /// `get()`.
    pub fn get(&self) -> &str {
        &self.value
    }
}

impl fmt::Display for CssUnicodeRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.value)
    }
}
