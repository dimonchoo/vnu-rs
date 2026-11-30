//! Port of `org.w3c.css.properties.css3.CssContainIntrinsicBlockSize`.

use crate::properties::css3::contain::css_contain_intrinsic_size::parse_contain_intrinsic;
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

/// Java's `getPropertyName()` returns "contain-intrinsic-inline-size" here.
pub const NAME: &str = "contain-intrinsic-inline-size";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    parse_contain_intrinsic(ac, expression, NAME)
}
