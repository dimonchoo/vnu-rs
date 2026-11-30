//! Port of `org.w3c.css.properties.css3.CssFontWidth`.

use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "font-width";

// helper ported early by batch ae

/// `_allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &[
    "normal",
    "ultra-condensed",
    "extra-condensed",
    "condensed",
    "semi-condensed",
    "semi-expanded",
    "expanded",
    "extra-expanded",
    "ultra-expanded",
];

/// `getAllowedValue(ident)` (Java: `Arrays.binarySearch` on the sorted
/// table, which is a membership test).
pub fn get_allowed_value(ident: &CssIdent) -> Option<&'static str> {
    crate::properties::common::find_ident(ident, ALLOWED_VALUES)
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
        types::CSS_PERCENTAGE => {}
        types::CSS_IDENT
            if CssIdent::is_css_wide(val.get_ident()?)
                || get_allowed_value(val.get_ident()?).is_some() => {}
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}
