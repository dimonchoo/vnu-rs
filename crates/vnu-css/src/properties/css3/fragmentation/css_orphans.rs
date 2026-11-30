//! Port of `org.w3c.css.properties.css3.CssOrphans`.

use crate::properties::common::current_value;
use crate::properties::common::{unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "orphans";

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
            let number = val.get_checkable_value()?;
            number.check_integer(ac, NAME)?;
            number.check_strict_positiveness(ac, NAME)?;
        }
        types::CSS_IDENT if CssIdent::is_css_wide(val.get_ident()?) => {}
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}
