//! Port of `org.w3c.css.properties.svg.CssBaselineShift`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "baseline-shift";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["baseline", "sub", "super"];

/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

/// Java never calls `expression.next()` here; kept as is.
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
        types::CSS_NUMBER => {
            // Falls through to the length case in Java.
            val.get_checkable_value()?.check_equals_zero(ac, NAME)?;
        }
        types::CSS_LENGTH | types::CSS_PERCENTAGE => {}
        types::CSS_IDENT
            if {
                let id = val.get_ident()?;
                CssIdent::is_css_wide(id) || get_allowed_ident(id).is_some()
            } => {}
        _ => return Err(value_error(&val, NAME)),
    }
    Ok(())
}
