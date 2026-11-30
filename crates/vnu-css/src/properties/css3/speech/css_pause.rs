//! Port of `org.w3c.css.properties.css3.CssPause`.

use crate::properties::common::{current_value, find_ident, is_css_wide_value};
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, CssValue, types};

pub const NAME: &str = "pause";

pub const ALLOWED_VALUES: &[&str] = &["none", "x-weak", "weak", "medium", "strong", "x-strong"];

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
    let before = check_pause_value(ac, expression, NAME)?;
    if expression.end() {
        return Ok(());
    }
    let op = expression.get_operator();
    if op != SPACE {
        return Err(operator_error(op));
    }
    let after = check_pause_value(ac, expression, NAME)?;
    if is_css_wide_value(&before)? || is_css_wide_value(&after)? {
        return Err(value_error(&before, NAME));
    }
    Ok(())
}

/// `checkPauseValue(ac, expression, caller)`: `<time>`, a keyword or css-wide.
pub fn check_pause_value(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<CssValue, InvalidParam> {
    let val = current_value(expression)?;
    match val.get_type() {
        types::CSS_TIME => val.get_checkable_value()?.check_positiveness(ac, caller)?,
        types::CSS_IDENT => {
            let id = val.get_ident()?;
            if !CssIdent::is_css_wide(id) && get_allowed_ident(id).is_none() {
                return Err(value_error(&val, caller));
            }
        }
        _ => return Err(value_error(&val, caller)),
    }
    expression.next();
    Ok(val)
}
