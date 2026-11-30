//! Port of `org.w3c.css.properties.css3.CssBorderImageSlice`.

use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "border-image-slice";

/// `getMatchingIdent(ident)`: `fill`.
pub fn is_matching_ident(ident: &CssIdent) -> bool {
    CssIdent::get_ident("fill") == *ident
}

/// `new CssBorderImageSlice(ac, expression, check)`.
pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 5 {
        return Err(unrecognize());
    }
    let mut got_fill = false;
    let mut nb_values = 0;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            // The percentage > 100 warning is dropped.
            types::CSS_NUMBER | types::CSS_PERCENTAGE => {
                val.get_checkable_value()?.check_positiveness(ac, NAME)?;
                nb_values += 1;
            }
            types::CSS_IDENT if CssIdent::is_css_wide(val.get_ident()?) => {
                if expression.get_count() > 1 {
                    return Err(unrecognize());
                }
                nb_values += 1;
            }
            types::CSS_IDENT if is_matching_ident(val.get_ident()?) => {
                if got_fill || (nb_values != 0 && expression.get_remaining_count() > 1) {
                    return Err(value_error(&val, NAME));
                }
                got_fill = true;
            }
            _ => return Err(value_error(&val, NAME)),
        }
        expression.next();
        if op != SPACE {
            return Err(operator_error(op));
        }
    }
    Ok(())
}
