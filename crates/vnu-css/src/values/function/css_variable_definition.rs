//! `org.w3c.css.values.CssVariableDefinition`.

use std::fmt;

use crate::util::ApplContext;
use crate::values::{CssExpression, fixed_type, types};

/// The value of a custom property declaration: a parsed expression, or the
/// raw text when it could not be parsed.
#[derive(Clone, Debug, Default)]
pub struct CssVariableDefinition {
    pub expression: Option<CssExpression>,
    pub unparsable_value: Option<String>,
}

fixed_type!(CssVariableDefinition, types::CSS_VARIABLE_DEFINITION);

impl CssVariableDefinition {
    pub fn new() -> CssVariableDefinition {
        CssVariableDefinition::default()
    }

    /// `new CssVariableDefinition(CssExpression)`: an empty expression is
    /// an empty unparsable value.
    pub fn with_expression(exp: CssExpression) -> CssVariableDefinition {
        if exp.get_count() > 0 {
            CssVariableDefinition {
                expression: Some(exp),
                unparsable_value: None,
            }
        } else {
            CssVariableDefinition {
                expression: None,
                unparsable_value: Some(String::new()),
            }
        }
    }

    /// `new CssVariableDefinition(String)`.
    pub fn with_string(s: &str) -> CssVariableDefinition {
        CssVariableDefinition {
            expression: None,
            unparsable_value: Some(s.to_string()),
        }
    }

    pub fn size(&self) -> usize {
        self.expression.as_ref().map_or(0, CssExpression::get_count)
    }

    /// `set(CssExpression, ac)`.
    pub fn set_expression(&mut self, exp: CssExpression, _ac: &ApplContext) {
        self.expression = Some(exp);
    }

    /// `set(String, ac)`.
    pub fn set(&mut self, s: &str, _ac: &ApplContext) {
        self.unparsable_value = Some(s.to_string());
    }
}

impl fmt::Display for CssVariableDefinition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (&self.expression, &self.unparsable_value) {
            (Some(e), _) => fmt::Display::fmt(e, f),
            (None, Some(s)) => f.write_str(s),
            (None, None) => f.write_str("null"),
        }
    }
}

/// Expressions compare by identity in Java, so two definitions with one are
/// never equal here.
impl PartialEq for CssVariableDefinition {
    fn eq(&self, other: &Self) -> bool {
        match &self.expression {
            Some(e) => other.expression.as_ref().is_some_and(|o| e == o),
            None => self.unparsable_value == other.unparsable_value,
        }
    }
}
