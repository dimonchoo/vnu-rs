//! Port of `org.w3c.css.properties.css3.viewport.CssMaxHeight`.

use crate::properties::common::check_viewport_length;
use crate::properties::common::{current_value, unrecognize};
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "max-height";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    if expression.get_count() > 1 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    check_viewport_length(ac, &val, NAME)?;
    expression.next();
    Ok(())
}
