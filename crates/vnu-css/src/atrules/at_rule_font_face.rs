//! `org.w3c.css.atrules.css.AtRuleFontFace`.

use std::fmt;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AtRuleFontFace;

impl AtRuleFontFace {
    pub fn new() -> AtRuleFontFace {
        AtRuleFontFace
    }
}

impl fmt::Display for AtRuleFontFace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("@font-face")
    }
}
