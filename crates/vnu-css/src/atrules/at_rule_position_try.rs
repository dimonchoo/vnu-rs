//! `org.w3c.css.atrules.css.AtRulePositionTry`.

use std::fmt;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AtRulePositionTry {
    pub name: Option<String>,
}

impl AtRulePositionTry {
    pub fn new() -> AtRulePositionTry {
        AtRulePositionTry::default()
    }

    pub fn set_name(&mut self, name: &str) {
        self.name = Some(name.to_string());
    }
}

impl fmt::Display for AtRulePositionTry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("@position-try")?;
        if let Some(name) = &self.name {
            write!(f, " {name}")?;
        }
        Ok(())
    }
}
