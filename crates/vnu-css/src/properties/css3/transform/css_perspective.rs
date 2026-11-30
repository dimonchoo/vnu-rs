//! Port of `org.w3c.css.properties.css3.CssPerspective`.

use crate::properties::common::current_value;
use crate::properties::common::{unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "perspective";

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
        types::CSS_NUMBER | types::CSS_LENGTH => {
            if val.get_type() == types::CSS_NUMBER {
                val.get_checkable_value()?.check_equals_zero(ac, NAME)?;
            }
            val.get_checkable_value()?.check_positiveness(ac, NAME)?;
        }
        types::CSS_IDENT
            if CssIdent::get_ident("none") == *val.get_ident()?
                || CssIdent::is_css_wide(val.get_ident()?) => {}
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}
