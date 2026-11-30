//! Port of `org.w3c.css.properties.css3.CssOverflowBlock`.

use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "overflow-block";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    super::css_overflow::check_overflow_axis(ac, expression, check, NAME)?;
    Ok(())
}
