//! Port of `org.w3c.css.properties.svg.CssStrokeDasharray`.

use crate::properties::common::{current_value, operator_error, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::{COMMA, SPACE};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "stroke-dasharray";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    while !expression.end() {
        let op = expression.get_operator();
        let val = current_value(expression)?;
        match val.get_type() {
            types::CSS_NUMBER | types::CSS_PERCENTAGE | types::CSS_LENGTH => {
                val.get_checkable_value()?.check_positiveness(ac, NAME)?;
            }
            types::CSS_IDENT => {
                if expression.get_count() > 1 {
                    return Err(value_error(&val, NAME));
                }
                let id = val.get_ident()?;
                if !(CssIdent::is_css_wide(id) || *id == CssIdent::get_ident("none")) {
                    return Err(value_error(&val, NAME));
                }
            }
            _ => return Err(value_error(&val, NAME)),
        }
        if op != SPACE && op != COMMA {
            return Err(operator_error(op));
        }
        expression.next();
    }
    Ok(())
}
