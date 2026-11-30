//! Port of `org.w3c.css.properties.css3.CssInset`.

use crate::properties::common::value_is_ident;
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, operator::SPACE};

pub const NAME: &str = "inset";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 4 {
        return Err(unrecognize());
    }
    let mut v = Vec::new();
    // Java reads the operator once, before the loop.
    let op = expression.get_operator();
    while !expression.end() {
        v.push(super::css_top::parse_top(ac, expression, false, NAME)?);
        if op != SPACE {
            return Err(operator_error(op));
        }
    }
    if v.len() != 1 && v.iter().any(|val| value_is_ident(val, "inherit")) {
        return Err(value_error(&"inherit", NAME));
    }
    Ok(())
}
