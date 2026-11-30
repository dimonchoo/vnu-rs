//! `org.w3c.css.values.CssAngle`.

use std::fmt;

use crate::util::{ApplContext, InvalidParam};
use crate::values::decimal::{BigDecimal, RoundingMode};
use crate::values::units::{ANGLE_UNITS, angle_mult, parse_number, parse_unit, split_dimension};
use crate::values::{CssCheckableValue, fixed_type, types, variable_flag};

#[derive(Clone, Debug)]
pub struct CssAngle {
    value: BigDecimal,
    /// Degrees per unit.
    pub factor: BigDecimal,
    /// Java leaves it null until `set`; prints as `null` then.
    unit: Option<&'static str>,
    contains_variable: bool,
}

fixed_type!(CssAngle, types::CSS_ANGLE);

impl Default for CssAngle {
    fn default() -> Self {
        CssAngle::new()
    }
}

impl CssAngle {
    pub fn new() -> CssAngle {
        CssAngle::with_big_decimal(BigDecimal::zero())
    }

    /// `new CssAngle(float)`.
    pub fn with_float(v: f32) -> CssAngle {
        CssAngle::with_big_decimal(BigDecimal::from_f32_exact(v))
    }

    /// `new CssAngle(BigDecimal)`.
    pub fn with_big_decimal(angle: BigDecimal) -> CssAngle {
        CssAngle {
            value: angle,
            factor: BigDecimal::one(),
            unit: None,
            contains_variable: false,
        }
    }

    /// `setUnit`: only the known units are representable here.
    pub fn set_unit(&mut self, s: &str) {
        self.unit = ANGLE_UNITS.iter().find(|u| **u == s).copied();
    }

    pub fn set(&mut self, s: &str, _ac: &ApplContext) -> Result<(), InvalidParam> {
        let (low_s, unit_idx) = split_dimension(s)?;
        let (unit, i) = parse_unit(&low_s[unit_idx..], ANGLE_UNITS)?;
        self.factor = angle_mult(i);
        self.unit = Some(unit);
        self.value = parse_number(&low_s[..unit_idx])?;
        Ok(())
    }

    /// `getValue()`.
    pub fn get_value(&self) -> f32 {
        self.value.float_value()
    }

    pub fn get_big_decimal_value(&self) -> &BigDecimal {
        &self.value
    }

    pub fn get_unit(&self) -> Option<&'static str> {
        self.unit
    }

    /// Java's `normalize`; the `degree.add(deg360)` result is discarded there,
    /// so negative angles stay negative.
    fn normalize(&self, value: &BigDecimal) -> BigDecimal {
        let deg360 = BigDecimal::from_i64(360);
        let degree = value.multiply(&self.factor);
        if degree.signum() >= 0 && !degree.compare_to(&deg360).is_gt() {
            return value.clone();
        }
        let degree = degree.remainder(&deg360);
        degree
            .divide_scale(&self.factor, 9, RoundingMode::HalfDown)
            .strip_trailing_zeros()
    }

    /// `normalizeValue()`.
    pub fn normalize_value(&mut self) {
        self.value = self.normalize(&self.value);
    }

    /// `getDegree()`.
    pub fn get_degree(&self) -> f32 {
        self.normalize(&self.value)
            .multiply(&self.factor)
            .float_value()
    }
}

impl CssCheckableValue for CssAngle {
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

    /// `BigDecimal.ZERO.equals(normalize(value))`: scale matters, so `0.0deg`
    /// is not zero.
    fn is_zero(&self) -> bool {
        BigDecimal::zero() == self.normalize(&self.value)
    }

    fn check_equals_zero(&self, ac: &ApplContext, callername: &str) -> Result<(), InvalidParam> {
        self.check_equals_zero_messages(ac, &["angle", &self.to_string(), callername])
    }
}

impl fmt::Display for CssAngle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let unit = if self.value.is_zero() {
            "deg"
        } else {
            self.unit.unwrap_or("null")
        };
        write!(f, "{}{}", self.value.to_plain_string(), unit)
    }
}

impl PartialEq for CssAngle {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value && self.unit == other.unit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn angle(s: &str) -> CssAngle {
        let mut a = CssAngle::new();
        a.set(s, &ApplContext::default()).unwrap();
        a
    }

    #[test]
    fn parses_angles() {
        assert_eq!(angle("90DEG").to_string(), "90deg");
        assert_eq!(angle("0turn").to_string(), "0deg");
        assert!(angle("0rad").is_zero());
        assert!(!angle("0.0deg").is_zero());
        assert!(angle("360deg").is_positive());
        assert_eq!(angle("0.5turn").get_degree(), 180.0);
        let mut a = angle("450deg");
        a.normalize_value();
        assert_eq!(a.to_string(), "90deg");
        let mut a = angle("-90deg");
        a.normalize_value();
        assert_eq!(a.to_string(), "-90deg");
    }
}
