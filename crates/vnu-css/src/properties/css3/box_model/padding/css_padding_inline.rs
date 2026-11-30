//! Port of `org.w3c.css.properties.css3.CssPaddingInline`.

use crate::properties::common::value_is_ident;
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, operator::SPACE};

pub const NAME: &str = "padding-inline";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    let mut v = Vec::new();
    let op = expression.get_operator();
    v.push(super::css_padding::parse_padding(
        ac, expression, false, NAME,
    )?);
    if op != SPACE {
        return Err(operator_error(op));
    }
    if !expression.end() {
        v.push(super::css_padding::parse_padding(
            ac, expression, false, NAME,
        )?);
    }
    if v.len() != 1 && v.iter().any(|val| value_is_ident(val, "inherit")) {
        return Err(value_error(&"inherit", NAME));
    }
    Ok(())
}
