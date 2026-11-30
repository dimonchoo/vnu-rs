//! `org.w3c.css.values.CssTime`.

use std::fmt;

use crate::util::{ApplContext, InvalidParam};
use crate::values::decimal::BigDecimal;
use crate::values::units::{TIME_UNITS, parse_number, parse_unit, split_dimension, time_mult};
use crate::values::{CssCheckableValue, fixed_type, types, variable_flag};

#[derive(Clone, Debug)]
pub struct CssTime {
    value: BigDecimal,
    /// Java leaves it null until `set`; prints as `null` then.
    unit: Option<&'static str>,
    /// Seconds per unit.
    factor: BigDecimal,
    contains_variable: bool,
}

fixed_type!(CssTime, types::CSS_TIME);

impl Default for CssTime {
    fn default() -> Self {
        CssTime::new()
    }
}

impl CssTime {
    pub fn new() -> CssTime {
        CssTime {
            value: BigDecimal::zero(),
            unit: None,
            factor: BigDecimal::one(),
            contains_variable: false,
        }
    }

    /// `new CssTime(Float)`.
    pub fn with_float(value: f32) -> CssTime {
        CssTime {
            value: BigDecimal::from_f32_exact(value),
            ..CssTime::new()
        }
    }

    pub fn set(&mut self, s: &str, _ac: &ApplContext) -> Result<(), InvalidParam> {
        let (low_s, unit_idx) = split_dimension(s)?;
        let (unit, i) = parse_unit(&low_s[unit_idx..], TIME_UNITS)?;
        self.factor = time_mult(i);
        self.unit = Some(unit);
        self.value = parse_number(&low_s[..unit_idx])?;
        Ok(())
    }

    /// `get()`: the value in seconds, as a float.
    pub fn get(&self) -> f32 {
        self.value.multiply(&self.factor).float_value()
    }

    pub fn get_value(&self) -> &BigDecimal {
        &self.value
    }

    pub fn get_unit(&self) -> Option<&'static str> {
        self.unit
    }
}

impl CssCheckableValue for CssTime {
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
        self.check_equals_zero_messages(ac, &["time", &self.to_string(), callername])
    }
}

impl fmt::Display for CssTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.value.is_zero() {
            return write!(f, "{}s", self.value.to_plain_string());
        }
        write!(
            f,
            "{}{}",
            self.value.to_plain_string(),
            self.unit.unwrap_or("null")
        )
    }
}

/// Java compares `get()`, the float seconds, with `Float.equals`.
impl PartialEq for CssTime {
    fn eq(&self, other: &Self) -> bool {
        let (a, b) = (self.get(), other.get());
        (a.is_nan() && b.is_nan()) || a.to_bits() == b.to_bits()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn time(s: &str) -> CssTime {
        let mut t = CssTime::new();
        t.set(s, &ApplContext::default()).unwrap();
        t
    }

    #[test]
    fn parses_times() {
        assert_eq!(time("200MS").to_string(), "200ms");
        assert_eq!(time("0.0ms").to_string(), "0.0s");
        assert_eq!(time("1s"), time("1000ms"));
        assert_eq!(time("0s"), time("-0s"));
    }
}
