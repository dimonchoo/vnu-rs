//! Port of `org.w3c.css.properties.css3.CssFontSynthesis`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "font-synthesis";

/// `_allowedValues`.
pub const ALLOWED_VALUES: &[&str] = &["weight", "style", "small-caps"];

/// `getAllowedValue(ident)`.
pub fn get_allowed_value(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > ALLOWED_VALUES.len() {
        return Err(unrecognize());
    }
    let mut ids: Vec<&str> = Vec::new();
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(value_error(&val, NAME));
        }
        let id = val.get_ident()?;
        if CssIdent::is_css_wide(id) || CssIdent::get_ident("none") == *id {
            if expression.get_count() > 1 {
                return Err(value_error(&val, NAME));
            }
        } else {
            match get_allowed_value(id) {
                Some(ok) if !ids.contains(&ok) => ids.push(ok),
                _ => return Err(value_error(&val, NAME)),
            }
        }
        expression.next();
        if !expression.end() && op != SPACE {
            return Err(operator_error(op));
        }
    }
    Ok(())
}
