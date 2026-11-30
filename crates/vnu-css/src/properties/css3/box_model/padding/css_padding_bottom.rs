//! Port of `org.w3c.css.properties.css3.CssPaddingBottom`.

use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "padding-bottom";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    super::css_padding::parse_padding(ac, expression, check, NAME)?;
    Ok(())
}
