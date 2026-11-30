//! `org.w3c.css.atrules.css.AtRuleViewport`.

use std::fmt;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AtRuleViewport;

impl AtRuleViewport {
    pub fn new() -> AtRuleViewport {
        AtRuleViewport
    }
}

impl fmt::Display for AtRuleViewport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("@viewport")
    }
}
