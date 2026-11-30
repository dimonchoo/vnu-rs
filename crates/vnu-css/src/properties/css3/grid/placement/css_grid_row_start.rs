//! Port of `org.w3c.css.properties.css3.CssGridRowStart`.

use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "grid-row-start";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    check_grid_line(ac, expression, check, NAME)
}

/// `checkGridLine(ac, expression, check, caller)`.
pub fn check_grid_line(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
    caller: &str,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 3 {
        return Err(unrecognize());
    }
    let mut values = 0;
    let mut got_number = false;
    let mut got_custom_ident = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_NUMBER => {
                if got_number
                    || (val.get_raw_type() == types::CSS_NUMBER
                        && val.get_checkable_value()?.is_zero())
                {
                    return Err(value_error(&val, caller));
                }
                got_number = true;
            }
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if CssIdent::is_css_wide(id) || CssIdent::get_ident("auto") == *id {
                    if expression.get_count() > 1 {
                        return Err(value_error(&val, caller));
                    }
                } else if CssIdent::get_ident("span") == *id {
                    if values > 0 && expression.get_remaining_count() > 1 {
                        return Err(value_error(&val, caller));
                    }
                } else {
                    if got_custom_ident {
                        return Err(value_error(&val, caller));
                    }
                    got_custom_ident = true;
                }
            }
            _ => return Err(value_error(&val, caller)),
        }
        values += 1;
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    expression.next();
    Ok(())
}
