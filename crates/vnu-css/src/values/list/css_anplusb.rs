//! `org.w3c.css.values.CssANPlusB`.

use std::fmt;

use crate::util::{ApplContext, InvalidParam};
use crate::values::decimal::BigDecimal;
use crate::values::{ValueError, fixed_type, types};

/// The `An+B` microsyntax of `:nth-child()`, plus `odd` and `even`.
#[derive(Clone, Debug, Default)]
pub struct CssANPlusB {
    a: Option<BigDecimal>,
    b: Option<BigDecimal>,
    got_n: bool,
    /// `'\0'` when there is none.
    operator: char,
    ident: Option<String>,
}

fixed_type!(CssANPlusB, types::CSS_ANPLUSB);

/// `new BigDecimal(s)`, failing with `value` and Java's argument list.
fn decimal(s: &str, arg: Option<&str>, caller: &str) -> Result<BigDecimal, InvalidParam> {
    BigDecimal::parse(s)
        .map_err(|e| e.or_invalid(|| InvalidParam::new("value", &[arg.unwrap_or("null"), caller])))
}

/// `s.substring(begin, end)` on UTF-16 indices, with Java's
/// `StringIndexOutOfBoundsException` text.
fn substring(s: &str, begin: i64, end: i64) -> Result<String, ValueError> {
    let units: Vec<u16> = s.encode_utf16().collect();
    let len = units.len() as i64;
    if begin < 0 || end > len || begin > end {
        return Err(ValueError::Java(format!(
            "begin {begin}, end {end}, length {len}"
        )));
    }
    Ok(String::from_utf16_lossy(
        &units[begin as usize..end as usize],
    ))
}

fn utf16_len(s: &str) -> i64 {
    s.encode_utf16().count() as i64
}

/// `indexOf` / `lastIndexOf` of an ASCII char, as a UTF-16 index or -1.
fn index_of(s: &str, c: char, last: bool) -> i64 {
    let mut it = s.encode_utf16().enumerate().filter(|(_, u)| *u == c as u16);
    let found = if last { it.last() } else { it.next() };
    found.map_or(-1, |(i, _)| i as i64)
}

impl CssANPlusB {
    pub fn new() -> CssANPlusB {
        CssANPlusB::default()
    }

    /// `new CssANPlusB(a, operator, b)`: Java ignores the operator.
    pub fn with_values(a: BigDecimal, _operator: char, b: BigDecimal) -> CssANPlusB {
        CssANPlusB {
            a: Some(a),
            b: Some(b),
            ..CssANPlusB::default()
        }
    }

    /// `set(char op, String an, char nop, String bs, caller, ac)`.
    pub fn set_op_an_nop_b(
        &mut self,
        op: char,
        an: Option<&str>,
        nop: char,
        bs: Option<&str>,
        caller: &str,
        _ac: &ApplContext,
    ) -> Result<(), ValueError> {
        if let Some(bs) = bs {
            let mut b = decimal(bs, Some(bs), caller)?;
            if nop == '-' && an.is_none() {
                b = b.negate();
            }
            self.b = Some(b);
        }
        if let Some(an) = an {
            self.got_n = true;
            let len = utf16_len(an);
            if len == 1 && !an.starts_with(['n', 'N']) {
                return Err(InvalidParam::new("value", &[an, caller]).into());
            }
            if len > 1 {
                let mut a = decimal(&substring(an, 0, len - 1)?, bs, caller)?;
                if op == '-' {
                    a = a.negate();
                }
                self.a = Some(a);
                if self.b.is_some() {
                    self.operator = nop;
                }
            }
        }
        Ok(())
    }

    /// `set(char op, String an, String bs, caller, ac)`.
    pub fn set_op_an_b(
        &mut self,
        _op: char,
        an: &str,
        bs: Option<&str>,
        caller: &str,
        _ac: &ApplContext,
    ) -> Result<(), ValueError> {
        if let Some(bs) = bs {
            self.b = Some(decimal(bs, Some(bs), caller)?);
            if !an.ends_with('-') {
                return Err(InvalidParam::new("value", &[&format!("{an}{bs}"), caller]).into());
            }
            self.a = Some(decimal(
                &substring(an, 0, utf16_len(an) - 2)?,
                Some(bs),
                caller,
            )?);
        } else {
            let minuspos = index_of(an, '-', false);
            self.a = Some(decimal(&substring(an, 0, minuspos - 1)?, None, caller)?);
            self.b = Some(decimal(
                &substring(an, minuspos + 1, utf16_len(an))?,
                None,
                caller,
            )?);
        }
        self.operator = '-';
        Ok(())
    }

    /// `set(String an, char op, String bs, caller, ac)`.
    pub fn set_an_op_b(
        &mut self,
        an: &str,
        op: char,
        bs: Option<&str>,
        caller: &str,
        _ac: &ApplContext,
    ) -> Result<(), ValueError> {
        if an.eq_ignore_ascii_case("odd") || an.eq_ignore_ascii_case("even") {
            self.ident = Some(an.to_ascii_lowercase());
            return Ok(());
        }
        if let Some(bs) = bs {
            self.b = Some(decimal(bs, Some(bs), caller)?);
            if op != ' ' {
                let joined = format!("{an}{op}{bs}");
                if index_of(an, '-', false) > 0 {
                    return Err(InvalidParam::new("value", &[&joined, caller]).into());
                }
                self.operator = op;
                if index_of(an, '-', false) != index_of(an, '-', true) {
                    return Err(InvalidParam::new("value", &[&joined, caller]).into());
                }
            }
            if an.eq_ignore_ascii_case("-n") {
                self.a = Some(BigDecimal::one().negate());
            } else if an.eq_ignore_ascii_case("n") {
                self.a = Some(BigDecimal::one());
            } else if an.eq_ignore_ascii_case("n-") && op == ' ' {
                self.a = Some(BigDecimal::one());
                self.operator = '-';
            } else if an.eq_ignore_ascii_case("-n-") {
                self.a = Some(BigDecimal::one().negate());
                self.operator = '-';
            }
        } else {
            let minuspos = index_of(an, '-', true);
            if minuspos == -1 {
                if an.eq_ignore_ascii_case("n") {
                    self.a = Some(BigDecimal::one());
                }
            } else {
                let astr = substring(an, 0, minuspos - 1)?;
                self.a = Some(if astr == "-" {
                    BigDecimal::one().negate()
                } else if astr.is_empty() {
                    BigDecimal::one()
                } else {
                    decimal(&astr, None, caller)?
                });
                self.b = Some(decimal(
                    &substring(an, minuspos + 1, utf16_len(an))?,
                    None,
                    caller,
                )?);
                self.operator = '-';
            }
        }
        Ok(())
    }

    /// `set(String, ac)`: a lone `B`.
    pub fn set(&mut self, s: &str, _ac: &ApplContext) -> Result<(), InvalidParam> {
        self.b = Some(
            BigDecimal::parse(s)
                .map_err(|e| e.or_invalid(|| InvalidParam::new("value", &[s, "An+B"])))?,
        );
        Ok(())
    }

    /// `get()`: `toString()`.
    pub fn get(&self) -> String {
        self.to_string()
    }
}

impl fmt::Display for CssANPlusB {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(ident) = &self.ident {
            return f.write_str(ident);
        }
        if let Some(a) = &self.a {
            write!(f, "{}n", a.to_plain_string())?;
        } else if self.got_n {
            f.write_str("n")?;
        }
        if let Some(b) = &self.b {
            if self.operator != '\0' {
                write!(f, "{}", self.operator)?;
            }
            f.write_str(&b.to_plain_string())?;
        }
        Ok(())
    }
}

/// Java's `equals` is always false.
impl PartialEq for CssANPlusB {
    fn eq(&self, _other: &Self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_anplusb() {
        let ac = ApplContext::default();
        let mut v = CssANPlusB::new();
        v.set_an_op_b("odd", ' ', None, "nth-child", &ac).unwrap();
        assert_eq!(v.to_string(), "odd");
        let mut v = CssANPlusB::new();
        v.set_op_an_nop_b('+', Some("2n"), '+', Some("1"), "nth-child", &ac)
            .unwrap();
        assert_eq!(v.to_string(), "2n+1");
        let mut v = CssANPlusB::new();
        v.set_an_op_b("-n", '+', Some("3"), "nth-child", &ac)
            .unwrap();
        assert_eq!(v.to_string(), "-1n+3");
        let mut v = CssANPlusB::new();
        v.set("5", &ac).unwrap();
        assert_eq!(v.to_string(), "5");
        let mut v = CssANPlusB::new();
        assert!(matches!(
            v.set_op_an_b(' ', "-", None, "x", &ac),
            Err(ValueError::Java(_))
        ));
    }
}
