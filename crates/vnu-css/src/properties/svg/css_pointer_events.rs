//! Port of `org.w3c.css.properties.svg.CssPointerEvents`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "pointer-events";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &[
    "visiblePainted",
    "visibleFill",
    "visibleStroke",
    "visible",
    "painted",
    "fill",
    "stroke",
    "all",
    "none",
];

/// `getAllowedValue(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    if val.get_type() != types::CSS_IDENT {
        return Err(value_error(&val, NAME));
    }
    let id = val.get_ident()?;
    // Java accepts `auto` with a "value-unofficial" warning (dropped).
    if !CssIdent::is_css_wide(id)
        && *id != CssIdent::get_ident("auto")
        && get_allowed_ident(id).is_none()
    {
        return Err(value_error(&val, NAME));
    }
    expression.next();
    Ok(())
}
