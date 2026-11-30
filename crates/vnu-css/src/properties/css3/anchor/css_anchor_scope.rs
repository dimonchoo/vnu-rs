//! Port of `org.w3c.css.properties.css3.CssAnchorScope`.

use super::css_anchor_name::parse_anchor_names;
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "anchor-scope";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    parse_anchor_names(ac, expression, &["none", "all"], NAME)?;
    Ok(())
}
