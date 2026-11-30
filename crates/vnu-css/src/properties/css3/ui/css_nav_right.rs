//! Port of `org.w3c.css.properties.css3.CssNavRight`.

use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "nav-right";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    super::css_nav_up::parse_nav(ac, expression, check, NAME)?;
    Ok(())
}
