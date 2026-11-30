//! `org.w3c.css.values.CssBracket`.

use std::fmt;

use crate::util::{ApplContext, InvalidParam};
use crate::values::{fixed_type, types};

pub const LEFT_BRACKET: char = '[';
pub const RIGHT_BRACKET: char = ']';

/// `[` or `]` in a grid line names list.
#[derive(Clone, Debug, PartialEq)]
pub struct CssBracket {
    bracket_char: char,
}

fixed_type!(CssBracket, types::CSS_BRACKET);

impl Default for CssBracket {
    fn default() -> Self {
        CssBracket::new()
    }
}

impl CssBracket {
    /// `new CssBracket()`: a space, which is invalid.
    pub fn new() -> CssBracket {
        CssBracket { bracket_char: ' ' }
    }

    /// Java's `trim()` result is discarded, so anything but one char fails.
    pub fn set(&mut self, s: &str, _ac: &ApplContext) -> Result<(), InvalidParam> {
        let mut chars = s.chars();
        let (Some(c), None) = (chars.next(), chars.next()) else {
            return Err(InvalidParam::new("value", &[s]));
        };
        self.bracket_char = c;
        if c != LEFT_BRACKET && c != RIGHT_BRACKET {
            return Err(InvalidParam::new("value", &[s]));
        }
        Ok(())
    }

    pub fn is_left(&self) -> bool {
        self.bracket_char == LEFT_BRACKET
    }

    pub fn is_right(&self) -> bool {
        self.bracket_char == RIGHT_BRACKET
    }
}

impl fmt::Display for CssBracket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.bracket_char)
    }
}
