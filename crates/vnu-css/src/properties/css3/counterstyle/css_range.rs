//! Port of `org.w3c.css.properties.css3.counterstyle.CssRange`.

use crate::properties::common::value_is_ident;
use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;
use crate::values::operator::{COMMA, SPACE};
use crate::values::types;

pub const NAME: &str = "range";

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    let mut op = SPACE;
    if expression.get_count() == 1 {
        let val = current_value(expression)?;
        // Java does not call `expression.next()` here.
        if !(val.get_type() == types::CSS_IDENT && value_is_ident(&val, "auto")) {
            return Err(value_error(&val, NAME));
        }
        return Ok(());
    }
    if expression.get_count() % 2 == 1 {
        return Err(unrecognize());
    }
    let mut count = 0;
    while !expression.end() {
        for i in 0..2 {
            let val = current_value(expression)?;
            op = expression.get_operator();
            match val.get_type() {
                types::CSS_NUMBER => {}
                // Java: an ident other than `infinite` is silently dropped.
                types::CSS_IDENT => {}
                _ => return Err(value_error(&val, NAME)),
            }
            if i == 0 && op != SPACE {
                return Err(operator_error(op));
            }
            expression.next();
        }
        count += 1;
        if op != COMMA && !expression.end() {
            return Err(operator_error(op));
        }
    }
    if count == 0 {
        return Err(unrecognize());
    }
    Ok(())
}
