//! Port of `org.w3c.css.properties.css3.CssGridTemplateAreas`.

use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "grid-template-areas";

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_STRING => {}
            types::CSS_IDENT
                if {
                    let id = val.get_ident()?;
                    CssIdent::is_css_wide(id) || CssIdent::get_ident("none") == *id
                } =>
            {
                if expression.get_count() > 1 {
                    return Err(unrecognize());
                }
            }
            _ => return Err(value_error(&val, NAME)),
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    Ok(())
}
