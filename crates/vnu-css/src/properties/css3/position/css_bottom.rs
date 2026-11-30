//! Port of `org.w3c.css.properties.css3.CssBottom`.

use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "bottom";

/// `new CssBottom(ac, expression, check)`.
pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    super::css_top::parse_top(ac, expression, check, NAME)?;
    Ok(())
}
