//! Port of `org.w3c.css.properties.css3.CssHyphenateLimitLast`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "hyphenate-limit-last";
/// Java extends `css.CssHyphenateLimitZone`, so `getPropertyName()` in its errors is
/// `hyphenate-limit-zone`.
const CALLER: &str = "hyphenate-limit-zone";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["none", "always", "column", "page", "spread"];

/// `getAllowedIdent(ident)`.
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
        return Err(value_error(&val, CALLER));
    }
    let ident = val.get_ident()?;
    if !CssIdent::is_css_wide(ident) && get_allowed_ident(ident).is_none() {
        return Err(value_error(&val, CALLER));
    }
    expression.next();
    Ok(())
}
