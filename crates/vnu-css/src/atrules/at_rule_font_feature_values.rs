//! `org.w3c.css.atrules.css.AtRuleFontFeatureValues`.

use std::fmt;

/// `@font-feature-values <family-name>`. Java prints the target's
/// `getType()` (a `CssTypes` int), so only that is kept.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AtRuleFontFeatureValues {
    pub target_type: Option<i32>,
}

impl AtRuleFontFeatureValues {
    pub fn new() -> AtRuleFontFeatureValues {
        AtRuleFontFeatureValues::default()
    }
}

impl fmt::Display for AtRuleFontFeatureValues {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("@font-feature-values")?;
        if let Some(t) = self.target_type {
            write!(f, " {t}")?;
        }
        Ok(())
    }
}
