//! Port of `org.w3c.css.properties.svg.CssColorProfile`.

use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, types};

pub const NAME: &str = "color-profile";

/// Java accepts a URL or any identifier (CSS-wide, `sRGB` or a name).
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
        types::CSS_URL | types::CSS_IDENT => {}
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}
