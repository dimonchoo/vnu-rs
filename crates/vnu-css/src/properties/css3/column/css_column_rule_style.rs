//! Port of `org.w3c.css.properties.css3.CssColumnRuleStyle`.

use crate::properties::css3::border::css_border_style::parse_border_side_style;
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "column-rule-style";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    parse_border_side_style(ac, expression, check, NAME)?;
    Ok(())
}
