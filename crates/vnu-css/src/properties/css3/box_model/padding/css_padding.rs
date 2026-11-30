//! Port of `org.w3c.css.properties.css3.CssPadding`.

use crate::properties::common::{current_value, value_is_ident};
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssValue, types};

pub const NAME: &str = "padding";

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
            types::CSS_NUMBER => val.get_checkable_value()?.check_equals_zero(ac, NAME)?,
            types::CSS_LENGTH | types::CSS_PERCENTAGE => {
                val.get_checkable_value()?.check_positiveness(ac, NAME)?
            }
            types::CSS_IDENT if value_is_ident(&val, "inherit") => got_inherit = true,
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

/// `parsePadding(ac, expression, check, caller)`, shared by the longhands.
pub fn parse_padding(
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
        types::CSS_NUMBER => val.get_checkable_value()?.check_equals_zero(ac, caller)?,
        types::CSS_LENGTH | types::CSS_PERCENTAGE => {
            val.get_checkable_value()?.check_positiveness(ac, caller)?
        }
        types::CSS_IDENT if value_is_ident(&val, "inherit") => {}
        _ => return Err(value_error(&val, caller)),
    }
    expression.next();
    Ok(val)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::{CssIdent, CssLength};

    fn expr(vals: Vec<CssValue>) -> CssExpression {
        let mut e = CssExpression::new();
        for v in vals {
            e.add_value(v);
        }
        e.starts();
        e
    }

    #[test]
    fn padding_rules() {
        let mut ac = ApplContext::default();
        let mut e = expr(vec![CssLength::new().into(), CssLength::new().into()]);
        assert!(parse(&mut ac, &mut e, true).is_ok());
        // `initial` is css-wide but padding only takes `inherit`.
        let mut e = expr(vec![CssIdent::get_ident("initial").into()]);
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "value"
        );
        let mut e = expr(vec![CssIdent::get_ident("auto").into()]);
        assert_eq!(
            parse_padding(&mut ac, &mut e, true, "padding-top")
                .unwrap_err()
                .error_type,
            "value"
        );
    }
}
