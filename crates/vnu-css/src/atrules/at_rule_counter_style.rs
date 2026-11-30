//! `org.w3c.css.atrules.css.AtRuleCounterStyle`.

use std::fmt;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AtRuleCounterStyle {
    pub name: Option<String>,
}

impl AtRuleCounterStyle {
    pub fn new() -> AtRuleCounterStyle {
        AtRuleCounterStyle::default()
    }

    pub fn set_name(&mut self, name: &str) {
        self.name = Some(name.to_string());
    }
}

impl fmt::Display for AtRuleCounterStyle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "@counter-style {}", super::or_null(&self.name))
    }
}
