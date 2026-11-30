//! Port of `org.w3c.css.properties.svg.CssKerning`.

use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "kerning";

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    match val.get_type() {
        types::CSS_NUMBER | types::CSS_PERCENTAGE | types::CSS_LENGTH => {}
        types::CSS_IDENT
            if {
                let id = val.get_ident()?;
                CssIdent::is_css_wide(id) || *id == CssIdent::get_ident("auto")
            } => {}
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}
