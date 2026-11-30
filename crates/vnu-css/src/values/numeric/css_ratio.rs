//! `org.w3c.css.values.CssRatio`.

use std::fmt;

use crate::util::{ApplContext, InvalidParam};
use crate::values::decimal::{BigDecimal, RoundingMode};
use crate::values::string_utils::java_trim;
use crate::values::{CssValue, fixed_type, types};

/// `w/h`. Each side is a number, or any other value (a `calc()`, a `var()`)
/// kept as is.
#[derive(Clone, Debug, Default)]
pub struct CssRatio {
    w: Option<BigDecimal>,
    h: Option<BigDecimal>,
    gw: Option<CssValue>,
    gh: Option<CssValue>,
}

fixed_type!(CssRatio, types::CSS_RATIO);

/// A raw number becomes its `BigDecimal`; anything else is kept.
fn split(v: CssValue) -> (Option<BigDecimal>, Option<CssValue>) {
    if v.get_raw_type() == types::CSS_NUMBER
        && let Ok(n) = v.get_number()
    {
        return (Some(n.get_big_decimal_value().clone()), None);
    }
    (None, Some(v))
}

impl CssRatio {
    pub fn new() -> CssRatio {
        CssRatio::default()
    }

    /// `new CssRatio(BigDecimal, BigDecimal)`.
    pub fn with_numbers(w: BigDecimal, h: BigDecimal) -> CssRatio {
        CssRatio {
            w: Some(w),
            h: Some(h),
            ..CssRatio::default()
        }
    }

    /// `new CssRatio(BigDecimal, CssValue)`.
    pub fn with_number_value(w: BigDecimal, gh: CssValue) -> CssRatio {
        let (h, gh) = split(gh);
        CssRatio {
            w: Some(w),
            h,
            gw: None,
            gh,
        }
    }

    /// `new CssRatio(CssValue, BigDecimal)`.
    pub fn with_value_number(gw: CssValue, h: BigDecimal) -> CssRatio {
        let (w, gw) = split(gw);
        CssRatio {
            w,
            h: Some(h),
            gw,
            gh: None,
        }
    }

    /// `new CssRatio(CssValue)`.
    pub fn with_value(gw: CssValue) -> CssRatio {
        let (w, gw) = split(gw);
        CssRatio {
            w,
            gw,
            ..CssRatio::default()
        }
    }

    /// `new CssRatio(CssValue, CssValue)`.
    pub fn with_values(gw: CssValue, gh: CssValue) -> CssRatio {
        let (w, gw) = split(gw);
        let (h, gh) = split(gh);
        CssRatio { w, h, gw, gh }
    }

    pub fn set(&mut self, s: &str, _ac: &ApplContext) -> Result<(), InvalidParam> {
        let err = |t: &str| InvalidParam::new(t, &[s]);
        let slash = s.find('/').ok_or_else(|| err("value"))?;
        let sw = java_trim(&s[..slash]);
        let sh = java_trim(&s[slash + 1..]);
        let w = BigDecimal::parse(sw).map_err(|e| e.or_invalid(|| err("value")))?;
        self.w = Some(w.clone());
        if w.signum() != 1 {
            return Err(err("strictly-positive"));
        }
        let h = BigDecimal::parse(sh).map_err(|e| e.or_invalid(|| err("value")))?;
        self.h = Some(h.clone());
        if h.signum() != 1 {
            return Err(err("strictly-positive"));
        }
        Ok(())
    }

    /// `get()`: `toString()`.
    pub fn get(&self) -> String {
        self.to_string()
    }
}

impl fmt::Display for CssRatio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (&self.w, &self.gw) {
            (Some(w), _) => f.write_str(&w.to_plain_string())?,
            (None, Some(gw)) => write!(f, "{gw} ")?,
            // Java throws a NullPointerException.
            (None, None) => f.write_str("null ")?,
        }
        if self.h.is_none() && self.gh.is_none() {
            return Ok(());
        }
        f.write_str("/")?;
        match (&self.h, &self.gh) {
            (Some(h), _) => f.write_str(&h.to_plain_string()),
            (None, Some(gh)) => write!(f, "{gh}"),
            (None, None) => Ok(()),
        }
    }
}

/// Compares `w/h` rounded up at `w`'s scale; any null or division by zero
/// is unequal.
impl PartialEq for CssRatio {
    fn eq(&self, other: &Self) -> bool {
        if self.h.is_none() && self.gh.is_none() {
            return other.h.is_none()
                && other.gh.is_none()
                && matches!((&self.w, &other.w), (Some(a), Some(b)) if a.compare_to(b).is_eq());
        }
        let ratio = |r: &CssRatio| match (&r.w, &r.h) {
            (Some(w), Some(h)) if !h.is_zero() => Some(w.divide_mode(h, RoundingMode::Ceiling)),
            _ => None,
        };
        match (ratio(self), ratio(other)) {
            (Some(a), Some(b)) => a.compare_to(&b).is_eq(),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ratio(s: &str) -> Result<CssRatio, InvalidParam> {
        let mut r = CssRatio::new();
        r.set(s, &ApplContext::default())?;
        Ok(r)
    }

    #[test]
    fn parses_ratios() {
        assert_eq!(ratio("16 / 9").unwrap().to_string(), "16/9");
        assert_eq!(ratio("16").unwrap_err().error_type, "value");
        assert_eq!(ratio("0/1").unwrap_err().error_type, "strictly-positive");
        assert_eq!(ratio("a/1").unwrap_err().error_type, "value");
        assert_eq!(ratio("4/2").unwrap(), ratio("2/1").unwrap());
        let one = CssRatio::with_value(CssValue::from(crate::values::CssNumber::with_float(2.0)));
        assert_eq!(one.to_string(), "2");
    }
}
