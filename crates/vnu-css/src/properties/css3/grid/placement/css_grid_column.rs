//! Port of `org.w3c.css.properties.css3.CssGridColumn`.

use super::css_grid_row::parse_grid_lines;
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "grid-column";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    parse_grid_lines(ac, expression, check, 0, NAME)
}
