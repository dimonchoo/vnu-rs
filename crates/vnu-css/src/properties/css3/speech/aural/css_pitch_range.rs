//! Port of `org.w3c.css.properties.css3.CssPitchRange`.

use crate::properties::common::{current_value, value_is_ident};
use crate::properties::common::{unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, types};

pub const NAME: &str = "pitch-range";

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
            let n = val.get_number()?;
            val.get_checkable_value()?.check_positiveness(ac, NAME)?;
            n.check_lower_equal_than(ac, 100.0)?;
        }
        types::CSS_IDENT if value_is_ident(&val, "inherit") => {}
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}
