//! Port of `org.w3c.css.properties.css3.CssFlex`.

use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam, catch_invalid};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "flex";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 3 {
        return Err(unrecognize());
    }
    let mut got_grow = false;
    let mut got_shrink = false;
    let mut got_basis = false;
    let mut got_number = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        let ty = val.get_type();
        if ty == types::CSS_IDENT {
            let ident = val.get_ident()?;
            if CssIdent::is_css_wide(ident) || CssIdent::get_ident("none") == *ident {
                if expression.get_count() > 1 {
                    return Err(value_error(&val, NAME));
                }
            } else if !got_basis {
                if super::css_flex_basis::get_allowed_ident(ident).is_none() {
                    return Err(value_error(&val, NAME));
                }
                got_basis = true;
                got_number = false;
            } else {
                return Err(value_error(&val, NAME));
            }
        } else if ty == types::CSS_NUMBER && !got_grow {
            val.get_checkable_value()?.check_positiveness(ac, NAME)?;
            got_grow = true;
            got_number = true;
        } else if ty == types::CSS_NUMBER && got_number && !got_shrink {
            val.get_checkable_value()?.check_positiveness(ac, NAME)?;
            got_shrink = true;
        } else if !got_basis {
            let mut e = CssExpression::new();
            e.add_value(val.clone());
            let result = super::css_flex_basis::parse(ac, &mut e, check);
            catch_invalid(result, |_| Err(value_error(&val, NAME)))?;
            got_basis = true;
            got_number = false;
        } else {
            return Err(value_error(&val, NAME));
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::{CssLength, CssNumber, CssValue};

    fn number(s: &str) -> CssValue {
        let mut n = CssNumber::new();
        n.set(s, &ApplContext::default()).unwrap();
        n.into()
    }

    #[test]
    fn three_numbers_rejected() {
        let mut e = CssExpression::new();
        for s in ["1", "1", "1"] {
            e.add_value(number(s));
        }
        let err = parse(&mut ApplContext::default(), &mut e, true).unwrap_err();
        assert_eq!(err.error_type, "value");
    }

    #[test]
    fn grow_shrink_basis() {
        let mut e = CssExpression::new();
        e.add_value(number("1"));
        e.add_value(number("0"));
        let mut l = CssLength::new();
        l.set("10px", &ApplContext::default()).unwrap();
        e.add_value(l);
        assert!(parse(&mut ApplContext::default(), &mut e, true).is_ok());
    }
}
