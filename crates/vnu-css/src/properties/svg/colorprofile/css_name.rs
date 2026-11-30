//! Port of `org.w3c.css.properties.svg.colorprofile.CssName`.

use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, types};

pub const NAME: &str = "name";

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let val = current_value(expression)?;
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    if val.get_type() != types::CSS_IDENT {
        return Err(value_error(&val, NAME));
    }
    expression.next();
    Ok(())
}
