//! Port of `org.w3c.css.properties.css3.fontpalettevalues.CssBasePalette`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "base-palette";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["light", "dark"];

/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    if expression.get_remaining_count() > 1 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    match val.get_type() {
        types::CSS_NUMBER => {
            val.get_checkable_value()?.check_positiveness(ac, NAME)?;
        }
        types::CSS_IDENT
            if CssIdent::is_css_wide(val.get_ident()?)
                || get_allowed_ident(val.get_ident()?).is_some() => {}
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}
