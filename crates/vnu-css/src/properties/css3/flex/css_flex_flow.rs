//! Port of `org.w3c.css.properties.css3.CssFlexFlow`.

use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

use super::{css_flex_direction, css_flex_wrap};

pub const NAME: &str = "flex-flow";

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    let mut got_direction = false;
    let mut got_wrap = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(value_error(&val, NAME));
        }
        let ident = val.get_ident()?;
        if CssIdent::is_css_wide(ident) {
            if expression.get_count() > 1 {
                return Err(value_error(&val, NAME));
            }
        } else if !got_direction && css_flex_direction::get_allowed_ident(ident).is_some() {
            got_direction = true;
        } else if !got_wrap && css_flex_wrap::get_allowed_ident(ident).is_some() {
            got_wrap = true;
        } else {
            return Err(value_error(&val, NAME));
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    Ok(())
}
