//! `org.w3c.css.values.CssFunction`.

use std::fmt;

use crate::util::ApplContext;
use crate::values::{CssExpression, fixed_type, types};

/// A function the parser does not know more about: a name and its
/// parameters.
#[derive(Clone, Debug, Default)]
pub struct CssFunction {
    name: String,
    parameters: CssExpression,
}

fixed_type!(CssFunction, types::CSS_FUNCTION);

impl CssFunction {
    pub fn new() -> CssFunction {
        CssFunction::default()
    }

    /// `set(name, parameters)`.
    pub fn with_name(name: &str, parameters: CssExpression) -> CssFunction {
        CssFunction {
            name: name.to_string(),
            parameters,
        }
    }

    /// `set(String, ApplContext)`: does nothing.
    pub fn set(&mut self, _s: &str, _ac: &ApplContext) {}

    /// `set(name, parameters)`.
    pub fn set_function(&mut self, name: &str, parameters: CssExpression) {
        self.name = name.to_string();
        self.parameters = parameters;
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn get_parameters(&self) -> &CssExpression {
        &self.parameters
    }

    pub fn get_parameters_mut(&mut self) -> &mut CssExpression {
        &mut self.parameters
    }
}

impl fmt::Display for CssFunction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}({})",
            self.name,
            self.parameters.to_string_from_start()
        )
    }
}

/// Java compares the names only.
impl PartialEq for CssFunction {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}
