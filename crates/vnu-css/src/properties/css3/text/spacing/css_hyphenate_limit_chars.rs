//! Port of `org.w3c.css.properties.css3.CssHyphenateLimitChars`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "hyphenate-limit-chars";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["auto"];

/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 3 {
        return Err(unrecognize());
    }
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_IDENT => {
                let ident = val.get_ident()?;
                if CssIdent::is_css_wide(ident) {
                    if expression.get_count() > 1 {
                        return Err(value_error(&val, NAME));
                    }
                } else if get_allowed_ident(ident).is_none() {
                    return Err(value_error(&val, NAME));
                }
            }
            types::CSS_NUMBER => val.get_checkable_value()?.check_integer(ac, NAME)?,
            _ => return Err(value_error(&val, NAME)),
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    Ok(())
}
