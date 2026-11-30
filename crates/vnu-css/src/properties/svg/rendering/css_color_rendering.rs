//! Port of `org.w3c.css.properties.svg.CssColorRendering`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "color-rendering";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["auto", "optimizeSpeed", "optimizeQuality"];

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
    let ident = val.get_ident()?;
    if !(CssIdent::is_css_wide(ident) || get_allowed_ident(ident).is_some()) {
        return Err(value_error(&val, NAME));
    }
    expression.next();
    Ok(())
}
