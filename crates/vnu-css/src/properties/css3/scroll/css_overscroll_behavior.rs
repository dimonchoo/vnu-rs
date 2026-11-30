//! Port of `org.w3c.css.properties.css3.CssOverscrollBehavior`.

use crate::properties::common::{current_value, find_ident, is_css_wide_value};
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, CssValue, types};

pub const NAME: &str = "overscroll-behavior";

pub const ALLOWED_VALUES: &[&str] = &["contain", "none", "auto"];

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
    match expression.get_count() {
        1 => {
            check_overscroll_behavior_axis(ac, expression, check, NAME)?;
        }
        2 => {
            let op = expression.get_operator();
            let val = check_overscroll_behavior_axis(ac, expression, false, NAME)?;
            if is_css_wide_value(&val)? {
                return Err(value_error(&val, NAME));
            }
            if op != SPACE {
                return Err(operator_error(op));
            }
            let val = check_overscroll_behavior_axis(ac, expression, false, NAME)?;
            if is_css_wide_value(&val)? {
                return Err(value_error(&val, NAME));
            }
        }
        _ => return Err(unrecognize()),
    }
    Ok(())
}

/// `checkOverscrollBehaviorAxis(ac, expression, check, caller)`: one axis keyword.
pub fn check_overscroll_behavior_axis(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
    caller: &str,
) -> Result<CssValue, InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    if val.get_type() != types::CSS_IDENT {
        return Err(value_error(&val, caller));
    }
    let id = val.get_ident()?;
    if !CssIdent::is_css_wide(id) && get_allowed_ident(id).is_none() {
        return Err(value_error(&val, caller));
    }
    expression.next();
    Ok(val)
}
