//! Port of `org.w3c.css.properties.css3.CssLinePadding`.

use crate::properties::common::current_value;
use crate::properties::common::{unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "line-padding";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let val = current_value(expression)?;
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    match val.get_type() {
        types::CSS_IDENT => {
            if !CssIdent::is_css_wide(val.get_ident()?) {
                return Err(value_error(&val, NAME));
            }
        }
        types::CSS_NUMBER | types::CSS_LENGTH => {
            if val.get_type() == types::CSS_NUMBER {
                val.get_checkable_value()?.check_equals_zero(ac, NAME)?;
            }
        }
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}
