//! Port of `org.w3c.css.properties.css3.CssBorderStartEndRadius`.

use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "border-start-end-radius";

/// `new CssBorderStartEndRadius(ac, expression, check)`.
pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    super::css_border_radius::parse_border_corner_radius(ac, expression, check, NAME)
}
