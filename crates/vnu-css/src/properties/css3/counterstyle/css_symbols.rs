//! Port of `org.w3c.css.properties.css3.counterstyle.CssSymbols`.

use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "symbols";

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    let mut count = 0;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_URL | types::CSS_IMAGE | types::CSS_STRING => {}
            types::CSS_IDENT if !CssIdent::is_css_wide(val.get_ident()?) => {}
            _ => return Err(value_error(&val, NAME)),
        }
        count += 1;
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    if count == 0 {
        return Err(unrecognize());
    }
    Ok(())
}
