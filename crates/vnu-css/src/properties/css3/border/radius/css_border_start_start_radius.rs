//! Port of `org.w3c.css.properties.css3.CssBorderStartStartRadius`.

use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "border-start-start-radius";

/// `new CssBorderStartStartRadius(ac, expression, check)`.
pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    super::css_border_radius::parse_border_corner_radius(ac, expression, check, NAME)
}
