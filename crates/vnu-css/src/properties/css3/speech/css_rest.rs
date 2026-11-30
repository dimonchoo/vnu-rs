//! Port of `org.w3c.css.properties.css3.CssRest`.

// helper ported early by batch ad

use crate::properties::common::{current_value, find_ident, is_css_wide_value};
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, CssValue, types};

/// `CssRest.allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["none", "x-weak", "weak", "medium", "strong", "x-strong"];

/// `CssRest.checkRestValue(ac, expression, caller)`.
pub fn check_rest_value(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<CssValue, InvalidParam> {
    let val = current_value(expression)?;
    match val.get_type() {
        types::CSS_TIME => {
            val.get_checkable_value()?.check_positiveness(ac, caller)?;
            expression.next();
            return Ok(val);
        }
        types::CSS_IDENT => {
            let id = val.get_ident()?;
            if CssIdent::is_css_wide(id) || find_ident(id, ALLOWED_VALUES).is_some() {
                expression.next();
                return Ok(val);
            }
        }
        _ => {}
    }
    Err(InvalidParam::new("value", &[&val.to_string(), caller]))
}

pub const NAME: &str = "rest";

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
    let before = check_rest_value(ac, expression, NAME)?;
    if expression.end() {
        return Ok(());
    }
    let op = expression.get_operator();
    if op != SPACE {
        return Err(operator_error(op));
    }
    let after = check_rest_value(ac, expression, NAME)?;
    if is_css_wide_value(&before)? || is_css_wide_value(&after)? {
        return Err(value_error(&before, NAME));
    }
    Ok(())
}
