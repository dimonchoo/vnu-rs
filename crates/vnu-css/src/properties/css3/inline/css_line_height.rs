//! Port of `org.w3c.css.properties.css3.CssLineHeight`.

use crate::properties::common::{current_value, value_is_ident};
use crate::properties::common::{unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "line-height";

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
        types::CSS_IDENT => {
            // `normal.equals(val)`: a plain ident only.
            if !CssIdent::is_css_wide(val.get_ident()?) && !value_is_ident(&val, "normal") {
                return Err(value_error(&val, NAME));
            }
        }
        types::CSS_LENGTH | types::CSS_NUMBER | types::CSS_PERCENTAGE => {
            val.get_checkable_value()?.check_positiveness(ac, NAME)?;
        }
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}
