//! Port of `org.w3c.css.properties.css3.CssFontStyle`.

use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "font-style";

// helper ported early by batch ae

/// `_allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["italic", "normal", "left", "right", "oblique"];

/// `getMatchingIdent(ident)`.
pub fn get_matching_ident(ident: &CssIdent) -> Option<&'static str> {
    crate::properties::common::find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    let op = expression.get_operator();
    if val.get_type() != types::CSS_IDENT {
        return Err(value_error(&val, NAME));
    }
    let ident = val.get_ident()?;
    if CssIdent::is_css_wide(ident) {
        if expression.get_count() > 1 {
            return Err(value_error(&val, NAME));
        }
    } else {
        let Some(id) = get_matching_ident(ident) else {
            return Err(value_error(&val, NAME));
        };
        if id != "oblique" {
            if expression.get_count() > 1 {
                return Err(value_error(&val, NAME));
            }
        } else {
            expression.next();
            if !expression.end() {
                if op != SPACE {
                    return Err(operator_error(op));
                }
                if current_value(expression)?.get_type() != types::CSS_ANGLE {
                    return Err(value_error(&val, NAME));
                }
            }
        }
    }
    expression.next();
    Ok(())
}
