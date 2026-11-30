//! `org.w3c.css.values.CssString`.

use std::fmt;

use crate::util::ApplContext;
use crate::values::{fixed_type, types};

/// A string, kept with its quotes as the parser hands it over.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CssString {
    value: String,
}

fixed_type!(CssString, types::CSS_STRING);

impl CssString {
    pub fn new() -> CssString {
        CssString::default()
    }

    /// `new CssString(s)`.
    pub fn with_value(s: &str) -> CssString {
        CssString {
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

impl fmt::Display for CssString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.value)
    }
}
