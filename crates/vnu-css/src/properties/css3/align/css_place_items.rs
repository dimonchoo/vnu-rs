//! Port of `org.w3c.css.properties.css3.CssPlaceItems`.

use super::css_align_items::parse_align_items;
use super::css_justify_items::parse_justify_items;
use crate::properties::common::current_value;
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;
use crate::values::operator::SPACE;

pub const NAME: &str = "place-items";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 4 {
        return Err(unrecognize());
    }
    parse_align_items(ac, expression, NAME)?;
    if expression.end() {
        return Ok(());
    }
    let op = expression.get_operator();
    if op != SPACE {
        return Err(operator_error(op));
    }
    parse_justify_items(ac, expression, NAME)?;
    if !expression.end() {
        return Err(value_error(&current_value(expression)?, NAME));
    }
    Ok(())
}
