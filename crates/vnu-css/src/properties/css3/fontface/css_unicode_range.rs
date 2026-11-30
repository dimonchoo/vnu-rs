//! Port of `org.w3c.css.properties.css3.fontface.CssUnicodeRange`.

use crate::properties::common::{current_value, operator_error, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::COMMA;
use crate::values::{CssExpression, types};

pub const NAME: &str = "unicode-range";

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    let mut count = 0;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_UNICODE_RANGE {
            return Err(value_error(&val, NAME));
        }
        count += 1;
        expression.next();
        if !expression.end() && op != COMMA {
            return Err(operator_error(op));
        }
    }
    if count == 0 {
        return Err(InvalidParam::new("few-value", &[NAME]));
    }
    Ok(())
}
