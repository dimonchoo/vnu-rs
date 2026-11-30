//! Port of `org.w3c.css.properties.svg.CssMaskRepeat`.

use crate::properties::css3::background::css_background_repeat::check_background_repeat;
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "mask-repeat";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    check_background_repeat(ac, expression, NAME)
}
