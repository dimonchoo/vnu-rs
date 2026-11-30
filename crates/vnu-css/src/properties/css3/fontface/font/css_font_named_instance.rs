//! Port of `org.w3c.css.properties.css3.fontface.CssFontNamedInstance`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "font-named-instance";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["auto"];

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
    match val.get_type() {
        types::CSS_STRING => {}
        types::CSS_IDENT if get_allowed_ident(val.get_ident()?).is_some() => {}
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}
