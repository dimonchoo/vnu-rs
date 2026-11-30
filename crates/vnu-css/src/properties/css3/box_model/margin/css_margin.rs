//! Port of `org.w3c.css.properties.css3.CssMargin`.

use crate::properties::common::current_value;
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, CssValue, types};

pub const NAME: &str = "margin";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 4 {
        return Err(unrecognize());
    }
    let mut size = 0;
    let mut got_inherit = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_NUMBER | types::CSS_LENGTH | types::CSS_PERCENTAGE => {
                if val.get_type() == types::CSS_NUMBER {
                    val.get_checkable_value()?.check_equals_zero(ac, NAME)?;
                }
            }
            types::CSS_IDENT if CssIdent::is_css_wide(val.get_ident()?) => got_inherit = true,
            types::CSS_IDENT if CssIdent::get_ident("auto") == *val.get_ident()? => {}
            _ => return Err(value_error(&val, NAME)),
        }
        size += 1;
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    if got_inherit {
        if size > 1 {
            return Err(unrecognize());
        }
    } else if !(1..=4).contains(&size) {
        return Err(unrecognize());
    }
    Ok(())
}

/// `parseMargin(ac, expression, check, caller)`, shared by the longhands.
pub fn parse_margin(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
    caller: &str,
) -> Result<CssValue, InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    match val.get_type() {
        types::CSS_NUMBER | types::CSS_LENGTH | types::CSS_PERCENTAGE => {
            if val.get_type() == types::CSS_NUMBER {
                val.get_checkable_value()?.check_equals_zero(ac, caller)?;
            }
            expression.next();
            return Ok(val);
        }
        types::CSS_IDENT => {
            let id = val.get_ident()?;
            if CssIdent::is_css_wide(id) || CssIdent::get_ident("auto") == *id {
                expression.next();
                return Ok(val);
            }
        }
        _ => {}
    }
    Err(value_error(&val, caller))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::{CssLength, CssNumber};

    fn expr(vals: Vec<CssValue>) -> CssExpression {
        let mut e = CssExpression::new();
        for v in vals {
            e.add_value(v);
        }
        e.starts();
        e
    }

    fn id(s: &str) -> CssValue {
        CssIdent::get_ident(s).into()
    }

    #[test]
    fn shorthand_counts() {
        let mut ac = ApplContext::default();
        let ok = expr(vec![
            id("auto"),
            CssNumber::new().into(),
            CssLength::new().into(),
        ]);
        assert!(parse(&mut ac, &mut { ok }, true).is_ok());
        let e = parse(&mut ac, &mut expr(vec![id("inherit"), id("auto")]), true).unwrap_err();
        assert_eq!(e.error_type, "unrecognize");
        let e = parse(&mut ac, &mut expr(vec![id("none")]), true).unwrap_err();
        assert_eq!(e.error_type, "value");
        let five = expr(vec![
            id("auto"),
            id("auto"),
            id("auto"),
            id("auto"),
            id("auto"),
        ]);
        assert_eq!(
            parse(&mut ac, &mut { five }, false).unwrap_err().error_type,
            "unrecognize"
        );
    }
}
