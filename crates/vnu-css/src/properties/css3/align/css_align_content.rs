//! Port of `org.w3c.css.properties.css3.CssAlignContent`.

use crate::properties::common::{current_value, find_ident};
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, CssValue, CssValueList, types};

pub const NAME: &str = "align-content";

pub const BASELINE: &str = "baseline";
pub const NORMAL: &str = "normal";
pub const BASELINE_QUALIFIER: &[&str] = &["first", "last"];
pub const CONTENT_DISTRIBUTION: &[&str] =
    &["space-between", "space-around", "space-evenly", "stretch"];
pub const OVERFLOW_POSITION: &[&str] = &["unsafe", "safe"];
pub const CONTENT_POSITION: &[&str] = &["center", "start", "end", "flex-start", "flex-end"];

pub fn get_baseline_qualifier(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, BASELINE_QUALIFIER)
}

pub fn get_content_distribution(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, CONTENT_DISTRIBUTION)
}

pub fn get_overflow_position(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, OVERFLOW_POSITION)
}

pub fn get_content_position(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, CONTENT_POSITION)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    parse_align_content(ac, expression, NAME)?;
    if !expression.end() {
        return Err(unrecognize());
    }
    Ok(())
}

/// `parseAlignContent(ac, expression, caller)`.
pub fn parse_align_content(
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
            || get_content_distribution(&ident).is_some()
            || CssIdent::get_ident(BASELINE) == ident
            || get_content_position(&ident).is_some()
        {
            expression.next();
            return Ok(val);
        }
        // at that point we need two values.
        if get_baseline_qualifier(&ident).is_some() {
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
                || CssIdent::get_ident(BASELINE) != *val.get_ident()?
            {
                return Err(value_error(&val, caller));
            }
            values.push(val);
            expression.next();
            return Ok(CssValueList::with_values(values).into());
        }
        if get_overflow_position(&ident).is_some() {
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
            if get_content_position(val.get_ident()?).is_none() {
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
    use crate::values::operator::COMMA;

    fn expr(idents: &[&str]) -> CssExpression {
        let mut e = CssExpression::new();
        for s in idents {
            e.add_value(CssIdent::get_ident(s));
        }
        e
    }

    #[test]
    fn align_content() {
        let mut ac = ApplContext::default();
        assert!(parse(&mut ac, &mut expr(&["safe", "center"]), true).is_ok());
        assert!(parse(&mut ac, &mut expr(&["last", "baseline"]), true).is_ok());
        let e = parse(&mut ac, &mut expr(&["safe", "left"]), true).unwrap_err();
        assert_eq!(
            e.message,
            "\u{201c}left\u{201d} is not a \u{201c}align-content\u{201d} value"
        );
        let e = parse(&mut ac, &mut expr(&["center", "center"]), false).unwrap_err();
        assert_eq!(e.error_type, "unrecognize");
        let mut e = expr(&["safe"]);
        e.set_operator(COMMA);
        e.add_value(CssIdent::get_ident("center"));
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "operator"
        );
        let e = parse(&mut ac, &mut expr(&["inherit", "center"]), false).unwrap_err();
        assert_eq!(e.error_type, "value");
    }
}
