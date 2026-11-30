//! `org.w3c.css.atrules.css.AtRuleSupports`.

use std::fmt;

use super::supports::SupportsFeature;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AtRuleSupports {
    pub all_supports_rule: Option<Vec<SupportsFeature>>,
}

impl AtRuleSupports {
    pub fn new() -> AtRuleSupports {
        AtRuleSupports::default()
    }

    /// `addFeature(feature, ac)`.
    pub fn add_feature(&mut self, feature: SupportsFeature) {
        self.all_supports_rule
            .get_or_insert_with(Vec::new)
            .push(feature);
    }
}

impl fmt::Display for AtRuleSupports {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("@supports")?;
        for feature in self.all_supports_rule.iter().flatten() {
            write!(f, " {feature}")?;
        }
        Ok(())
    }
}
