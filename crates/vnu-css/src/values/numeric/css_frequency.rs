//! `org.w3c.css.values.CssFrequency`.

use std::fmt;

use crate::util::{ApplContext, InvalidParam};
use crate::values::decimal::BigDecimal;
use crate::values::units::{
    FREQUENCY_UNITS, frequency_mult, parse_number, parse_unit, split_dimension,
};
use crate::values::{CssCheckableValue, fixed_type, types, variable_flag};

#[derive(Clone, Debug)]
pub struct CssFrequency {
    value: BigDecimal,
    /// Java leaves it null until `set`; prints as `null` then.
    unit: Option<&'static str>,
    /// Hertz per unit.
    factor: BigDecimal,
    contains_variable: bool,
}

fixed_type!(CssFrequency, types::CSS_FREQUENCY);

impl Default for CssFrequency {
    fn default() -> Self {
        CssFrequency::new()
    }
}

impl CssFrequency {
    pub fn new() -> CssFrequency {
        CssFrequency::with_big_decimal(BigDecimal::zero())
    }

    /// `new CssFrequency(BigDecimal)`.
    pub fn with_big_decimal(value: BigDecimal) -> CssFrequency {
        CssFrequency {
            value,
            unit: None,
            factor: BigDecimal::one(),
            contains_variable: false,
        }
    }

    pub fn set(&mut self, s: &str, _ac: &ApplContext) -> Result<(), InvalidParam> {
        let (low_s, unit_idx) = split_dimension(s)?;
        let (unit, i) = parse_unit(&low_s[unit_idx..], FREQUENCY_UNITS)?;
        self.factor = frequency_mult(i);
        self.unit = Some(unit);
        self.value = parse_number(&low_s[..unit_idx])?;
        Ok(())
    }

    /// `get()`: the value in hertz, as a float.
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

impl CssCheckableValue for CssFrequency {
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
        self.check_equals_zero_messages(ac, &["frequency", &self.to_string(), callername])
    }
}

impl fmt::Display for CssFrequency {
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

impl PartialEq for CssFrequency {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value && self.unit == other.unit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_frequencies() {
        let mut f = CssFrequency::new();
        f.set("2kHz", &ApplContext::default()).unwrap();
        assert_eq!(f.to_string(), "2khz");
        assert_eq!(f.get(), 2000.0);
    }
}
