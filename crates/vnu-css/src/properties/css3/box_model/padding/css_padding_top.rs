//! Port of `org.w3c.css.properties.css3.CssPaddingTop`.

use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "padding-top";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    super::css_padding::parse_padding(ac, expression, check, NAME)?;
    Ok(())
}
