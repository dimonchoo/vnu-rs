//! Arbitrary-precision decimal with the subset of `java.math.BigDecimal`
//! semantics the CSS validator relies on (parsing, `toPlainString`,
//! `toString`, scale-aware `equals`, arithmetic and rounding).

mod arith;
mod format;
mod mag;
#[cfg(test)]
mod tests;

use std::fmt;

pub use format::java_double_to_string;
use mag::{mag_from_u128, mag_mul, trim};

use crate::util::InvalidParam;

/// Rounding modes used by the validator (`java.math.RoundingMode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoundingMode {
    HalfUp,
    HalfDown,
    Ceiling,
}

/// Java `BigDecimal`: `unscaled * 10^-scale`.
///
/// The magnitude is kept as little-endian decimal digits without leading
/// (most significant) zeros; zero is the empty vector and is never negative.
#[derive(Clone, Debug)]
pub struct BigDecimal {
    neg: bool,
    mag: Vec<u8>,
    scale: i32,
}

/// Largest exponent magnitude `parse` accepts (`1e10000`, `1e-10000`).
///
/// Java keeps the exponent as a scale and only expands it in
/// `toPlainString` and in arithmetic: up to about `1e100000000` it prints
/// every digit, near `1e300000000` it runs out of memory and v.Nu drops the
/// declaration without a message. Past this cap the number is that
/// `OutOfMemoryError`, so one short token cannot allocate gigabytes here.
pub const MAX_EXPONENT: i64 = 10_000;

/// Error raised by `new BigDecimal(String)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NumberFormatError {
    /// `NumberFormatException`: not a number, or the scale overflows `int`.
    Syntax,
    /// The exponent is past `MAX_EXPONENT` (Java's `OutOfMemoryError`).
    TooLarge,
}

impl NumberFormatError {
    /// The exception a failed parse throws: `syntax()` for a
    /// `NumberFormatException`, or a runtime `OutOfMemoryError` (dropped
    /// like any Java runtime exception) for a too large exponent.
    pub fn or_invalid(self, syntax: impl FnOnce() -> InvalidParam) -> InvalidParam {
        match self {
            NumberFormatError::Syntax => syntax(),
            NumberFormatError::TooLarge => InvalidParam {
                error_type: "java.lang.OutOfMemoryError".to_string(),
                message: "Java heap space".to_string(),
            },
        }
    }
}

/// Error raised by exact conversions (`ArithmeticException`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArithmeticError(pub &'static str);

impl BigDecimal {
    pub fn zero() -> Self {
        BigDecimal {
            neg: false,
            mag: Vec::new(),
            scale: 0,
        }
    }

    pub fn one() -> Self {
        Self::from_i64(1)
    }

    fn make(neg: bool, mut mag: Vec<u8>, scale: i32) -> Self {
        trim(&mut mag);
        let neg = neg && !mag.is_empty();
        BigDecimal { neg, mag, scale }
    }

    /// `BigDecimal.valueOf(long)` / `new BigDecimal(int)`.
    pub fn from_i64(v: i64) -> Self {
        Self::make(v < 0, mag_from_u128(v.unsigned_abs() as u128), 0)
    }

    /// `new BigDecimal(String)`.
    pub fn parse(s: &str) -> Result<Self, NumberFormatError> {
        let b = s.as_bytes();
        let mut i = 0;
        let mut neg = false;
        if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
            neg = b[i] == b'-';
            i += 1;
        }
        let mut digits: Vec<u8> = Vec::new();
        let mut frac = 0i64;
        let mut seen_dot = false;
        let mut any = false;
        while i < b.len() {
            let c = b[i];
            if c.is_ascii_digit() {
                digits.push(c - b'0');
                any = true;
                if seen_dot {
                    frac += 1;
                }
            } else if c == b'.' && !seen_dot {
                seen_dot = true;
            } else {
                break;
            }
            i += 1;
        }
        if !any {
            return Err(NumberFormatError::Syntax);
        }
        let mut exp = 0i64;
        if i < b.len() {
            if b[i] != b'e' && b[i] != b'E' {
                return Err(NumberFormatError::Syntax);
            }
            i += 1;
            let mut eneg = false;
            if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
                eneg = b[i] == b'-';
                i += 1;
            }
            if i >= b.len() {
                return Err(NumberFormatError::Syntax);
            }
            while i < b.len() {
                if !b[i].is_ascii_digit() {
                    return Err(NumberFormatError::Syntax);
                }
                exp = exp.saturating_mul(10).saturating_add((b[i] - b'0') as i64);
                i += 1;
            }
            if eneg {
                exp = -exp;
            }
        }
        let scale = frac - exp;
        if scale > i32::MAX as i64 || scale < i32::MIN as i64 {
            return Err(NumberFormatError::Syntax);
        }
        if exp.abs() > MAX_EXPONENT {
            return Err(NumberFormatError::TooLarge);
        }
        digits.reverse();
        Ok(Self::make(neg, digits, scale as i32))
    }

    /// `new BigDecimal(double)`: the exact binary value.
    pub fn from_f64_exact(d: f64) -> Self {
        if d == 0.0 || !d.is_finite() {
            return Self::zero();
        }
        let bits = d.to_bits();
        let neg = (bits >> 63) != 0;
        let exp_bits = ((bits >> 52) & 0x7ff) as i32;
        let mut significand = if exp_bits == 0 {
            (bits & ((1u64 << 52) - 1)) << 1
        } else {
            (bits & ((1u64 << 52) - 1)) | (1u64 << 52)
        };
        let mut exponent = exp_bits - 1075;
        while significand & 1 == 0 {
            significand >>= 1;
            exponent += 1;
        }
        let mut mag = mag_from_u128(significand as u128);
        if exponent >= 0 {
            let two = vec![2u8];
            for _ in 0..exponent {
                mag = mag_mul(&mag, &two);
            }
            Self::make(neg, mag, 0)
        } else {
            let five = vec![5u8];
            for _ in 0..(-exponent) {
                mag = mag_mul(&mag, &five);
            }
            Self::make(neg, mag, -exponent)
        }
    }

    /// `new BigDecimal(float)` (the float is widened to double first).
    pub fn from_f32_exact(f: f32) -> Self {
        Self::from_f64_exact(f as f64)
    }

    /// `BigDecimal.valueOf(double)`: goes through `Double.toString`.
    pub fn value_of_f64(d: f64) -> Self {
        Self::parse(&java_double_to_string(d)).unwrap_or_else(|_| Self::zero())
    }

    pub fn scale(&self) -> i32 {
        self.scale
    }

    pub fn signum(&self) -> i32 {
        if self.mag.is_empty() {
            0
        } else if self.neg {
            -1
        } else {
            1
        }
    }

    pub fn is_zero(&self) -> bool {
        self.mag.is_empty()
    }

    pub fn negate(&self) -> Self {
        Self::make(!self.neg, self.mag.clone(), self.scale)
    }

    pub fn abs(&self) -> Self {
        Self::make(false, self.mag.clone(), self.scale)
    }
}

/// Java `equals`: value *and* scale must match.
impl PartialEq for BigDecimal {
    fn eq(&self, other: &Self) -> bool {
        self.scale == other.scale && self.neg == other.neg && self.mag == other.mag
    }
}

impl fmt::Display for BigDecimal {
    /// Java `toString()`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_sci_string())
    }
}
