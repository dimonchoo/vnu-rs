//! Port of `org.w3c.css.properties.css3.CssBaselineSource`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "baseline-source";

/// `CssBaselineSource.allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["auto", "first", "last"];

/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

/// `new CssBaselineSource(ac, expression, check)`. Java does not move the
/// cursor.
pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    if val.get_type() == types::CSS_IDENT {
        let id = val.get_ident()?;
        if CssIdent::is_css_wide(id) || get_allowed_ident(id).is_some() {
            return Ok(());
        }
    }
    Err(value_error(&val, NAME))
}
