//! Port of `org.w3c.css.properties.css3.CssBorderImageRepeat`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "border-image-repeat";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["stretch", "repeat", "round", "space"];

/// `getMatchingIdent(ident)`.
pub fn get_matching_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

/// `new CssBorderImageRepeat(ac, expression, check)`.
pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(value_error(&val, NAME));
        }
        let id = val.get_ident()?;
        if CssIdent::is_css_wide(id) {
            if expression.get_count() > 1 {
                return Err(unrecognize());
            }
        } else if get_matching_ident(id).is_none() {
            return Err(value_error(&val, NAME));
        }
        expression.next();
        if op != SPACE {
            return Err(operator_error(op));
        }
    }
    Ok(())
}
