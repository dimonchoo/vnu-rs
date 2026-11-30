//! Port of `org.w3c.css.properties.css3.CssJustifySelf`.

use super::{css_align_content, css_align_self};
use crate::properties::common::{current_value, find_ident};
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, CssValue, CssValueList, types};

pub const NAME: &str = "justify-self";

pub const SELF_POSITION_EXTRAS: &[&str] = &["left", "right"];

/// `getSelfPositionAddExtras(ident)`.
pub fn get_self_position_add_extras(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, SELF_POSITION_EXTRAS)
        .or_else(|| css_align_self::get_self_position_or_anchor_center(ident))
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    parse_justify_self(ac, expression, NAME)?;
    if !expression.end() {
        return Err(unrecognize());
    }
    Ok(())
}

/// `parseJustifySelf(ac, expression, caller)`.
pub fn parse_justify_self(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<CssValue, InvalidParam> {
    let mut val = current_value(expression)?;
    let op = expression.get_operator();
    let mut values = Vec::new();
    if val.get_type() == types::CSS_IDENT {
        let ident = val.get_ident()?.clone();
        if CssIdent::is_css_wide(&ident)
            || css_align_self::get_single_align_self_value(&ident).is_some()
            || CssIdent::get_ident(css_align_content::BASELINE) == ident
            || get_self_position_add_extras(&ident).is_some()
        {
            if expression.get_count() > 1 {
                return Err(value_error(&val, caller));
            }
            expression.next();
            return Ok(val);
        }
        if css_align_content::get_baseline_qualifier(&ident).is_some() {
            values.push(val);
            if op != SPACE {
                return Err(operator_error(op));
            }
            expression.next();
            if expression.end() {
                return Err(unrecognize());
            }
            val = current_value(expression)?;
            if val.get_type() != types::CSS_IDENT
                || CssIdent::get_ident(css_align_content::BASELINE) != *val.get_ident()?
            {
                return Err(value_error(&val, caller));
            }
            values.push(val);
            expression.next();
            return Ok(CssValueList::with_values(values).into());
        }
        if css_align_content::get_overflow_position(&ident).is_some() {
            values.push(val);
            if op != SPACE {
                return Err(operator_error(op));
            }
            expression.next();
            if expression.end() {
                return Err(unrecognize());
            }
            val = current_value(expression)?;
            if val.get_type() != types::CSS_IDENT {
                return Err(value_error(&val, caller));
            }
            let id = val.get_ident()?;
            if css_align_self::get_self_position(id).is_none()
                && get_self_position_add_extras(id).is_none()
            {
                return Err(value_error(&val, caller));
            }
        } else if css_align_self::get_self_position(&ident).is_none() {
            return Err(value_error(&val, caller));
        }
        values.push(val);
        expression.next();
        return Ok(CssValueList::with_values(values).into());
    }
    Err(value_error(&val, caller))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expr(idents: &[&str]) -> CssExpression {
        let mut e = CssExpression::new();
        for s in idents {
            e.add_value(CssIdent::get_ident(s));
        }
        e.starts();
        e
    }

    #[test]
    fn single_and_pairs() {
        let mut ac = ApplContext::default();
        for v in [
            &["auto"][..],
            &["left"],
            &["anchor-center"],
            &["safe", "left"],
            &["last", "baseline"],
        ] {
            assert!(parse(&mut ac, &mut expr(v), true).is_ok(), "{v:?}");
        }
        let e = parse(&mut ac, &mut expr(&["left", "right"]), true).unwrap_err();
        assert_eq!(e.error_type, "value");
        let e = parse(&mut ac, &mut expr(&["foo"]), true).unwrap_err();
        assert_eq!(e.error_type, "value");
    }
}
