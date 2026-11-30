//! Port of `org.w3c.css.properties.css3.CssMarginBottom`.

use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "margin-bottom";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    super::css_margin::parse_margin(ac, expression, check, NAME)?;
    Ok(())
}
