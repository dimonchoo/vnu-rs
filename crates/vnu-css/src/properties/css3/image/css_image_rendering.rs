//! Port of `org.w3c.css.properties.css3.CssImageRendering`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "image-rendering";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["auto", "smooth", "high-quality", "crisp-edges", "pixelated"];

/// `getAllowedValue(ident)`.
pub fn get_allowed_value(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

/// `deprecated_values` (accepted with a warning).
pub const DEPRECATED_VALUES: &[&str] = &["optimizeSpeed", "optimizeQuality"];

/// `getDeprecatedValue(ident)`.
pub fn get_deprecated_value(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, DEPRECATED_VALUES)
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
    if !CssIdent::is_css_wide(ident)
        && get_allowed_value(ident).is_none()
        && get_deprecated_value(ident).is_none()
    {
        return Err(value_error(&val, NAME));
    }
    expression.next();
    Ok(())
}
