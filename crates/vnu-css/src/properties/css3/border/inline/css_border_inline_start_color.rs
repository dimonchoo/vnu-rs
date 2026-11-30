//! Port of `org.w3c.css.properties.css3.CssBorderInlineStartColor`.

use crate::properties::common::unrecognize;
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "border-inline-start-color";

/// `new CssBorderInlineStartColor(ac, expression, check)`.
pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    crate::properties::css3::border::css_border_color::parse_border_side_color(
        ac, expression, check, NAME,
    )?;
    Ok(())
}
