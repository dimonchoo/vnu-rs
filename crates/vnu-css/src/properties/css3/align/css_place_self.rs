//! Port of `org.w3c.css.properties.css3.CssPlaceSelf`.

use super::css_align_self::parse_align_self;
use super::css_justify_self::parse_justify_self;
use crate::properties::common::current_value;
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;
use crate::values::operator::SPACE;

pub const NAME: &str = "place-self";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 4 {
        return Err(unrecognize());
    }
    parse_align_self(ac, expression, NAME)?;
    if expression.end() {
        return Ok(());
    }
    let op = expression.get_operator();
    if op != SPACE {
        return Err(operator_error(op));
    }
    // Java copies the rest into a new expression before parsing justify-self.
    let mut ex = CssExpression::new();
    while !expression.end() {
        ex.add_value(current_value(expression)?);
        ex.set_operator(expression.get_operator());
        expression.next();
    }
    parse_justify_self(ac, &mut ex, NAME)?;
    if !ex.end() {
        // Java reads the (ended) original expression here: a NullPointerException.
        return Err(value_error(&current_value(expression)?, NAME));
    }
    Ok(())
}
