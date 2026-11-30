//! Port of `org.w3c.css.properties.css3.CssTransformBox`.

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "transform-box";

pub const ALLOWED_VALUES: &[&str] = &[
    "content-box",
    "border-box",
    "fill-box",
    "stroke-box",
    "view-box",
];

/// `getAllowedValue(ident)`: `none` or one of the boxes.
pub fn get_allowed_value(ident: &CssIdent) -> Option<&'static str> {
    if CssIdent::get_ident("none") == *ident {
        return Some("none");
    }
    find_ident(ident, ALLOWED_VALUES)
}

pub fn get_matching_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let val = current_value(expression)?;
    if val.get_type() != types::CSS_IDENT {
        return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
    }
    let ident = val.get_ident()?;
    if !CssIdent::is_css_wide(ident) && get_allowed_value(ident).is_none() {
        return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
    }
    expression.next();
    Ok(())
}
