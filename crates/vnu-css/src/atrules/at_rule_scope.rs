//! `org.w3c.css.atrules.css.AtRuleScope`.

use std::fmt;

/// `@scope (start) to (end)`. Java keeps the `ArrayList<CssSelectors>`;
/// here `start` and `end` hold their `CssSelectors.toArrayString` text.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AtRuleScope {
    pub start: Option<String>,
    pub end: Option<String>,
}

impl AtRuleScope {
    pub fn new() -> AtRuleScope {
        AtRuleScope::default()
    }

    /// `setStart(start)`, with `CssSelectors.toArrayString(start)`.
    pub fn set_start(&mut self, start: Option<String>) {
        self.start = start;
    }

    /// `setEnd(end)`, with `CssSelectors.toArrayString(end)`.
    pub fn set_end(&mut self, end: Option<String>) {
        self.end = end;
    }
}

impl fmt::Display for AtRuleScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("@scope")?;
        if let Some(start) = &self.start {
            write!(f, " ({start})")?;
        }
        if let Some(end) = &self.end {
            write!(f, " to ({end})")?;
        }
        Ok(())
    }
}
