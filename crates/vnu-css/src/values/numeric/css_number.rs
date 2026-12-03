//! `org.w3c.css.values.CssNumber`.

use std::fmt;

use crate::util::{ApplContext, InvalidParam};
use crate::values::decimal::BigDecimal;
use crate::values::{
    CssAngle, CssCheckableValue, CssFrequency, CssLength, CssPercentage, CssTime, fixed_type,
    types, variable_flag,
};

#[derive(Clone, Debug)]
pub struct CssNumber {
    value: BigDecimal,
    is_int: bool,
    strval: Option<String>,
    relative_color: bool,
    contains_variable: bool,
}

fixed_type!(CssNumber, types::CSS_NUMBER);

impl Default for CssNumber {
    fn default() -> Self {
        CssNumber::new()
    }
}

impl CssNumber {
    /// `new CssNumber()`. Java leaves the value null; it is zero here.
    pub fn new() -> CssNumber {
        CssNumber {
            value: BigDecimal::zero(),
            is_int: false,
            strval: None,
            relative_color: false,
            contains_variable: false,
        }
    }

    /// `new CssNumber(float)`.
    pub fn with_float(value: f32) -> CssNumber {
        CssNumber {
            value: BigDecimal::from_f32_exact(value),
            ..CssNumber::new()
        }
    }

    pub fn set(&mut self, s: &str, _ac: &ApplContext) -> Result<(), InvalidParam> {
        let (negate, val) = if let Some(rest) = s.strip_prefix('-') {
            (true, rest)
        } else if let Some(rest) = s.strip_prefix('+') {
            (false, rest)
        } else {
            (false, s)
        };
        let low = val.to_lowercase();
        match low.as_str() {
            "pi" => {
                self.value = BigDecimal::value_of_f64(std::f64::consts::PI);
                self.is_int = false;
                self.strval = Some("pi".to_string());
            }
            "e" => {
                self.value = BigDecimal::value_of_f64(std::f64::consts::E);
                self.is_int = false;
                self.strval = Some("e".to_string());
            }
            "infinity" => {
                self.value = BigDecimal::value_of_f64(f64::MAX);
                self.is_int = true;
                self.strval = Some("infinity".to_string());
            }
            "a" | "alpha" | "b" | "c" | "g" | "h" | "l" | "r" | "s" | "w" => {
                self.relative_color = true;
                self.value = BigDecimal::one();
                self.is_int = true;
                self.strval = Some(low.clone());
            }
            "nan" => {
                self.value = BigDecimal::from_i64(i64::MAX);
                self.is_int = false;
                self.strval = Some("NaN".to_string());
            }
            _ => {
                // Java throws NumberFormatException here.
                self.value = BigDecimal::parse(val).map_err(|e| {
                    e.or_invalid(|| match first_bad_char(val) {
                        // `new BigDecimal(val)`'s `NumberFormatException`.
                        Some(c) => InvalidParam::runtime(
                            "java.lang.NumberFormatException",
                            format!(
                                "Character {c} is neither a decimal digit number, decimal \
                                 point, nor \"e\" notation exponential mark."
                            ),
                        ),
                        None => InvalidParam::new("invalid-number", &[val]),
                    })
                })?;
                self.is_int = !val.contains('.');
            }
        }
        if negate {
            self.value = self.value.negate();
            if let Some(sv) = &self.strval {
                self.strval = Some(format!("-{sv}"));
            }
        }
        Ok(())
    }

    /// `setIntValue`.
    pub fn set_int_value(&mut self, v: i32) {
        self.is_int = true;
        self.value = BigDecimal::from_i64(v as i64);
    }

    /// `setFloatValue`.
    pub fn set_float_value(&mut self, v: f32) {
        self.is_int = false;
        self.value = BigDecimal::from_f32_exact(v);
    }

    /// `getValue()`.
    pub fn get_value(&self) -> f32 {
        self.value.float_value()
    }

    pub fn get_big_decimal_value(&self) -> &BigDecimal {
        &self.value
    }

    /// Whether this is one of the relative color channel keywords (`r`, `h`, ...).
    pub fn is_relative_color(&self) -> bool {
        self.relative_color
    }

    pub fn get_int(&self) -> Result<i32, InvalidParam> {
        if self.is_int {
            return self
                .value
                .int_value_exact()
                .map_err(|_| InvalidParam::new("out-of-range", &[]));
        }
        Err(InvalidParam::new("invalid-color", &[]))
    }

    pub fn get_length(&self) -> Result<CssLength, InvalidParam> {
        if self.value.is_zero() {
            return Ok(CssLength::new());
        }
        Err(InvalidParam::new("zero", &["length"]))
    }

    pub fn get_percentage(&self) -> Result<CssPercentage, InvalidParam> {
        if self.value.is_zero() {
            return Ok(CssPercentage::new());
        }
        Err(InvalidParam::new(
            "zero",
            &[&self.value.to_string(), "percentage"],
        ))
    }

    pub fn get_time(&self) -> Result<CssTime, InvalidParam> {
        if self.value.is_zero() {
            return Ok(CssTime::new());
        }
        Err(InvalidParam::new(
            "zero",
            &[&self.value.to_string(), "time"],
        ))
    }

    pub fn get_angle(&self) -> Result<CssAngle, InvalidParam> {
        if self.value.is_zero() {
            return Ok(CssAngle::new());
        }
        Err(InvalidParam::new(
            "zero",
            &[&self.value.to_string(), "angle"],
        ))
    }

    pub fn get_frequency(&self) -> Result<CssFrequency, InvalidParam> {
        if self.value.is_zero() {
            return Ok(CssFrequency::new());
        }
        Err(InvalidParam::new(
            "zero",
            &[&self.value.to_string(), "frequency"],
        ))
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

    /// `checkGreaterEqualThan(ac, d, property)`.
    pub fn check_greater_equal_than(&self, _ac: &ApplContext, d: f64) -> Result<(), InvalidParam> {
        let other = BigDecimal::value_of_f64(d);
        if self.value.compare_to(&other).is_lt() {
            return Err(InvalidParam::new(
                "greaterequal",
                &[&self.to_string(), &other.to_plain_string()],
            ));
        }
        Ok(())
    }

    /// `warnLowerEqualThan`: warnings are off, so only the condition.
    pub fn warn_lower_equal_than(&self, _ac: &ApplContext, d: f64) -> bool {
        !self.value.compare_to(&BigDecimal::value_of_f64(d)).is_gt()
    }

    /// `warnGreaterEqualThan`: warnings are off, so only the condition.
    pub fn warn_greater_equal_than(&self, _ac: &ApplContext, d: f64) -> bool {
        !self.value.compare_to(&BigDecimal::value_of_f64(d)).is_lt()
    }
}

impl CssCheckableValue for CssNumber {
    fn get_type(&self) -> i32 {
        Self::TYPE
    }
    variable_flag!();

    fn set_value(&mut self, v: BigDecimal) {
        self.is_int = v.to_big_integer_exact().is_ok();
        self.value = v;
    }

    fn is_integer(&self) -> bool {
        self.is_int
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
        self.check_equals_zero_messages(ac, &["unit", &self.to_string(), callername])
    }

    fn check_integer(&self, _ac: &ApplContext, callername: &str) -> Result<(), InvalidParam> {
        if !self.is_int {
            return Err(InvalidParam::new(
                "integer",
                &[&self.to_string(), callername],
            ));
        }
        Ok(())
    }
}

impl fmt::Display for CssNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.strval {
            Some(s) => f.write_str(s),
            None => f.write_str(&self.value.to_plain_string()),
        }
    }
}

impl PartialEq for CssNumber {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

/// The character `new BigDecimal(s)` rejects as neither a digit, a decimal
/// point nor an exponent mark, when it comes before any exponent. Other
/// failures (and non-ASCII digits) are left to `invalid-number`.
fn first_bad_char(s: &str) -> Option<char> {
    let body = s.strip_prefix(['+', '-']).unwrap_or(s);
    let c = body.chars().find(|c| !(c.is_ascii_digit() || *c == '.'))?;
    (c.is_ascii() && !matches!(c, 'e' | 'E')).then_some(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn num(s: &str) -> CssNumber {
        let mut n = CssNumber::new();
        n.set(s, &ApplContext::default()).unwrap();
        n
    }

    #[test]
    fn parses_numbers() {
        assert_eq!(num("1.50").to_string(), "1.50");
        assert_eq!(num("+3").to_string(), "3");
        assert_eq!(num("-pi").to_string(), "-pi");
        assert_eq!(num("1e3").to_string(), "1000");
        assert!(num("12").is_integer());
        assert!(!num("1.0").is_integer());
        assert_eq!(num("NAN").to_string(), "NaN");
        assert_eq!(num("1.0"), num("1.0"));
        assert_ne!(num("1.0"), num("1"));
    }

    #[test]
    fn checks() {
        let ac = ApplContext::default();
        let e = num("2").check_equals_zero(&ac, "width").unwrap_err();
        assert_eq!(e.error_type, "zero");
        assert!(num("1.5").check_integer(&ac, "z-index").is_err());
        assert_eq!(num("0.0").get_length().unwrap().to_string(), "0");
        let e = num("2").get_percentage().unwrap_err();
        assert_eq!(e.error_type, "zero");
        assert_eq!(num("5").get_int().unwrap(), 5);
        assert!(num("-1").check_positiveness(&ac, "x").is_err());
    }
}
