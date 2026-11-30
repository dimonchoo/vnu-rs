//! Port of `org.w3c.css.properties.css3.CssInitialLetterAlign`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "initial-letter-align";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["alphabetic", "ideographic", "leading", "hanging"];

/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    let mut nb = 0;
    let mut got_border_box = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(value_error(&val, NAME));
        }
        let id = val.get_ident()?;
        if CssIdent::is_css_wide(id) {
            if expression.get_count() > 1 {
                return Err(value_error(&val, NAME));
            }
        } else if CssIdent::get_ident("border-box") == *id && nb == 0 {
            nb += 1;
            got_border_box = true;
        } else if get_allowed_ident(id).is_some() && (nb == 0 || got_border_box) {
            nb += 1;
        } else {
            return Err(value_error(&val, NAME));
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    Ok(())
}
