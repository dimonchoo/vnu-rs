//! Port of `org.w3c.css.properties.css3.CssObjectPosition`.

use crate::properties::common::unrecognize;
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "object-position";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 4 {
        return Err(unrecognize());
    }
    crate::properties::css3::background::css_background_position::check_syntax(
        ac, expression, NAME,
    )?;
    Ok(())
}
