//! `org.w3c.css.values.CssVariable`: a `var()` reference.

use std::fmt;

use crate::util::{ApplContext, InvalidParam};
use crate::values::decimal::BigDecimal;
use crate::values::{
    CssAngle, CssCheckableValue, CssExpression, CssFrequency, CssFunction, CssHashIdent, CssIdent,
    CssLength, CssNumber, CssPercentage, CssString, CssTime, CssValue, ValueError, types,
    variable_flag,
};

/// `var(--name)` or `var(--name, fallback)`. When the fallback is a single
/// value, the variable takes its type.
#[derive(Clone, Debug)]
pub struct CssVariable {
    /// Java leaves it null with the default constructor; prints as `null`.
    variable_name: Option<String>,
    computed_type: i32,
    exp: Option<CssExpression>,
    /// The single fallback value, or the single value of the custom
    /// property, when there is one.
    exp_value: Option<CssValue>,
    /// The custom property's value from the style sheet, when not empty.
    variable_expression: Option<CssExpression>,
    contains_variable: bool,
}

impl Default for CssVariable {
    fn default() -> Self {
        CssVariable::new()
    }
}

/// `_isCheckableType`: `CssEnv`'s types plus math functions.
fn is_checkable_type(t: i32) -> bool {
    t == types::CSS_MATH_FUNCTION || crate::values::is_checkable_type(t)
}

impl CssVariable {
    pub const TYPE: i32 = types::CSS_VARIABLE;

    pub fn new() -> CssVariable {
        CssVariable {
            variable_name: None,
            computed_type: types::CSS_UNKNOWN,
            exp: None,
            exp_value: None,
            variable_expression: None,
            contains_variable: false,
        }
    }

    /// `new CssVariable(ac, varname)`.
    pub fn with_name(varname: &str) -> CssVariable {
        CssVariable {
            variable_name: Some(varname.to_string()),
            ..CssVariable::new()
        }
    }

    /// `new CssVariable(ac, varname, expression)`.
    pub fn with_expression(varname: &str, expression: CssExpression) -> CssVariable {
        let mut v = CssVariable::with_name(varname);
        v.set_expression(Some(expression));
        v
    }

    pub fn get_raw_type(&self) -> i32 {
        types::CSS_VARIABLE
    }

    /// The type of the single fallback value, or of the custom property's
    /// single value (see `resolve`).
    pub fn get_type(&self) -> i32 {
        if self.computed_type == types::CSS_UNKNOWN {
            return types::CSS_VARIABLE;
        }
        self.computed_type
    }

    /// `getVariableExpression()`: the custom property's value from the style
    /// sheet.
    pub fn get_variable_expression(&self) -> Option<&CssExpression> {
        self.variable_expression.as_ref()
    }

    /// The `ac.getStyleSheet().getCustomProperty(variable_name)` lookup of
    /// `getType()` and `getVariableExpression()`. Java looks the name up
    /// each time; no declaration is registered between a `var()` and the
    /// check of its declaration, so one lookup when it is parsed is the same.
    /// A type taken from the fallback is kept.
    pub fn resolve(&mut self, ac: &ApplContext) {
        let Some(def) = self
            .variable_name
            .as_deref()
            .and_then(|name| ac.custom_properties.get(name))
            .filter(|def| def.get_count() > 0)
        else {
            return;
        };
        if self.computed_type == types::CSS_UNKNOWN && def.get_count() == 1 {
            self.exp_value = def.get_value().cloned();
            if let Some(v) = &self.exp_value {
                self.computed_type = v.get_type();
            }
        }
        self.variable_expression = Some(def.clone());
    }

    pub fn get_variable_name(&self) -> Option<&str> {
        self.variable_name.as_deref()
    }

    /// The fallback expression.
    pub fn get_expression(&self) -> Option<&CssExpression> {
        self.exp.as_ref()
    }

    pub fn set(&mut self, s: &str, _ac: &ApplContext) -> Result<(), InvalidParam> {
        Err(InvalidParam::new("unrecognize", &[s]))
    }

    /// `set(CssExpression)`.
    pub fn set_expression(&mut self, expression: Option<CssExpression>) {
        if let Some(exp) = &expression
            && exp.get_count() == 1
        {
            self.exp_value = exp.get_value().cloned();
            if let Some(v) = &self.exp_value {
                self.computed_type = v.get_type();
            }
        }
        self.exp = expression;
    }

    /// `get()`: `toString()`.
    pub fn get(&self) -> String {
        self.to_string()
    }

    /// The fallback value; Java throws a `NullPointerException` when none.
    fn exp_value(&self) -> Result<&CssValue, ValueError> {
        self.exp_value.as_ref().ok_or_else(ValueError::null_pointer)
    }

    /// The fallback as a checkable value, when the type is one.
    fn checkable(&self) -> Option<Result<&dyn CssCheckableValue, ValueError>> {
        if !is_checkable_type(self.computed_type) {
            return None;
        }
        Some(self.exp_value().and_then(CssValue::get_checkable_value))
    }

    /// `getCheckableValue()`: itself when the type is checkable.
    pub fn get_checkable_value(&self) -> Result<&dyn CssCheckableValue, ValueError> {
        if is_checkable_type(self.computed_type) {
            return Ok(self);
        }
        Err(ValueError::class_cast())
    }

    pub fn get_checkable_value_mut(&mut self) -> Result<&mut dyn CssCheckableValue, ValueError> {
        if is_checkable_type(self.computed_type) {
            return Ok(self);
        }
        Err(ValueError::class_cast())
    }

    /// The fallback's value when the type is one of `allowed`.
    fn fallback<T>(
        &self,
        allowed: &[i32],
        get: impl Fn(&CssValue) -> Result<T, ValueError>,
    ) -> Result<T, ValueError> {
        if !allowed.contains(&self.computed_type) {
            return Err(ValueError::class_cast());
        }
        get(self.exp_value()?)
    }

    pub fn get_length(&self) -> Result<CssLength, ValueError> {
        self.fallback(
            &[types::CSS_LENGTH, types::CSS_NUMBER],
            CssValue::get_length,
        )
    }

    pub fn get_percentage(&self) -> Result<CssPercentage, ValueError> {
        self.fallback(&[types::CSS_PERCENTAGE], CssValue::get_percentage)
    }

    pub fn get_number(&self) -> Result<CssNumber, ValueError> {
        self.fallback(&[types::CSS_NUMBER], CssValue::get_number)
    }

    pub fn get_time(&self) -> Result<CssTime, ValueError> {
        self.fallback(&[types::CSS_TIME, types::CSS_NUMBER], CssValue::get_time)
    }

    pub fn get_angle(&self) -> Result<CssAngle, ValueError> {
        self.fallback(&[types::CSS_ANGLE, types::CSS_NUMBER], CssValue::get_angle)
    }

    pub fn get_frequency(&self) -> Result<CssFrequency, ValueError> {
        self.fallback(
            &[types::CSS_FREQUENCY, types::CSS_NUMBER],
            CssValue::get_frequency,
        )
    }

    pub fn get_ident(&self) -> Result<&CssIdent, ValueError> {
        if self.computed_type != types::CSS_IDENT {
            return Err(ValueError::class_cast());
        }
        self.exp_value()?.get_ident()
    }

    pub fn get_hash_ident(&self) -> Result<&CssHashIdent, ValueError> {
        if self.computed_type != types::CSS_HASH_IDENT {
            return Err(ValueError::class_cast());
        }
        self.exp_value()?.get_hash_ident()
    }

    pub fn get_string(&self) -> Result<&CssString, ValueError> {
        if self.computed_type != types::CSS_STRING {
            return Err(ValueError::class_cast());
        }
        self.exp_value()?.get_string()
    }

    /// `getFunction()`, with its parameters rewound.
    pub fn get_function(&self) -> Result<CssFunction, ValueError> {
        if self.computed_type != types::CSS_FUNCTION {
            return Err(ValueError::class_cast());
        }
        let mut f = self.exp_value()?.get_function()?;
        f.get_parameters_mut().starts();
        Ok(f)
    }
}

/// Checks go to the single fallback value when its type is checkable, and
/// pass otherwise.
impl CssCheckableValue for CssVariable {
    fn get_type(&self) -> i32 {
        CssVariable::get_type(self)
    }
    variable_flag!();

    fn set_value(&mut self, _v: BigDecimal) {}

    fn is_positive(&self) -> bool {
        matches!(self.checkable(), Some(Ok(c)) if c.is_positive())
    }

    fn is_strictly_positive(&self) -> bool {
        matches!(self.checkable(), Some(Ok(c)) if c.is_strictly_positive())
    }

    fn is_zero(&self) -> bool {
        matches!(self.checkable(), Some(Ok(c)) if c.is_zero())
    }

    fn check_positiveness(&self, ac: &ApplContext, callername: &str) -> Result<(), InvalidParam> {
        match self.checkable() {
            Some(c) => c?.check_positiveness(ac, callername),
            None => Ok(()),
        }
    }

    fn check_strict_positiveness(
        &self,
        ac: &ApplContext,
        callername: &str,
    ) -> Result<(), InvalidParam> {
        match self.checkable() {
            Some(c) => c?.check_strict_positiveness(ac, callername),
            None => Ok(()),
        }
    }

    fn warn_positiveness(&self, ac: &ApplContext, callername: &str) -> bool {
        matches!(self.checkable(), Some(Ok(c)) if c.warn_positiveness(ac, callername))
    }

    fn check_equals_zero(&self, ac: &ApplContext, callername: &str) -> Result<(), InvalidParam> {
        match self.checkable() {
            Some(c) => c?.check_equals_zero(ac, callername),
            None => Ok(()),
        }
    }

    fn warn_equals_zero(&self, ac: &ApplContext, callername: &str) -> bool {
        matches!(self.checkable(), Some(Ok(c)) if c.warn_equals_zero(ac, callername))
    }

    fn check_integer(&self, ac: &ApplContext, callername: &str) -> Result<(), InvalidParam> {
        match self.checkable() {
            Some(c) => c?.check_integer(ac, callername),
            None => Ok(()),
        }
    }
}

impl fmt::Display for CssVariable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "var({}", self.variable_name.as_deref().unwrap_or("null"))?;
        if let Some(exp) = &self.exp {
            write!(f, ", {}", exp.to_string_from_start())?;
        }
        f.write_str(")")
    }
}

/// Java compares the names only.
impl PartialEq for CssVariable {
    fn eq(&self, other: &Self) -> bool {
        self.variable_name == other.variable_name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_types() {
        let v = CssVariable::with_name("--a");
        assert_eq!(v.to_string(), "var(--a)");
        assert_eq!(v.get_type(), types::CSS_VARIABLE);
        assert!(v.get_length().is_err());

        let mut n = CssNumber::new();
        n.set("-2", &ApplContext::default()).unwrap();
        let mut exp = CssExpression::new();
        exp.add_value(n);
        let v = CssVariable::with_expression("--b", exp);
        assert_eq!(v.to_string(), "var(--b, -2)");
        assert_eq!(v.get_type(), types::CSS_NUMBER);
        assert_eq!(v.get_number().unwrap().to_string(), "-2");
        let e = v
            .check_positiveness(&ApplContext::default(), "width")
            .unwrap_err();
        assert_eq!(e.error_type, "negative-value");
        assert_eq!(v, CssVariable::with_name("--b"));
    }
}
