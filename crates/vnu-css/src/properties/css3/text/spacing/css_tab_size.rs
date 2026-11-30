//! Port of `org.w3c.css.properties.css3.CssTabSize`.

use crate::properties::common::current_value;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "tab-size";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let val = current_value(expression)?;
    if check && expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    match val.get_type() {
        types::CSS_NUMBER => {
            let number = val.get_checkable_value()?;
            number.check_integer(ac, NAME)?;
            number.check_positiveness(ac, NAME)?;
        }
        types::CSS_LENGTH => val.get_checkable_value()?.check_positiveness(ac, NAME)?,
        types::CSS_IDENT if CssIdent::is_css_wide(val.get_ident()?) => {}
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
    }
    expression.next();
    Ok(())
}
