//! Port of `org.w3c.css.properties.css3.CssPaddingInlineStart`.

use crate::properties::common::unrecognize;
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "padding-inline-start";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    super::css_padding::parse_padding(ac, expression, check, NAME)?;
    Ok(())
}
