//! Port of `org.w3c.css.properties.css3.CssGridAutoColumns`.

use super::css_grid_auto_rows::parse_track_list;
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "grid-auto-columns";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    parse_track_list(ac, expression, NAME)
}
