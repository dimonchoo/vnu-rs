//! Port of `org.w3c.css.properties.css3.CssPlaceContent`.

use super::css_align_content::parse_align_content;
use super::css_justify_content::parse_justify_content;
use crate::properties::common::current_value;
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;
use crate::values::operator::SPACE;

pub const NAME: &str = "place-content";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 4 {
        return Err(unrecognize());
    }
    parse_align_content(ac, expression, NAME)?;
    if expression.end() {
        return Ok(());
    }
    let op = expression.get_operator();
    if op != SPACE {
        return Err(operator_error(op));
    }
    parse_justify_content(ac, expression, NAME)?;
    if !expression.end() {
        return Err(value_error(&current_value(expression)?, NAME));
    }
    Ok(())
}
