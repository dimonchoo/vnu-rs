//! Port of `org.w3c.css.properties.css3.CssOpacity`.
//!
//! Out-of-range numbers and percentages are clamped with a warning in
//! Java; warnings are dropped here, so they are accepted.

use crate::properties::common::current_value;
use crate::properties::common::value_error;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "opacity";

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    let val = current_value(expression)?;
    match val.get_type() {
        types::CSS_NUMBER | types::CSS_PERCENTAGE => {
            // `isPositive()` / `warnPositiveness()` go through the checkable value.
            val.get_checkable_value()?;
        }
        types::CSS_IDENT if CssIdent::is_css_wide(val.get_ident()?) => {}
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}
