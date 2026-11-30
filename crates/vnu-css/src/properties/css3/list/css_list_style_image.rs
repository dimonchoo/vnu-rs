//! Port of `org.w3c.css.properties.css3.CssListStyleImage`.

use crate::properties::common::current_value;
use crate::properties::common::{unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "list-style-image";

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
        types::CSS_IMAGE | types::CSS_URL => {}
        types::CSS_IDENT
            if {
                let id = val.get_ident()?;
                CssIdent::is_css_wide(id) || CssIdent::get_ident("none") == *id
            } => {}
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}
