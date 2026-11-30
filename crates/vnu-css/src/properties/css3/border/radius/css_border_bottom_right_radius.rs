//! Port of `org.w3c.css.properties.css3.CssBorderBottomRightRadius`.

use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "border-bottom-right-radius";

/// `new CssBorderBottomRightRadius(ac, expression, check)`.
pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    super::css_border_radius::parse_border_corner_radius(ac, expression, check, NAME)
}
