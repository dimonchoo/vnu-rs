//! `org.w3c.css.values.CssResolution`.

use std::fmt;

use crate::util::{ApplContext, InvalidParam};
use crate::values::decimal::BigDecimal;
use crate::values::units::{RESOLUTION_UNITS, parse_number, parse_unit, split_dimension};
use crate::values::{fixed_type, types};

#[derive(Clone, Debug)]
pub struct CssResolution {
    /// Java leaves it null until `set`; zero here.
    value: BigDecimal,
    /// Java leaves it null until `set`; prints as `null` then.
    unit: Option<&'static str>,
    is_int: bool,
}

fixed_type!(CssResolution, types::CSS_RESOLUTION);

impl Default for CssResolution {
    fn default() -> Self {
        CssResolution::new()
    }
}

impl CssResolution {
    pub fn new() -> CssResolution {
        CssResolution {
            value: BigDecimal::zero(),
            unit: None,
            is_int: false,
        }
    }

    pub fn set(&mut self, s: &str, _ac: &ApplContext) -> Result<(), InvalidParam> {
        let (low_s, unit_idx) = split_dimension(s)?;
        let (unit, _) = parse_unit(&low_s[unit_idx..], RESOLUTION_UNITS)?;
        self.unit = Some(unit);
        self.value = parse_number(&low_s[..unit_idx])?;
        self.is_int = self.value.to_big_integer_exact().is_ok();
        Ok(())
    }

    /// `getFloatValue()`.
    pub fn get_float_value(&self) -> f32 {
        self.value.float_value()
    }

    pub fn get_value(&self) -> &BigDecimal {
        &self.value
    }

    pub fn is_integer(&self) -> bool {
        self.is_int
    }

    pub fn get_unit(&self) -> Option<&'static str> {
        self.unit
    }
}

impl fmt::Display for CssResolution {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let unit = if self.value.is_zero() {
            "dpi"
        } else {
            self.unit.unwrap_or("null")
        };
        write!(f, "{}{}", self.value.to_plain_string(), unit)
    }
}

impl PartialEq for CssResolution {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value && self.unit == other.unit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_resolutions() {
        let ac = ApplContext::default();
        let mut r = CssResolution::new();
        r.set("2X", &ac).unwrap();
        assert_eq!(r.to_string(), "2x");
        assert!(r.is_integer());
        r.set("0dppx", &ac).unwrap();
        assert_eq!(r.to_string(), "0dpi");
        assert_eq!(r.set("2dpx", &ac).unwrap_err().error_type, "unit");
    }
}
