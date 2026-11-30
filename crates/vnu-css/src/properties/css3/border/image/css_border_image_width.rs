//! Port of `org.w3c.css.properties.css3.CssBorderImageWidth`.

use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "border-image-width";

/// `getMatchingIdent(ident)`: `auto`.
pub fn is_matching_ident(ident: &CssIdent) -> bool {
    CssIdent::get_ident("auto") == *ident
}

/// `new CssBorderImageWidth(ac, expression, check)`.
pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 4 {
        return Err(unrecognize());
    }
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_NUMBER | types::CSS_LENGTH | types::CSS_PERCENTAGE => {
                val.get_checkable_value()?.check_positiveness(ac, NAME)?;
            }
            types::CSS_IDENT if CssIdent::is_css_wide(val.get_ident()?) => {
                if expression.get_count() > 1 {
                    return Err(unrecognize());
                }
            }
            types::CSS_IDENT if is_matching_ident(val.get_ident()?) => {}
            _ => return Err(value_error(&val, NAME)),
        }
        expression.next();
        if op != SPACE {
            return Err(operator_error(op));
        }
    }
    Ok(())
}
