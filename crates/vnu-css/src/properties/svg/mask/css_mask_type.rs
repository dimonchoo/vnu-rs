//! Port of `org.w3c.css.properties.svg.CssMaskType`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "mask-type";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["luminance", "alpha"];

/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

/// Java has no count check here.
pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    let val = current_value(expression)?;
    match val.get_type() {
        types::CSS_IDENT
            if {
                let id = val.get_ident()?;
                CssIdent::is_css_wide(id) || get_allowed_ident(id).is_some()
            } => {}
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}
