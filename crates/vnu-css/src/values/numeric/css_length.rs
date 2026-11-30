//! `org.w3c.css.values.CssLength`.

use std::fmt;

use crate::util::{ApplContext, InvalidParam};
use crate::values::decimal::BigDecimal;
use crate::values::units::{parse_length_unit, parse_number, split_dimension};
use crate::values::{CssCheckableValue, fixed_type, types, variable_flag};

#[derive(Clone, Debug)]
pub struct CssLength {
    value: BigDecimal,
    /// Java leaves it null until `set`; prints as `null` then.
    unit: Option<&'static str>,
    absolute: bool,
    contains_variable: bool,
}

fixed_type!(CssLength, types::CSS_LENGTH);

impl Default for CssLength {
    fn default() -> Self {
        CssLength::new()
    }
}

impl CssLength {
    pub fn new() -> CssLength {
        CssLength {
            value: BigDecimal::zero(),
            unit: None,
            absolute: false,
            contains_variable: false,
        }
    }

    pub fn set(&mut self, s: &str, _ac: &ApplContext) -> Result<(), InvalidParam> {
        let (low_s, unit_idx) = split_dimension(s)?;
        let (unit, absolute) = parse_length_unit(&low_s[unit_idx..])?;
        self.unit = Some(unit);
        self.absolute = absolute;
        self.value = parse_number(&low_s[..unit_idx])?;
        Ok(())
    }

    /// `floatValue()`.
    pub fn float_value(&self) -> f32 {
        self.value.float_value()
    }

    pub fn get_value(&self) -> &BigDecimal {
        &self.value
    }

    pub fn get_unit(&self) -> Option<&'static str> {
        self.unit
    }

    pub fn is_relative(&self) -> bool {
        !self.absolute
    }

    pub fn is_absolute(&self) -> bool {
        self.absolute
    }
}

impl CssCheckableValue for CssLength {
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
        self.check_equals_zero_messages(ac, &["length", &self.to_string(), callername])
    }
}

impl fmt::Display for CssLength {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.value.is_zero() {
            return f.write_str("0");
        }
        write!(
            f,
            "{}{}",
            self.value.to_plain_string(),
            self.unit.unwrap_or("null")
        )
    }
}

impl PartialEq for CssLength {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value && self.unit == other.unit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn len(s: &str) -> Result<CssLength, InvalidParam> {
        let mut l = CssLength::new();
        l.set(s, &ApplContext::default())?;
        Ok(l)
    }

    #[test]
    fn parses_lengths() {
        assert_eq!(len("10PX").unwrap().to_string(), "10px");
        assert_eq!(len("0.0em").unwrap().to_string(), "0");
        assert!(len("1in").unwrap().is_absolute());
        assert_eq!(len("10foo").unwrap_err().error_type, "unit");
        assert_eq!(len("1.2.3px").unwrap_err().error_type, "invalid-number");
        assert_eq!(len("2px").unwrap(), len("2px").unwrap());
    }
}
