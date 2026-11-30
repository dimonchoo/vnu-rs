//! Port of `org.w3c.css.properties.css3.CssFontSize`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "font-size";

/// `absolute_values` followed by `relative_values` (`allowed_values`).
pub const ALLOWED_VALUES: &[&str] = &[
    "xx-small",
    "x-small",
    "small",
    "medium",
    "large",
    "x-large",
    "xx-large",
    "xxx-large",
    "smaller",
    "larger",
];

/// `getAllowedValue(ident)` (Java: `Arrays.binarySearch` on the sorted
/// table, which is a membership test).
pub fn get_allowed_value(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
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
        types::CSS_NUMBER | types::CSS_LENGTH | types::CSS_PERCENTAGE => {
            let p = val.get_checkable_value()?;
            if val.get_type() == types::CSS_NUMBER {
                p.check_equals_zero(ac, NAME)?;
            }
            p.check_positiveness(ac, NAME)?;
        }
        types::CSS_IDENT
            if {
                let id = val.get_ident()?;
                CssIdent::is_css_wide(id)
                    || get_allowed_value(id).is_some()
                    || CssIdent::get_ident("math") == *id
            } => {}
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}
