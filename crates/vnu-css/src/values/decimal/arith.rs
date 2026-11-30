//! `BigDecimal` arithmetic, rounding and exact conversions.

use std::cmp::Ordering;

use super::mag::{mag_add, mag_cmp, mag_divrem, mag_mul, mag_shift, mag_sub, trim};
use super::{ArithmeticError, BigDecimal, RoundingMode};

impl BigDecimal {
    /// Magnitude rescaled to `scale` (`scale >= self.scale`).
    fn mag_at(&self, scale: i32) -> Vec<u8> {
        mag_shift(&self.mag, (scale - self.scale) as usize)
    }

    pub fn add(&self, other: &Self) -> Self {
        let scale = self.scale.max(other.scale);
        let a = self.mag_at(scale);
        let b = other.mag_at(scale);
        if self.neg == other.neg {
            return Self::make(self.neg, mag_add(&a, &b), scale);
        }
        match mag_cmp(&a, &b) {
            Ordering::Equal => Self::make(false, Vec::new(), scale),
            Ordering::Greater => Self::make(self.neg, mag_sub(&a, &b), scale),
            Ordering::Less => Self::make(other.neg, mag_sub(&b, &a), scale),
        }
    }

    pub fn subtract(&self, other: &Self) -> Self {
        self.add(&other.negate())
    }

    pub fn multiply(&self, other: &Self) -> Self {
        Self::make(
            self.neg != other.neg,
            mag_mul(&self.mag, &other.mag),
            self.scale + other.scale,
        )
    }

    /// Integer division of `(A*10^up) / (B*10^down)` with rounding;
    /// `neg` is the sign of the exact quotient.
    fn round_div(num: Vec<u8>, den: Vec<u8>, neg: bool, mode: RoundingMode) -> (Vec<u8>, bool) {
        let (mut q, r) = mag_divrem(&num, &den);
        if !r.is_empty() {
            let twice = mag_add(&r, &r);
            let cmp = mag_cmp(&twice, &den);
            let up = match mode {
                RoundingMode::HalfUp => cmp != Ordering::Less,
                RoundingMode::HalfDown => cmp == Ordering::Greater,
                RoundingMode::Ceiling => !neg,
            };
            if up {
                q = mag_add(&q, &[1]);
            }
        }
        (q, neg)
    }

    /// `divide(divisor, scale, roundingMode)`.
    /// Panics on a zero divisor like Java throws `ArithmeticException`;
    /// callers check for zero first.
    pub fn divide_scale(&self, other: &Self, scale: i32, mode: RoundingMode) -> Self {
        let neg = self.neg != other.neg;
        let e = scale as i64 + other.scale as i64 - self.scale as i64;
        let (num, den) = if e >= 0 {
            (mag_shift(&self.mag, e as usize), other.mag.clone())
        } else {
            (self.mag.clone(), mag_shift(&other.mag, (-e) as usize))
        };
        let (q, neg) = Self::round_div(num, den, neg, mode);
        Self::make(neg, q, scale)
    }

    /// `divide(divisor, roundingMode)`: result scale is `this.scale()`.
    pub fn divide_mode(&self, other: &Self, mode: RoundingMode) -> Self {
        self.divide_scale(other, self.scale, mode)
    }

    /// `remainder(divisor)`: `this - trunc(this / divisor) * divisor`.
    pub fn remainder(&self, other: &Self) -> Self {
        let scale = self.scale.max(other.scale);
        let a = self.mag_at(scale);
        let b = other.mag_at(scale);
        let (_, r) = mag_divrem(&a, &b);
        Self::make(self.neg, r, scale)
    }

    /// `stripTrailingZeros()` (zero becomes `BigDecimal.ZERO`).
    pub fn strip_trailing_zeros(&self) -> Self {
        if self.mag.is_empty() {
            return Self::zero();
        }
        let n = self.mag.iter().take_while(|&&d| d == 0).count();
        Self::make(self.neg, self.mag[n..].to_vec(), self.scale - n as i32)
    }

    /// Integer part (truncated toward zero) as magnitude, plus whether a
    /// non-zero fraction was dropped.
    fn integer_mag(&self) -> (Vec<u8>, bool) {
        if self.scale <= 0 {
            return (mag_shift(&self.mag, (-self.scale) as usize), false);
        }
        let s = self.scale as usize;
        if s >= self.mag.len() {
            return (Vec::new(), !self.mag.is_empty());
        }
        let frac_nonzero = self.mag[..s].iter().any(|&d| d != 0);
        let mut m = self.mag[s..].to_vec();
        trim(&mut m);
        (m, frac_nonzero)
    }

    /// `toBigIntegerExact()`, returned as an integral `BigDecimal`.
    pub fn to_big_integer_exact(&self) -> Result<Self, ArithmeticError> {
        let (m, lost) = self.integer_mag();
        if lost {
            return Err(ArithmeticError("Rounding necessary"));
        }
        Ok(Self::make(self.neg, m, 0))
    }

    /// `intValueExact()`.
    pub fn int_value_exact(&self) -> Result<i32, ArithmeticError> {
        let (m, lost) = self.integer_mag();
        if lost {
            return Err(ArithmeticError("Rounding necessary"));
        }
        if m.len() > 11 {
            return Err(ArithmeticError("Overflow"));
        }
        let mut v: i64 = 0;
        for d in m.iter().rev() {
            v = v * 10 + *d as i64;
        }
        if self.neg {
            v = -v;
        }
        if v > i32::MAX as i64 || v < i32::MIN as i64 {
            return Err(ArithmeticError("Overflow"));
        }
        Ok(v as i32)
    }

    /// `intValue()`: truncation, keeping the low 32 bits.
    pub fn int_value(&self) -> i32 {
        let (m, _) = self.integer_mag();
        let mut v: u32 = 0;
        for d in m.iter().rev() {
            v = v.wrapping_mul(10).wrapping_add(*d as u32);
        }
        let v = v as i32;
        if self.neg { v.wrapping_neg() } else { v }
    }

    /// `compareTo` (ignores scale).
    pub fn compare_to(&self, other: &Self) -> Ordering {
        match (self.signum(), other.signum()) {
            (a, b) if a != b => a.cmp(&b),
            (0, _) => Ordering::Equal,
            (s, _) => {
                let scale = self.scale.max(other.scale);
                let c = mag_cmp(&self.mag_at(scale), &other.mag_at(scale));
                if s < 0 { c.reverse() } else { c }
            }
        }
    }
}
