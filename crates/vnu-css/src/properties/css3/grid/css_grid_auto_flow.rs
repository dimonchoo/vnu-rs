//! Port of `org.w3c.css.properties.css3.CssGridAutoFlow`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "grid-auto-flow";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["row", "column"];

/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    let mut got_axis = false;
    let mut values = 0;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(value_error(&val, NAME));
        }
        let id = val.get_ident()?;
        if CssIdent::is_css_wide(id) {
            if expression.get_count() > 1 {
                return Err(unrecognize());
            }
        } else if get_allowed_ident(id).is_some() {
            if got_axis {
                return Err(value_error(&val, NAME));
            }
            got_axis = true;
        } else if CssIdent::get_ident("dense") == *id {
            if values > 0 && !got_axis {
                return Err(value_error(&val, NAME));
            }
        } else {
            return Err(value_error(&val, NAME));
        }
        values += 1;
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    Ok(())
}
