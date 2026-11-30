//! Port of `org.w3c.css.properties.svg.CssStroke`.

use crate::properties::svg::paint::css_fill::parse_paint;
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "stroke";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    parse_paint(ac, expression, check, NAME)
}
