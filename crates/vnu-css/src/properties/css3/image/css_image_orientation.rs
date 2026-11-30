//! Port of `org.w3c.css.properties.css3.CssImageOrientation`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "image-orientation";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["from-image", "none", "flip"];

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
    let val = current_value(expression)?;
    let op = expression.get_operator();
    match val.get_type() {
        types::CSS_ANGLE => {
            if op == SPACE && expression.get_remaining_count() > 1 {
                expression.next();
                let val = current_value(expression)?;
                if val.get_type() != types::CSS_IDENT
                    || CssIdent::get_ident("flip") != *val.get_ident()?
                {
                    return Err(value_error(&val, NAME));
                }
            }
        }
        types::CSS_IDENT => {
            let id = val.get_ident()?;
            if CssIdent::get_ident("flip") == *id {
                if op == SPACE && expression.get_remaining_count() > 1 {
                    expression.next();
                    let val = current_value(expression)?;
                    match val.get_type() {
                        types::CSS_NUMBER => {
                            val.get_checkable_value()?.check_equals_zero(ac, NAME)?
                        }
                        types::CSS_ANGLE => {}
                        _ => return Err(value_error(&val, NAME)),
                    }
                }
            } else {
                if check && expression.get_count() > 1 {
                    return Err(unrecognize());
                }
                if !CssIdent::is_css_wide(id) && get_allowed_ident(id).is_none() {
                    return Err(value_error(&val, NAME));
                }
            }
        }
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}
