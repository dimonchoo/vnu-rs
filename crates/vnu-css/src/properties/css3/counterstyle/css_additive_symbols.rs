//! Port of `org.w3c.css.properties.css3.counterstyle.CssAdditiveSymbols`.

use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::{COMMA, SPACE};
use crate::values::{CssExpression, CssIdent, CssValue, types};

pub const NAME: &str = "additive-symbols";

/// One item of an `<integer> && <symbol>` pair (shared with `pad`): the
/// `switch` of the Java constructor, with `got_int` / `got_symbol` updated.
pub fn check_pair_item(
    ac: &mut ApplContext,
    val: &CssValue,
    got_int: &mut bool,
    got_symbol: &mut bool,
    caller: &str,
) -> Result<(), InvalidParam> {
    match val.get_type() {
        types::CSS_URL | types::CSS_IMAGE | types::CSS_STRING => {
            if *got_symbol {
                return Err(value_error(val, caller));
            }
            *got_symbol = true;
        }
        types::CSS_IDENT => {
            if CssIdent::is_css_wide(val.get_ident()?) {
                return Err(value_error(val, caller));
            }
            if *got_symbol {
                return Err(value_error(val, caller));
            }
            *got_symbol = true;
        }
        types::CSS_NUMBER => {
            val.get_checkable_value()?.check_integer(ac, caller)?;
            if *got_int {
                return Err(value_error(val, caller));
            }
            *got_int = true;
        }
        _ => return Err(value_error(val, caller)),
    }
    Ok(())
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    let mut op = SPACE;
    let mut count = 0;
    if expression.get_count() % 2 == 1 {
        return Err(unrecognize());
    }
    while !expression.end() {
        let mut got_symbol = false;
        let mut got_int = false;
        for i in 0..2 {
            let val = current_value(expression)?;
            op = expression.get_operator();
            check_pair_item(ac, &val, &mut got_int, &mut got_symbol, NAME)?;
            if i == 0 && op != SPACE {
                return Err(operator_error(op));
            }
            expression.next();
        }
        count += 1;
        if op != COMMA && !expression.end() {
            return Err(operator_error(op));
        }
    }
    if count == 0 {
        return Err(unrecognize());
    }
    Ok(())
}
