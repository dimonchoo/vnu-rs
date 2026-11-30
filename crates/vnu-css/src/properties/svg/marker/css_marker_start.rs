//! Port of `org.w3c.css.properties.svg.CssMarkerStart`.

use crate::properties::svg::marker::css_marker::check_marker_value;
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "marker-start";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    check_marker_value(ac, expression, check, NAME)
}
