//! Port of `org.w3c.css.properties.css3.CssBaselineShift`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "baseline-shift";

/// `CssBaselineShift.allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["sub", "super", "top", "center", "bottom"];

/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

/// `new CssBaselineShift(ac, expression, check)`. Java does not move the
/// cursor.
pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    match val.get_type() {
        types::CSS_NUMBER => val.get_checkable_value()?.check_equals_zero(ac, NAME),
        types::CSS_LENGTH | types::CSS_PERCENTAGE => Ok(()),
        types::CSS_IDENT => {
            let id = val.get_ident()?;
            if CssIdent::is_css_wide(id) || get_allowed_ident(id).is_some() {
                Ok(())
            } else {
                Err(value_error(&val, NAME))
            }
        }
        _ => Err(value_error(&val, NAME)),
    }
}
