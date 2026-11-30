//! Port of `org.w3c.css.properties.css3.CssBreakBefore`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "break-before";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &[
    "auto",
    "avoid",
    "avoid-page",
    "page",
    "left",
    "right",
    "recto",
    "verso",
    "avoid-column",
    "column",
    "avoid-region",
    "region",
];

/// `getMatchingIdent(ident)`.
pub fn get_matching_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

/// `new CssBreakBefore(ac, expression, check)`.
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
    if !CssIdent::is_css_wide(id) && get_matching_ident(id).is_none() {
        return Err(value_error(&val, NAME));
    }
    expression.next();
    Ok(())
}
