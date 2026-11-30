//! Port of `org.w3c.css.properties.css3.counterstyle.CssSystem`.

use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::properties::common::{find_ident, null_pointer};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "system";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["cyclic", "numeric", "alphabetic", "symbolic", "additive"];

/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    let mut val = current_value(expression)?;
    let op = expression.get_operator();
    if val.get_type() != types::CSS_IDENT {
        return Err(value_error(&val, NAME));
    }
    let ident = val.get_ident()?.clone();
    if get_allowed_ident(&ident).is_some() {
        if expression.get_count() > 1 {
            let next = expression
                .get_next_value()
                .cloned()
                .ok_or_else(null_pointer)?;
            return Err(value_error(&next, NAME));
        }
    } else if ident == CssIdent::get_ident("fixed") {
        if expression.get_remaining_count() > 1 {
            if op != SPACE {
                return Err(operator_error(op));
            }
            expression.next();
            val = current_value(expression)?;
            if val.get_type() == types::CSS_NUMBER {
                val.get_checkable_value()?.check_integer(ac, NAME)?;
            } else {
                return Err(value_error(&val, NAME));
            }
        }
    } else if ident == CssIdent::get_ident("extends") {
        expression.next();
        if expression.end() {
            return Err(unrecognize());
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        val = current_value(expression)?;
        if val.get_type() != types::CSS_IDENT {
            return Err(value_error(&val, NAME));
        }
        if CssIdent::is_css_wide(val.get_ident()?) {
            return Err(value_error(&val, NAME));
        }
    } else {
        return Err(value_error(&val, NAME));
    }
    expression.next();
    Ok(())
}
