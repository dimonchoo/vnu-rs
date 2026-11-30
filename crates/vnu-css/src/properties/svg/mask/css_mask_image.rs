//! Port of `org.w3c.css.properties.svg.CssMaskImage`.

use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::COMMA;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "mask-image";

/// `getAllowedIdent(ident)`: only `none`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    (*ident == CssIdent::get_ident("none")).then_some("none")
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_URL | types::CSS_IMAGE => {}
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if CssIdent::is_css_wide(id) {
                    if expression.get_count() > 1 {
                        return Err(unrecognize());
                    }
                } else if get_allowed_ident(id).is_none() {
                    return Err(value_error(&val, NAME));
                }
            }
            _ => return Err(value_error(&val, NAME)),
        }
        expression.next();
        if op != COMMA && !expression.end() {
            return Err(operator_error(op));
        }
    }
    Ok(())
}
