//! `org.w3c.css.atrules.css.AtRulePreference`.

use std::fmt;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AtRulePreference;

impl AtRulePreference {
    pub fn new() -> AtRulePreference {
        AtRulePreference
    }
}

impl fmt::Display for AtRulePreference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("@preference")
    }
}
