//! Port of `org.w3c.css.properties.css3.CssZoom`.

use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, types};

pub const NAME: &str = "zoom";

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
        types::CSS_NUMBER | types::CSS_PERCENTAGE => {
            val.get_checkable_value()?.check_positiveness(ac, NAME)?
        }
        // Java accepts any identifier here (it only keeps the CSS-wide ones).
        types::CSS_IDENT => {}
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}
