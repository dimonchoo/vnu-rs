//! Port of `org.w3c.css.properties.css3.counterstyle.CssPad`.

use super::css_additive_symbols::check_pair_item;
use crate::properties::common::{current_value, operator_error, unrecognize};
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;
use crate::values::operator::SPACE;

pub const NAME: &str = "pad";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    if expression.get_count() != 2 {
        return Err(unrecognize());
    }
    let mut got_int = false;
    let mut got_symbol = false;
    for _ in 0..2 {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        check_pair_item(ac, &val, &mut got_int, &mut got_symbol, NAME)?;
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    Ok(())
}
