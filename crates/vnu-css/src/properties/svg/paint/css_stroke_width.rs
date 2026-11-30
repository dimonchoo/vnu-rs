//! Port of `org.w3c.css.properties.svg.CssStrokeWidth`.

use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "stroke-width";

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
        types::CSS_NUMBER | types::CSS_PERCENTAGE | types::CSS_LENGTH => {
            val.get_checkable_value()?.check_positiveness(ac, NAME)?;
        }
        types::CSS_IDENT if CssIdent::is_css_wide(val.get_ident()?) => {}
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}
