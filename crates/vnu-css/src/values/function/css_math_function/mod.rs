//! `org.w3c.css.values.CssMathFunction`: `min()`, `max()`, `clamp()`,
//! `round()`, the trigonometric functions and the rest of the CSS math
//! functions other than `calc()`.

use std::fmt;

use crate::util::{ApplContext, InvalidParam};
use crate::values::decimal::BigDecimal;
use crate::values::function::css_calc::is_acceptable_type;
use crate::values::{
    CssAngle, CssCheckableValue, CssFrequency, CssIdent, CssLength, CssNumber, CssPercentage,
    CssTime, CssValue, ValueError, types, variable_flag,
};
use crate::values::{find_ident, unrecognize};

mod compute;

/// The `round()` rounding strategies.
pub const ROUNDING_VALUES: &[&str] = &["nearest", "up", "down", "to-zero"];

#[derive(Clone, Debug)]
pub struct CssMathFunction {
    computed_type: i32,
    /// Java leaves it null until the first value; an empty list here.
    values: Vec<CssValue>,
    /// Lowercase, with the opening parenthesis: `min(`.
    prefix: String,
    contains_variable: bool,
}

/// `isAllowedRounding`.
pub fn is_allowed_rounding(ident: &CssIdent) -> bool {
    find_ident(ident, ROUNDING_VALUES).is_some()
}

impl CssMathFunction {
    pub const TYPE: i32 = types::CSS_MATH_FUNCTION;

    /// `new CssMathFunction(prefix)` and `new CssMathFunction(ac, prefix)`.
    pub fn new(prefix: &str) -> CssMathFunction {
        CssMathFunction {
            computed_type: types::CSS_UNKNOWN,
            values: Vec::new(),
            prefix: prefix.to_lowercase(),
            contains_variable: false,
        }
    }

    /// `new CssMathFunction(ac, prefix, value)`.
    pub fn with_value(prefix: &str, value: impl Into<CssValue>) -> CssMathFunction {
        let value = value.into();
        let mut f = CssMathFunction::new(prefix);
        f.computed_type = value.get_type();
        f.values.push(value);
        // Java ignores the error here.
        if let Ok(t) = f.check_acceptable_type(f.computed_type) {
            f.computed_type = t;
        }
        f
    }

    pub fn get_raw_type(&self) -> i32 {
        types::CSS_MATH_FUNCTION
    }

    pub fn get_type(&self) -> i32 {
        self.computed_type
    }

    pub fn get_prefix(&self) -> &str {
        &self.prefix
    }

    pub fn get_values(&self) -> &[CssValue] {
        &self.values
    }

    pub fn set(&mut self, s: &str, _ac: &ApplContext) -> Result<(), InvalidParam> {
        Err(InvalidParam::new("unrecognize", &[s]))
    }

    /// `addValue`.
    pub fn add_value(&mut self, value: impl Into<CssValue>) -> Result<(), ValueError> {
        self.values.push(value.into());
        self.compute_resulting_type(false)
    }

    pub fn validate(&mut self) -> Result<(), ValueError> {
        self.compute_resulting_type(true)
    }

    /// `get()`: `toString()`.
    pub fn get(&self) -> String {
        self.to_string()
    }

    /// `toStringUnprefixed()`: the values, comma separated.
    pub(crate) fn to_string_unprefixed(&self) -> String {
        let parts: Vec<String> = self.values.iter().map(ToString::to_string).collect();
        parts.join(", ")
    }

    /// The first value of the computed type, as the getters below look it up.
    fn pick<T>(
        &self,
        want: i32,
        get: impl Fn(&CssValue) -> Result<T, ValueError>,
    ) -> Result<T, ValueError> {
        if self.computed_type == want
            && let Some(v) = self.values.iter().find(|v| v.get_type() == want)
        {
            return get(v);
        }
        Err(ValueError::class_cast())
    }

    pub fn get_length(&self) -> Result<CssLength, ValueError> {
        self.pick(types::CSS_LENGTH, CssValue::get_length)
    }

    pub fn get_percentage(&self) -> Result<CssPercentage, ValueError> {
        self.pick(types::CSS_PERCENTAGE, CssValue::get_percentage)
    }

    pub fn get_number(&self) -> Result<CssNumber, ValueError> {
        self.pick(types::CSS_NUMBER, CssValue::get_number)
    }

    pub fn get_time(&self) -> Result<CssTime, ValueError> {
        self.pick(types::CSS_TIME, CssValue::get_time)
    }

    pub fn get_angle(&self) -> Result<CssAngle, ValueError> {
        self.pick(types::CSS_ANGLE, CssValue::get_angle)
    }

    pub fn get_frequency(&self) -> Result<CssFrequency, ValueError> {
        self.pick(types::CSS_FREQUENCY, CssValue::get_frequency)
    }
}

/// The value is dynamic: the checks pass, `isZero` and friends are false.
impl CssCheckableValue for CssMathFunction {
    fn get_type(&self) -> i32 {
        self.computed_type
    }
    variable_flag!();

    fn set_value(&mut self, _v: BigDecimal) {}

    fn is_positive(&self) -> bool {
        false
    }

    fn is_strictly_positive(&self) -> bool {
        false
    }

    fn is_zero(&self) -> bool {
        false
    }

    fn check_positiveness(&self, _ac: &ApplContext, _callername: &str) -> Result<(), InvalidParam> {
        Ok(())
    }

    fn check_strict_positiveness(
        &self,
        _ac: &ApplContext,
        _callername: &str,
    ) -> Result<(), InvalidParam> {
        Ok(())
    }

    fn warn_positiveness(&self, _ac: &ApplContext, _callername: &str) -> bool {
        true
    }

    /// Java only adds a `dynamic` warning.
    fn check_equals_zero(&self, _ac: &ApplContext, _callername: &str) -> Result<(), InvalidParam> {
        Ok(())
    }
}

impl fmt::Display for CssMathFunction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{})", self.prefix, self.to_string_unprefixed())
    }
}

/// Java: every value of `self` has an equal value in `other`.
impl PartialEq for CssMathFunction {
    fn eq(&self, other: &Self) -> bool {
        self.values.iter().all(|v| other.values.contains(v))
    }
}

#[cfg(test)]
mod tests;
