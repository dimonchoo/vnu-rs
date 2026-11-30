//! Port of `org.w3c.css.properties.css3.CssAppearance`.

use crate::properties::common::{current_value, find_ident};
use crate::properties::common::{unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "appearance";

pub const ALLOWED_VALUES: &[&str] = &[
    "none",
    "auto",
    "textfield",
    "menulist-button",
    "searchfield",
    "textarea",
    "push-button",
    "slider-horizontal",
    "checkbox",
    "radio",
    "square-button",
    "menulist",
    "listbox",
    "meter",
    "progress-bar",
    "button",
];

/// The `<compat-auto>` keywords: the tail of `ALLOWED_VALUES`.
pub const COMPAT_AUTO: &[&str] = &[
    "searchfield",
    "textarea",
    "push-button",
    "slider-horizontal",
    "checkbox",
    "radio",
    "square-button",
    "menulist",
    "listbox",
    "meter",
    "progress-bar",
    "button",
];

pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn is_compat_auto(ident: &CssIdent) -> bool {
    find_ident(ident, COMPAT_AUTO).is_some()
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
    if !CssIdent::is_css_wide(id) && get_allowed_ident(id).is_none() {
        return Err(value_error(&val, NAME));
    }
    expression.next();
    Ok(())
}
