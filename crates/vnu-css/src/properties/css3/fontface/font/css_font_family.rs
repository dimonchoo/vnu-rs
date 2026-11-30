//! Port of `org.w3c.css.properties.css3.fontface.CssFontFamily`.

use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::properties::css3::font::css_font_family::get_generic_font_name;
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, types};

pub const NAME: &str = "font-family";

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let mut val = current_value(expression)?;
    let mut op = expression.get_operator();
    match val.get_type() {
        types::CSS_STRING => {
            if check && expression.get_count() > 1 {
                return Err(unrecognize());
            }
        }
        types::CSS_IDENT => {
            let mut idval = vec![val.get_ident()?.clone()];
            while op == SPACE && expression.get_remaining_count() > 1 {
                expression.next();
                op = expression.get_operator();
                val = current_value(expression)?;
                if val.get_type() == types::CSS_IDENT {
                    idval.push(val.get_ident()?.clone());
                } else {
                    return Err(value_error(&val, NAME));
                }
            }
            if op != SPACE {
                return Err(operator_error(op));
            }
            // checkExpression: several idents become a string (warning only).
            if idval.len() == 1 && get_generic_font_name(&idval[0]).is_some() {
                return Err(value_error(&idval[0], NAME));
            }
        }
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}
