//! `org.w3c.css.values.CssUnitsCSS3`: the CSS3 units, plus the shared
//! "number followed by a unit" split every dimension's `set` does.

use crate::util::InvalidParam;
use crate::values::decimal::BigDecimal;

pub const RELATIVE_LENGTH_UNITS: &[&str] = &[
    "em", "rem", "ex", "rex", "cap", "rcap", "ch", "rch", "ic", "ric", "lh", "rlh", "vw", "svw",
    "lvw", "dvw", "vh", "svh", "lvh", "dvh", "vi", "svi", "lvi", "dvi", "vb", "svb", "lvb", "dvb",
    "vmin", "svmin", "lvmin", "dvnim", "vmax", "svmax", "lvmax", "dvmax",
];
pub const ABSOLUTE_LENGTH_UNITS: &[&str] = &["in", "cm", "mm", "pt", "pc", "px", "q"];
pub const ANGLE_UNITS: &[&str] = &["deg", "grad", "rad", "turn"];
pub const FLEX_UNIT: &str = "fr";
pub const VOLUME_UNIT: &str = "db";
pub const SEMITONE_UNIT: &str = "st";
pub const TIME_UNITS: &[&str] = &["ms", "s"];
pub const FREQUENCY_UNITS: &[&str] = &["khz", "hz"];
pub const RESOLUTION_UNITS: &[&str] = &["dpi", "dpcm", "dppx", "x"];

/// `angle_mult[i]`: degrees per unit.
pub fn angle_mult(i: usize) -> BigDecimal {
    match i {
        0 => BigDecimal::one(),
        1 => BigDecimal::value_of_f64(9.0 / 10.0),
        2 => BigDecimal::value_of_f64(180.0 / std::f64::consts::PI),
        _ => BigDecimal::from_i64(360),
    }
}

/// `time_mult[i]`: seconds per unit.
pub fn time_mult(i: usize) -> BigDecimal {
    match i {
        0 => BigDecimal::value_of_f64(0.001),
        _ => BigDecimal::one(),
    }
}

/// `frequency_mult[i]`: hertz per unit.
pub fn frequency_mult(i: usize) -> BigDecimal {
    match i {
        0 => BigDecimal::from_i64(1000),
        _ => BigDecimal::one(),
    }
}

/// The split all dimension `set` methods share: lowercase `s`, then walk back
/// from the end over `a`..`z`. Returns the lowercase text and the index where
/// the unit starts. Throws `unit` with the original text when no letter ends it.
pub(crate) fn split_dimension(s: &str) -> Result<(String, usize), InvalidParam> {
    let low_s = s.to_lowercase();
    let bytes = low_s.as_bytes();
    let length = bytes.len();
    if length == 0 {
        // Java: charAt(-1), a StringIndexOutOfBoundsException.
        return Err(InvalidParam::new("unit", &[s]));
    }
    let mut unit_idx = length - 1;
    let mut c = bytes[unit_idx];
    while unit_idx > 0 && c.is_ascii_lowercase() {
        unit_idx -= 1;
        c = bytes[unit_idx];
    }
    if unit_idx == length - 1 {
        return Err(InvalidParam::new("unit", &[s]));
    }
    Ok((low_s, unit_idx + 1))
}

/// `new BigDecimal(num_s)`, with the `NumberFormatException` turned into
/// `invalid-number`.
pub(crate) fn parse_number(num_s: &str) -> Result<BigDecimal, InvalidParam> {
    BigDecimal::parse(num_s)
        .map_err(|e| e.or_invalid(|| InvalidParam::new("invalid-number", &[num_s])))
}

/// `parseLengthUnit`: the matched unit and whether it is absolute.
pub(crate) fn parse_length_unit(unit: &str) -> Result<(&'static str, bool), InvalidParam> {
    if let Some(u) = RELATIVE_LENGTH_UNITS.iter().find(|u| **u == unit) {
        return Ok((u, false));
    }
    match ABSOLUTE_LENGTH_UNITS.iter().find(|u| **u == unit) {
        Some(u) => Ok((u, true)),
        None => Err(InvalidParam::new("unit", &[unit])),
    }
}

/// Lookup in a unit table, returning the matched unit and its index.
pub(crate) fn parse_unit(
    unit: &str,
    table: &[&'static str],
) -> Result<(&'static str, usize), InvalidParam> {
    match table.iter().position(|u| *u == unit) {
        Some(i) => Ok((table[i], i)),
        None => Err(InvalidParam::new("unit", &[unit])),
    }
}

/// `CssFlexibleLength`, `CssSemitone` and `CssVolume` are the same class with
/// one unit each: `$zero_as_0` says whether zero prints as plain `0`, and
/// `$label` is the first `checkEqualsZero` message argument.
macro_rules! simple_dimension {
    ($name:ident, $type_id:expr, $unit:expr, $zero_as_0:expr, $label:expr) => {
        #[derive(Clone, Debug)]
        pub struct $name {
            value: $crate::values::BigDecimal,
            /// Java leaves it null until `set`; prints as `null` then.
            unit: Option<&'static str>,
            contains_variable: bool,
        }

        $crate::values::fixed_type!($name, $type_id);

        impl Default for $name {
            fn default() -> Self {
                $name::new()
            }
        }

        impl $name {
            pub fn new() -> $name {
                $name {
                    value: $crate::values::BigDecimal::zero(),
                    unit: None,
                    contains_variable: false,
                }
            }

            pub fn set(
                &mut self,
                s: &str,
                _ac: &$crate::util::ApplContext,
            ) -> Result<(), $crate::util::InvalidParam> {
                let (low_s, unit_idx) = $crate::values::units::split_dimension(s)?;
                if &low_s[unit_idx..] != $unit {
                    return Err($crate::util::InvalidParam::new(
                        "unit",
                        &[&low_s[unit_idx..]],
                    ));
                }
                self.unit = Some($unit);
                self.value = $crate::values::units::parse_number(&low_s[..unit_idx])?;
                Ok(())
            }

            pub fn float_value(&self) -> f32 {
                self.value.float_value()
            }

            pub fn get_value(&self) -> &$crate::values::BigDecimal {
                &self.value
            }

            pub fn get_unit(&self) -> Option<&'static str> {
                self.unit
            }
        }

        impl $crate::values::CssCheckableValue for $name {
            fn get_type(&self) -> i32 {
                Self::TYPE
            }
            $crate::values::variable_flag!();

            fn set_value(&mut self, v: $crate::values::BigDecimal) {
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

            fn check_equals_zero(
                &self,
                ac: &$crate::util::ApplContext,
                callername: &str,
            ) -> Result<(), $crate::util::InvalidParam> {
                self.check_equals_zero_messages(ac, &[$label, &self.to_string(), callername])
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                if $zero_as_0 && self.value.is_zero() {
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

        impl PartialEq for $name {
            fn eq(&self, other: &Self) -> bool {
                self.value == other.value && self.unit == other.unit
            }
        }
    };
}
pub(crate) use simple_dimension;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_dimensions() {
        assert_eq!(split_dimension("10PX").unwrap(), ("10px".to_string(), 2));
        assert_eq!(split_dimension("em").unwrap(), ("em".to_string(), 1));
        assert_eq!(split_dimension("10").unwrap_err().error_type, "unit");
        assert_eq!(parse_length_unit("q").unwrap(), ("q", true));
        assert!(parse_length_unit("dvmin").is_err());
    }
}
