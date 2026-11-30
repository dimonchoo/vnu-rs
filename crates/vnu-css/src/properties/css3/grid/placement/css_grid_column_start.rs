//! Port of `org.w3c.css.properties.css3.CssGridColumnStart`.

use super::css_grid_row_start::check_grid_line;
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "grid-column-start";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    check_grid_line(ac, expression, check, NAME)
}
