//! Port of `org.w3c.css.properties.css3.CssIcon`.

use crate::properties::common::{current_value, operator_error, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::COMMA;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "icon";

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_URL => {}
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if !CssIdent::is_css_wide(id) && CssIdent::get_ident("auto") != *id {
                    return Err(value_error(&val, NAME));
                }
                if expression.get_count() > 1 {
                    return Err(value_error(&val, NAME));
                }
            }
            _ => return Err(value_error(&val, NAME)),
        }
        expression.next();
        if !expression.end() && op != COMMA {
            return Err(operator_error(op));
        }
    }
    Ok(())
}
