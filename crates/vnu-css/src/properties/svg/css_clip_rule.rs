//! Port of `org.w3c.css.properties.svg.CssClipRule`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

/// Java's base class `css.CssClipRule` returns "clip-path" from
/// `getPropertyName()`; kept as is.
pub const NAME: &str = "clip-path";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["nonzero", "evenodd"];

/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let val = current_value(expression)?;
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    if val.get_type() != types::CSS_IDENT {
        return Err(value_error(&val, NAME));
    }
    let id = val.get_ident()?;
    if !(CssIdent::is_css_wide(id) || get_allowed_ident(id).is_some()) {
        return Err(value_error(&val, NAME));
    }
    expression.next();
    Ok(())
}
