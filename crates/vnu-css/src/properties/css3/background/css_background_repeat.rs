//! Port of `org.w3c.css.properties.css3.CssBackgroundRepeat`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, operator_error, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::{COMMA, SPACE};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "background-repeat";

pub const REPEAT: &str = "repeat";

pub const ALLOWED_SIMPLE_VALUES: &[&str] = &["repeat-x", "repeat-y"];
pub const ALLOWED_DOUBLE_VALUES: &[&str] = &["repeat", "space", "round", "no-repeat"];

pub fn get_simple_value(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_SIMPLE_VALUES)
}

pub fn get_double_value(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_DOUBLE_VALUES)
}

pub fn get_matching_ident(ident: &CssIdent) -> Option<&'static str> {
    get_simple_value(ident).or_else(|| get_double_value(ident))
}

pub fn is_matching_ident(ident: &CssIdent) -> bool {
    get_matching_ident(ident).is_some()
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    check_background_repeat(ac, expression, NAME)
}

/// `checkBackgroundRepeat`: a comma list of `repeat-x`, `repeat-y` or one
/// or two of the double values.
pub fn check_background_repeat(
    _ac: &ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    let mut count = 0;
    let mut is_complete = true;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(value_error(&val, caller));
        }
        let id_val = val.get_ident()?;
        if CssIdent::is_css_wide(id_val) {
            if count > 0 || expression.get_count() > 1 {
                return Err(value_error(&val, caller));
            }
            return Ok(());
        }
        if get_simple_value(id_val).is_some() {
            if !is_complete {
                return Err(value_error(&val, caller));
            }
            count += 1;
            is_complete = true;
        } else {
            if get_double_value(id_val).is_none() {
                return Err(value_error(&val, caller));
            }
            if !is_complete {
                count += 1;
            }
            is_complete = !is_complete;
        }
        expression.next();
        if !expression.end() {
            if !is_complete && op == COMMA {
                count += 1;
                is_complete = true;
            }
            if (is_complete && op != COMMA) || (!is_complete && op != SPACE) {
                return Err(operator_error(op));
            }
        }
    }
    Ok(())
}
