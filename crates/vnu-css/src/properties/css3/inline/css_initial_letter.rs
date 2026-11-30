//! Port of `org.w3c.css.properties.css3.CssInitialLetter`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, CssValue, types};

pub const NAME: &str = "initial-letter";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["drop", "raise"];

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
    let mut v: Vec<CssValue> = Vec::new();
    let mut got_number = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_NUMBER => {
                if !got_number {
                    got_number = true;
                } else {
                    val.get_checkable_value()?.check_integer(ac, NAME)?;
                }
                v.push(val.clone());
            }
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if CssIdent::is_css_wide(id) || CssIdent::get_ident("normal") == *id {
                    if expression.get_count() > 1 {
                        return Err(value_error(&val, NAME));
                    }
                } else if get_allowed_ident(id).is_some() {
                    v.push(val.clone());
                } else {
                    return Err(value_error(&val, NAME));
                }
            }
            _ => return Err(value_error(&val, NAME)),
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    if v.len() == 2 && !got_number {
        return Err(value_error(&v[1], NAME));
    }
    Ok(())
}
