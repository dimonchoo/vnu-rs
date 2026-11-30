//! Port of `org.w3c.css.properties.css3.CssTextSpacingTrim`.

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "text-spacing-trim";

/// `spacing_trim`: the values `text-spacing` takes too.
pub const SPACING_TRIM: &[&str] = &[
    "space-all",
    "normal",
    "trim-auto",
    "trim-start",
    "space-first",
    "trim-all",
];

/// `allowed_values`: `spacing_trim` plus `auto`.
pub const ALLOWED_VALUES: &[&str] = &[
    "space-all",
    "normal",
    "trim-auto",
    "trim-start",
    "space-first",
    "trim-all",
    "auto",
];

/// `CssTextSpacingTrim.getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

/// `CssTextSpacingTrim.getSpacingTrimIdent(ident)`.
pub fn get_spacing_trim_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, SPACING_TRIM)
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let val = current_value(expression)?;
    if check && expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    if val.get_type() != types::CSS_IDENT {
        return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
    }
    let id = val.get_ident()?;
    if !CssIdent::is_css_wide(id) && get_allowed_ident(id).is_none() {
        return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
    }
    expression.next();
    Ok(())
}
