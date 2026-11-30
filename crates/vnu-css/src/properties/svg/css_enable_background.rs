//! Port of `org.w3c.css.properties.svg.CssEnableBackground`.

use crate::properties::common::{current_value, operator_error, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::{COMMA, SPACE};
use crate::values::{CssExpression, CssIdent, types};

/// Java's base class `css.CssEnableBackground` returns "kerning" from
/// `getPropertyName()`; kept as is.
pub const NAME: &str = "kerning";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    let mut nb_coord = 0;
    let mut got_new = false;
    while !expression.end() {
        let op = expression.get_operator();
        let val = current_value(expression)?;
        match val.get_type() {
            types::CSS_NUMBER => {
                nb_coord += 1;
                if !got_new || nb_coord > 4 {
                    return Err(value_error(&val, NAME));
                }
                if nb_coord > 2 {
                    val.get_checkable_value()?.check_positiveness(ac, NAME)?;
                }
            }
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if CssIdent::is_css_wide(id) || *id == CssIdent::get_ident("accumulate") {
                    if expression.get_count() > 1 {
                        return Err(value_error(&val, NAME));
                    }
                } else if *id == CssIdent::get_ident("new") && !got_new {
                    got_new = true;
                } else {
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
