//! Port of `org.w3c.css.properties.css3.CssBorderInlineEnd`.

use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "border-inline-end";

/// `new CssBorderInlineEnd(ac, expression, check)`.
pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    crate::properties::css3::border::css_border::parse_border_side(ac, expression, check, NAME)?;
    Ok(())
}
