//! Port of `org.w3c.css.properties.css3.CssWidth`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, CssValue, types};

pub const NAME: &str = "width";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &[
    "auto",
    "max-content",
    "min-content",
    // following from sizing-4
    "stretch",
    "fit-content",
    "contain",
];

/// `fit_content_func`.
pub const FIT_CONTENT_FUNC: &str = "fit-content";

/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    parse_width(ac, expression, NAME)?;
    Ok(())
}

/// `parseWidth(ac, expression, caller)`.
pub fn parse_width(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<CssValue, InvalidParam> {
    let val = current_value(expression)?;
    match val.get_type() {
        types::CSS_IDENT => {
            let id = val.get_ident()?;
            if !CssIdent::is_css_wide(id) && get_allowed_ident(id).is_none() {
                return Err(unrecognize());
            }
        }
        types::CSS_FUNCTION => {
            parse_function_value(ac, &val, caller)?;
        }
        types::CSS_NUMBER => {
            // only 0 can be a length...
            val.get_checkable_value()?.check_equals_zero(ac, caller)?;
        }
        types::CSS_LENGTH | types::CSS_PERCENTAGE => {
            val.get_checkable_value()?.check_positiveness(ac, caller)?;
        }
        _ => return Err(value_error(&val, caller)),
    }
    expression.next();
    Ok(val)
}

/// `parseFunctionValue(ac, value, caller)`: `fit-content(<length-percentage>)`.
pub fn parse_function_value(
    ac: &mut ApplContext,
    value: &CssValue,
    caller: &str,
) -> Result<(), InvalidParam> {
    let function = value.get_function()?;
    if !function.get_name().eq_ignore_ascii_case(FIT_CONTENT_FUNC) {
        return Err(value_error(value, caller));
    }
    let expression = function.get_parameters();
    // don't check in that case
    if expression.has_css_variable() {
        return Ok(());
    }
    if expression.get_count() > 1 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    match val.get_type() {
        types::CSS_NUMBER => val.get_checkable_value()?.check_equals_zero(ac, caller)?,
        types::CSS_LENGTH | types::CSS_PERCENTAGE => {
            val.get_checkable_value()?.check_positiveness(ac, caller)?
        }
        _ => return Err(value_error(&val, caller)),
    }
    Ok(())
}
