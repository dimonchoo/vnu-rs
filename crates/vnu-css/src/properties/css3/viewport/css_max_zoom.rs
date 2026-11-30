//! Port of `org.w3c.css.properties.css3.viewport.CssMaxZoom`.

use crate::properties::common::check_viewport_zoom;
use crate::properties::common::{current_value, unrecognize};
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "max-zoom";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    if expression.get_count() > 1 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    check_viewport_zoom(ac, &val, NAME)?;
    expression.next();
    Ok(())
}
