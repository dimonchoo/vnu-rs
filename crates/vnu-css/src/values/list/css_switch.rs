//! `org.w3c.css.values.CssSwitch`.

use std::fmt;

use crate::util::{ApplContext, InvalidParam};
use crate::values::{fixed_type, types};

pub const SLASH: char = '/';

/// The `/` separator (`font: 12px/1.5 serif`).
#[derive(Clone, Debug, PartialEq)]
pub struct CssSwitch {
    switch_char: char,
}

fixed_type!(CssSwitch, types::CSS_SWITCH);

impl Default for CssSwitch {
    fn default() -> Self {
        CssSwitch::new()
    }
}

impl CssSwitch {
    pub fn new() -> CssSwitch {
        CssSwitch { switch_char: SLASH }
    }

    /// Java's `trim()` result is discarded, so anything but one char fails.
    pub fn set(&mut self, s: &str, _ac: &ApplContext) -> Result<(), InvalidParam> {
        let mut chars = s.chars();
        let (Some(c), None) = (chars.next(), chars.next()) else {
            return Err(InvalidParam::new("value", &[s]));
        };
        self.switch_char = c;
        if c != SLASH {
            return Err(InvalidParam::new("value", &[s]));
        }
        Ok(())
    }
}

impl fmt::Display for CssSwitch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.switch_char)
    }
}
