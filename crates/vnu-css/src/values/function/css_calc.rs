//! `org.w3c.css.values.CssCalc`.

use std::fmt;

use crate::util::{ApplContext, InvalidParam};
use crate::values::decimal::BigDecimal;
use crate::values::{
    CssAngle, CssCheckableValue, CssFrequency, CssLength, CssNumber, CssPercentage, CssTime,
    CssValue, ValueError, operator, types, variable_flag,
};

/// A `calc()` node: `val1`, or `val1 <operator> val2`. Nested sums and
/// products are nested `CssCalc`s; only the outermost prints `calc(`.
#[derive(Clone, Debug)]
pub struct CssCalc {
    computed_type: i32,
    val1: Option<CssValue>,
    val2: Option<CssValue>,
    /// `'\0'` until `add_right_side`.
    operator: char,
    has_paren: bool,
    implicit_function: bool,
    contains_variable: bool,
}

impl Default for CssCalc {
    fn default() -> Self {
        CssCalc::new()
    }
}

/// `valueHasVar`: a `var()`, or a checkable value marked as holding one.
fn value_has_var(value: &CssValue) -> bool {
    value.get_raw_type() == types::CSS_VARIABLE
        || (value.is_checkable_value()
            && value
                .get_checkable_value()
                .is_ok_and(|c| c.has_css_variable()))
}

/// `_checkAcceptableType`: the types `calc()` can resolve to.
pub(crate) fn is_acceptable_type(t: i32) -> bool {
    matches!(
        t,
        types::CSS_PERCENTAGE
            | types::CSS_LENGTH
            | types::CSS_NUMBER
            | types::CSS_ANGLE
            | types::CSS_FREQUENCY
            | types::CSS_TIME
    )
}

impl CssCalc {
    pub const TYPE: i32 = types::CSS_CALC;

    /// `new CssCalc()`.
    pub fn new() -> CssCalc {
        CssCalc {
            computed_type: types::CSS_UNKNOWN,
            val1: None,
            val2: None,
            operator: '\0',
            has_paren: false,
            implicit_function: true,
            contains_variable: false,
        }
    }

    /// `new CssCalc(ac, value)`.
    pub fn with_value(value: impl Into<CssValue>) -> CssCalc {
        let value = value.into();
        CssCalc {
            contains_variable: value_has_var(&value),
            computed_type: value.get_type(),
            val1: Some(value),
            ..CssCalc::new()
        }
    }

    pub fn get_raw_type(&self) -> i32 {
        types::CSS_CALC
    }

    pub fn get_type(&self) -> i32 {
        self.computed_type
    }

    /// `setImplicitFunction`: false makes it print as `calc(...)`.
    pub fn set_implicit_function(&mut self, v: bool) {
        self.implicit_function = v;
    }

    pub fn set(&mut self, s: &str, _ac: &ApplContext) -> Result<(), InvalidParam> {
        Err(InvalidParam::new("unrecognize", &[s]))
    }

    /// `setLeftSide`.
    pub fn set_left_side(&mut self, value: impl Into<CssValue>) -> Result<(), InvalidParam> {
        if let Some(v1) = &self.val1 {
            return Err(InvalidParam::new("unrecognized", &[&v1.to_string()]));
        }
        let value = value.into();
        if value_has_var(&value) {
            self.contains_variable = true;
        }
        self.val1 = Some(value);
        Ok(())
    }

    /// `addRightSide(oper, value)`: `oper` is the operator token, of which
    /// only the last char counts.
    pub fn add_right_side(
        &mut self,
        oper: &str,
        value: impl Into<CssValue>,
    ) -> Result<(), ValueError> {
        let last = oper.chars().last().map(String::from).unwrap_or_default();
        self.operator = match last.as_str() {
            "+" => operator::PLUS,
            "-" => operator::MINUS,
            "*" => operator::MUL,
            "/" => operator::DIV,
            _ => return Err(InvalidParam::new("operator", &[&last]).into()),
        };
        let value = value.into();
        if value_has_var(&value) {
            self.contains_variable = true;
        }
        self.val2 = Some(value);
        self.compute_resulting_type()
    }

    /// `setParenthesis`.
    pub fn set_parenthesis(&mut self) {
        self.has_paren = true;
    }

    pub fn validate(&mut self) -> Result<(), ValueError> {
        self.compute_resulting_type()
    }

    fn check_acceptable_type(&self, t: i32) -> Result<i32, InvalidParam> {
        if !is_acceptable_type(t) {
            return Err(InvalidParam::new(
                "invalidtype",
                &[&self.to_string_unprefixed()],
            ));
        }
        Ok(t)
    }

    fn compute_resulting_type(&mut self) -> Result<(), ValueError> {
        if self.contains_variable {
            return Ok(());
        }
        let val1 = self
            .val1
            .as_ref()
            .ok_or_else(|| ValueError::npe_get_type("this.val1"))?;
        let t1 = val1.get_type();
        let Some(val2) = &self.val2 else {
            self.computed_type = self.check_acceptable_type(t1)?;
            return Ok(());
        };
        let t2 = val2.get_type();
        let err = |t: &str| -> ValueError {
            InvalidParam::new(t, &[&self.to_string_unprefixed()]).into()
        };
        self.computed_type = match self.operator {
            operator::MUL => {
                if t1 == types::CSS_NUMBER {
                    self.check_acceptable_type(t2)?
                } else if t2 == types::CSS_NUMBER {
                    self.check_acceptable_type(t1)?
                } else {
                    return Err(err("operandnumber"));
                }
            }
            operator::DIV => {
                if t2 != types::CSS_NUMBER {
                    return Err(err("divisortype"));
                }
                if val2.get_number()?.is_zero() {
                    return Err(err("divzero"));
                }
                self.check_acceptable_type(t1)?
            }
            operator::PLUS | operator::MINUS => {
                if t1 == t2 {
                    self.check_acceptable_type(t1)?
                } else if t1 == types::CSS_PERCENTAGE {
                    self.check_acceptable_type(t2)?
                } else if t2 == types::CSS_PERCENTAGE {
                    self.check_acceptable_type(t1)?
                } else if t1 == types::CSS_NUMBER && val1.get_number()?.is_zero() {
                    self.check_acceptable_type(t2)?
                } else if t2 == types::CSS_NUMBER && val2.get_number()?.is_zero() {
                    self.check_acceptable_type(t1)?
                } else {
                    return Err(err("incompatibletypes"));
                }
            }
            _ => self.check_acceptable_type(t1)?,
        };
        Ok(())
    }

    /// `get()`: `toString()`.
    pub fn get(&self) -> String {
        self.to_string()
    }

    /// `toStringUnprefixed()`: without the outer `calc(`.
    pub(crate) fn to_string_unprefixed(&self) -> String {
        fn side(sb: &mut String, v: &CssValue) {
            match v {
                CssValue::Calc(c) if c.implicit_function => sb.push_str(&c.to_string_unprefixed()),
                _ => sb.push_str(&v.to_string()),
            }
        }
        let mut sb = String::new();
        if self.has_paren {
            sb.push('(');
        }
        match &self.val1 {
            Some(v) => side(&mut sb, v),
            // Java throws a NullPointerException.
            None => sb.push_str("null"),
        }
        if let Some(v2) = &self.val2 {
            sb.push(' ');
            sb.push(self.operator);
            sb.push(' ');
            side(&mut sb, v2);
        }
        if self.has_paren {
            sb.push(')');
        }
        sb
    }

    /// The value of the computed type on either side, as the getters below
    /// look it up: first `want`, then a number.
    fn pick<T>(
        &self,
        want: i32,
        get: impl Fn(&CssValue) -> Result<T, ValueError>,
    ) -> Result<T, ValueError> {
        for t in [want, types::CSS_NUMBER] {
            if self.computed_type != t {
                continue;
            }
            let v1 = self
                .val1
                .as_ref()
                .ok_or_else(|| ValueError::npe_get_type("this.val1"))?;
            if v1.get_type() == t {
                return get(v1);
            }
            let v2 = self
                .val2
                .as_ref()
                .ok_or_else(|| ValueError::npe_get_type("this.val2"))?;
            if v2.get_type() == t {
                return get(v2);
            }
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

/// The value is not computed, so every check passes.
impl CssCheckableValue for CssCalc {
    fn get_type(&self) -> i32 {
        self.computed_type
    }
    variable_flag!();

    fn set_value(&mut self, _v: BigDecimal) {}

    fn is_positive(&self) -> bool {
        true
    }

    fn is_strictly_positive(&self) -> bool {
        true
    }

    fn is_zero(&self) -> bool {
        true
    }
}

impl fmt::Display for CssCalc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.implicit_function {
            f.write_str(&self.to_string_unprefixed())
        } else {
            write!(f, "calc({})", self.to_string_unprefixed())
        }
    }
}

impl PartialEq for CssCalc {
    fn eq(&self, other: &Self) -> bool {
        self.val1 == other.val1 && self.val2 == other.val2
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::{CssLength, CssNumber};

    fn num(s: &str) -> CssNumber {
        let mut n = CssNumber::new();
        n.set(s, &ApplContext::default()).unwrap();
        n
    }

    fn len(s: &str) -> CssLength {
        let mut n = CssLength::new();
        n.set(s, &ApplContext::default()).unwrap();
        n
    }

    #[test]
    fn computes_types() {
        let mut c = CssCalc::with_value(len("10px"));
        c.add_right_side("+", num("0")).unwrap();
        assert_eq!(c.get_type(), types::CSS_LENGTH);
        assert_eq!(c.to_string(), "10px + 0");
        c.set_implicit_function(false);
        assert_eq!(c.to_string(), "calc(10px + 0)");

        let mut c = CssCalc::with_value(len("10px"));
        let e = c.add_right_side("/", num("0")).unwrap_err();
        assert_eq!(e.invalid().unwrap().error_type, "divzero");

        let mut c = CssCalc::with_value(len("10px"));
        let e = c.add_right_side(" +", num("2")).unwrap_err();
        assert_eq!(e.invalid().unwrap().error_type, "incompatibletypes");

        let mut c = CssCalc::with_value(len("1px"));
        c.add_right_side("*", num("2")).unwrap();
        let mut outer = CssCalc::with_value(c);
        outer.add_right_side("-", len("3px")).unwrap();
        outer.set_implicit_function(false);
        assert_eq!(outer.to_string(), "calc(1px * 2 - 3px)");
        assert_eq!(outer.get_length().unwrap().to_string(), "1px");
    }
}
