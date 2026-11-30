//! `org.w3c.css.atrules.svg.AtRuleColorProfile`.

use std::fmt;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AtRuleColorProfile;

impl AtRuleColorProfile {
    pub fn new() -> AtRuleColorProfile {
        AtRuleColorProfile
    }
}

impl fmt::Display for AtRuleColorProfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("@color-profile")
    }
}
