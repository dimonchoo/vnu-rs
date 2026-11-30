//! Port of `org.w3c.css.properties.css3.CssRestAfter`.

use crate::properties::common::unrecognize;
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "rest-after";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    super::css_rest::check_rest_value(ac, expression, NAME)?;
    Ok(())
}
