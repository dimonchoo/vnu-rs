//! Port of `org.w3c.css.properties.css3.CssPositionTry`.

use crate::properties::common::current_value;
use crate::properties::common::{operator_error, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "position-try";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let val = current_value(expression)?;
    if val.get_type() == types::CSS_IDENT {
        let id = val.get_ident()?;
        if CssIdent::is_css_wide(id) {
            if expression.get_count() > 1 {
                return Err(value_error(&val, NAME));
            }
            expression.next();
            return Ok(());
        }
        if super::css_position_try_order::get_allowed_ident(id).is_some() {
            let op = expression.get_operator();
            expression.next();
            if expression.end() {
                return Err(value_error(&val, NAME));
            }
            if op != SPACE {
                return Err(operator_error(op));
            }
            let next = current_value(expression)?;
            if next.get_type() == types::CSS_IDENT && CssIdent::is_css_wide(next.get_ident()?) {
                return Err(value_error(&next, NAME));
            }
        }
    }
    super::css_position_try_fallbacks::parse(ac, expression, check)
}
