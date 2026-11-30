//! Port of `org.w3c.css.properties.css3.CssFontWeight`.

use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "font-weight";

// helper ported early by batch ae

/// `_absolute_values`.
pub const ABSOLUTE_VALUES: &[&str] = &["normal", "bold"];

/// `_absolute_values` followed by `_non_absolute_values`.
pub const ALLOWED_VALUES: &[&str] = &["normal", "bold", "bolder", "lighter"];

/// `getAllowedValue(ident)`.
pub fn get_allowed_value(ident: &CssIdent) -> Option<&'static str> {
    crate::properties::common::find_ident(ident, ALLOWED_VALUES)
}

/// `getAllowedAbsoluteValue(ident)`.
pub fn get_allowed_absolute_value(ident: &CssIdent) -> Option<&'static str> {
    crate::properties::common::find_ident(ident, ABSOLUTE_VALUES)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    match val.get_type() {
        types::CSS_NUMBER => {
            if val.get_raw_type() == types::CSS_NUMBER {
                let num = val.get_number()?;
                num.check_greater_equal_than(ac, 1.0)?;
                num.check_lower_equal_than(ac, 1000.0)?;
            } else {
                val.get_checkable_value()?
                    .check_strict_positiveness(ac, NAME)?;
            }
        }
        types::CSS_IDENT
            if CssIdent::is_css_wide(val.get_ident()?)
                || get_allowed_value(val.get_ident()?).is_some() => {}
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}
