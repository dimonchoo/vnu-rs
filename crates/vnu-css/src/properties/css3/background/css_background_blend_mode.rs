//! Port of `org.w3c.css.properties.css3.CssBackgroundBlendMode`.

use crate::properties::common::{current_value, operator_error, value_error};
use crate::properties::css3::effects::css_mix_blend_mode;
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::COMMA;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "background-blend-mode";

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(value_error(&val, NAME));
        }
        let ident = val.get_ident()?;
        if CssIdent::is_css_wide(ident) {
            if expression.get_count() > 1 {
                return Err(value_error(&val, NAME));
            }
        } else if css_mix_blend_mode::get_allowed_ident(ident).is_none() {
            return Err(value_error(&val, NAME));
        }
        expression.next();
        if op != COMMA && !expression.end() {
            return Err(operator_error(op));
        }
    }
    Ok(())
}
