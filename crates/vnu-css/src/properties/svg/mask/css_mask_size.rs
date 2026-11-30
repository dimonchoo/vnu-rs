//! Port of `org.w3c.css.properties.svg.CssMaskSize`.

use crate::properties::css3::background::css_background_size::check_background_size;
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "mask-size";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    check_background_size(ac, expression, NAME)
}
