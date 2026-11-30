//! Port of `org.w3c.css.properties.css3.CssJustifyContent`.

use super::css_align_content;
use crate::properties::common::{current_value, find_ident};
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, CssValue, CssValueList, types};

pub const NAME: &str = "justify-content";

pub const NORMAL: &str = "normal";
pub const CONTENT_POSITION_EXTRAS: &[&str] = &["left", "right"];

/// `getContentPositionAndExtras(ident)`.
pub fn get_content_position_and_extras(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, CONTENT_POSITION_EXTRAS)
        .or_else(|| css_align_content::get_content_position(ident))
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    parse_justify_content(ac, expression, NAME)?;
    if !expression.end() {
        return Err(unrecognize());
    }
    Ok(())
}

/// `parseJustifyContent(ac, expression, caller)`.
pub fn parse_justify_content(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<CssValue, InvalidParam> {
    let mut val = current_value(expression)?;
    let op = expression.get_operator();
    let mut values = Vec::new();
    if val.get_type() == types::CSS_IDENT {
        let ident = val.get_ident()?.clone();
        if CssIdent::is_css_wide(&ident) {
            if expression.get_count() > 1 {
                return Err(value_error(&val, caller));
            }
            expression.next();
            return Ok(val);
        }
        if CssIdent::get_ident(NORMAL) == ident
            || css_align_content::get_content_distribution(&ident).is_some()
            || get_content_position_and_extras(&ident).is_some()
        {
            expression.next();
            return Ok(val);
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
            if get_content_position_and_extras(val.get_ident()?).is_none() {
                return Err(value_error(&val, caller));
            }
            values.push(val);
            expression.next();
            return Ok(CssValueList::with_values(values).into());
        }
    }
    Err(value_error(&val, caller))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::{CssIdent, CssNumber};

    fn expr(idents: &[&str]) -> CssExpression {
        let mut e = CssExpression::new();
        for s in idents {
            e.add_value(CssIdent::get_ident(s));
        }
        e.starts();
        e
    }

    #[test]
    fn accepts_keywords() {
        let mut ac = ApplContext::default();
        for v in [
            &["left"][..],
            &["space-between"],
            &["safe", "right"],
            &["normal"],
        ] {
            assert!(parse(&mut ac, &mut expr(v), true).is_ok(), "{v:?}");
        }
    }

    #[test]
    fn rejects_bad_values() {
        let mut ac = ApplContext::default();
        let e = parse(&mut ac, &mut expr(&["baseline"]), true).unwrap_err();
        assert_eq!(e.error_type, "value");
        let e = parse(&mut ac, &mut expr(&["safe", "stretch"]), true).unwrap_err();
        assert_eq!(e.error_type, "value");
        let e = parse(&mut ac, &mut expr(&["safe"]), true).unwrap_err();
        assert_eq!(e.error_type, "unrecognize");
        let mut e2 = CssExpression::new();
        e2.add_value(CssNumber::new());
        e2.starts();
        assert!(parse(&mut ac, &mut e2, true).is_err());
    }
}
