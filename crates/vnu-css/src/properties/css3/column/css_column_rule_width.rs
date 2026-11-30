//! Port of `org.w3c.css.properties.css3.CssColumnRuleWidth`.

use crate::properties::css3::border::css_border_width::parse_border_side_width;
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "column-rule-width";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    parse_border_side_width(ac, expression, check, NAME)?;
    Ok(())
}
