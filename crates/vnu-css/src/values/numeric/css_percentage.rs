//! `org.w3c.css.values.CssPercentage`.

use std::fmt;

use crate::util::{ApplContext, InvalidParam};
use crate::values::decimal::BigDecimal;
use crate::values::{CssCheckableValue, fixed_type, types, variable_flag};

#[derive(Clone, Debug)]
pub struct CssPercentage {
    value: BigDecimal,
    contains_variable: bool,
}

fixed_type!(CssPercentage, types::CSS_PERCENTAGE);

impl Default for CssPercentage {
    fn default() -> Self {
        CssPercentage::new()
    }
}

impl CssPercentage {
    pub fn new() -> CssPercentage {
        CssPercentage::with_big_decimal(BigDecimal::zero())
    }

    /// `new CssPercentage(int)`.
    pub fn with_int(value: i32) -> CssPercentage {
        CssPercentage::with_big_decimal(BigDecimal::from_i64(value as i64))
    }

    /// `new CssPercentage(float)`.
    pub fn with_float(value: f32) -> CssPercentage {
        CssPercentage::with_big_decimal(BigDecimal::from_f32_exact(value))
    }

    /// `new CssPercentage(BigDecimal)`.
    pub fn with_big_decimal(value: BigDecimal) -> CssPercentage {
        CssPercentage {
            value,
            contains_variable: false,
        }
    }

    pub fn set(&mut self, s: &str, _ac: &ApplContext) -> Result<(), InvalidParam> {
        let Some(num) = s.strip_suffix('%') else {
            return Err(InvalidParam::new("percent", &[s]));
        };
        // Java throws NumberFormatException here.
        self.value = BigDecimal::parse(num)
            .map_err(|e| e.or_invalid(|| InvalidParam::new("invalid-number", &[num])))?;
        Ok(())
    }

    pub fn get_value(&self) -> &BigDecimal {
        &self.value
    }

    /// `floatValue()`.
    pub fn float_value(&self) -> f32 {
        self.value.float_value()
    }

    /// `checkLowerEqualThan(ac, d, property)`.
    pub fn check_lower_equal_than(&self, _ac: &ApplContext, d: f64) -> Result<(), InvalidParam> {
        let other = BigDecimal::value_of_f64(d);
        if self.value.compare_to(&other).is_gt() {
            return Err(InvalidParam::new(
                "lowerequal",
                &[&self.to_string(), &other.to_plain_string()],
            ));
        }
        Ok(())
    }

    /// `warnLowerEqualThan`: warnings are off, so only the condition.
    pub fn warn_lower_equal_than(&self, _ac: &ApplContext, d: f64) -> bool {
        !self.value.compare_to(&BigDecimal::value_of_f64(d)).is_gt()
    }
}

impl CssCheckableValue for CssPercentage {
    fn get_type(&self) -> i32 {
        Self::TYPE
    }
    variable_flag!();

    fn set_value(&mut self, v: BigDecimal) {
        self.value = v;
    }

    fn is_positive(&self) -> bool {
        self.value.signum() >= 0
    }

    fn is_strictly_positive(&self) -> bool {
        self.value.signum() == 1
    }

    fn is_zero(&self) -> bool {
        self.value.is_zero()
    }

    fn check_equals_zero(&self, ac: &ApplContext, callername: &str) -> Result<(), InvalidParam> {
        self.check_equals_zero_messages(ac, &["percentage", &self.to_string(), callername])
    }
}

impl fmt::Display for CssPercentage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}%", self.value.to_plain_string())
    }
}

impl PartialEq for CssPercentage {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_percentages() {
        let ac = ApplContext::default();
        let mut p = CssPercentage::new();
        p.set("50.0%", &ac).unwrap();
        assert_eq!(p.to_string(), "50.0%");
        assert_eq!(p.set("50", &ac).unwrap_err().error_type, "percent");
        assert_eq!(CssPercentage::with_float(0.5).to_string(), "0.5%");
        let e = p.check_lower_equal_than(&ac, 10.0).unwrap_err();
        assert_eq!(e.error_type, "lowerequal");
    }
}
