//! Port of `org.w3c.css.properties.css3.CssAspectRatio`.

use crate::properties::common::current_value;
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, CssRatio, CssValue, types};

pub const NAME: &str = "aspect-ratio";

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 4 {
        return Err(unrecognize());
    }
    let mut v: Vec<CssValue> = Vec::new();
    let mut ratio_state = 0;
    let mut dividend = None;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_NUMBER if ratio_state == 0 => {
                dividend = Some(val);
                ratio_state += 1;
            }
            types::CSS_NUMBER if ratio_state == 2 => {
                ratio_state += 1;
                if let Some(dividend) = dividend.clone() {
                    v.push(CssRatio::with_values(dividend, val).into());
                }
            }
            types::CSS_SWITCH if ratio_state == 1 => ratio_state += 1,
            // `inherit` only: the other CSS-wide keywords are errors.
            types::CSS_IDENT if *val.get_ident()? == CssIdent::get_ident("inherit") => {
                if expression.get_count() > 1 {
                    return Err(value_error(&val, NAME));
                }
                v.push(val);
            }
            types::CSS_IDENT if *val.get_ident()? == CssIdent::get_ident("auto") => v.push(val),
            _ => return Err(value_error(&val, NAME)),
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    if ratio_state == 1 {
        if let Some(dividend) = dividend {
            v.push(CssRatio::with_value(dividend).into());
        }
    } else if v.is_empty() || (ratio_state != 0 && ratio_state != 3) {
        return Err(value_error(&expression.to_string_from_start(), NAME));
    }
    if v.len() > 1 && v[0].get_type() == v[1].get_type() {
        return Err(value_error(&v[1], NAME));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::{CssNumber, CssSwitch};

    fn build(items: &[&str]) -> CssExpression {
        let mut e = CssExpression::new();
        for s in items {
            let v: CssValue = match *s {
                "/" => CssSwitch::new().into(),
                _ if s.chars().all(|c| c.is_ascii_digit()) => {
                    let mut n = CssNumber::new();
                    n.set(s, &ApplContext::default()).unwrap();
                    n.into()
                }
                _ => CssIdent::get_ident(s).into(),
            };
            e.add_value(v);
        }
        e
    }

    #[test]
    fn aspect_ratio() {
        let mut ac = ApplContext::default();
        for ok in [
            &["16", "/", "9"][..],
            &["auto", "4", "/", "3"],
            &["2"],
            &["auto"],
        ] {
            assert!(parse(&mut ac, &mut build(ok), true).is_ok(), "{ok:?}");
        }
        for bad in [
            &["16", "/"][..],
            &["auto", "auto"],
            &["initial"],
            &["inherit", "auto"],
        ] {
            assert!(parse(&mut ac, &mut build(bad), true).is_err(), "{bad:?}");
        }
    }
}
