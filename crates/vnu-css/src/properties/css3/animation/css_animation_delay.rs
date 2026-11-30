//! Port of `org.w3c.css.properties.css3.CssAnimationDelay`.

use crate::properties::common::{current_value, operator_error, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::COMMA;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "animation-delay";

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    let mut count = 0;
    let mut gotinherit = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_TIME => {}
            types::CSS_IDENT if CssIdent::is_css_wide(val.get_ident()?) => gotinherit = true,
            _ => return Err(value_error(&val, NAME)),
        }
        count += 1;
        expression.next();
        if !expression.end() && op != COMMA {
            return Err(operator_error(op));
        }
    }
    if gotinherit && count > 1 {
        // Java reports the `inherit` constant, whatever the keyword.
        return Err(value_error(&"inherit", NAME));
    }
    Ok(())
}
