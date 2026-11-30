//! Port of `org.w3c.css.properties.css3.CssWillChange`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, operator_error, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::COMMA;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "will-change";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["scroll-position", "contents"];

/// `excluded_values`: not allowed as a `<custom-ident>`.
pub const EXCLUDED_VALUES: &[&str] = &[
    "will-change",
    "none",
    "all",
    "auto",
    "scroll-position",
    "contents",
];

/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

/// `isExcludedIdent(ident)`.
pub fn is_excluded_ident(ident: &CssIdent) -> bool {
    find_ident(ident, EXCLUDED_VALUES).is_some()
}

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
        let id = val.get_ident()?;
        if *id == CssIdent::get_ident("auto") {
            if expression.get_count() > 1 {
                return Err(value_error(&val, NAME));
            }
        } else if get_allowed_ident(id).is_none()
            && (CssIdent::is_css_wide(id) || is_excluded_ident(id))
        {
            // custom-ident
            return Err(value_error(&val, NAME));
        }
        if op != COMMA && expression.get_remaining_count() > 1 {
            return Err(operator_error(op));
        }
        expression.next();
    }
    Ok(())
}
