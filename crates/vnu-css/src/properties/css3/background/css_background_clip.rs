//! Port of `org.w3c.css.properties.css3.CssBackgroundClip`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, operator_error, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::COMMA;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "background-clip";

pub const BORDER_BOX: &str = "border-box";
pub const TEXT: &str = "text";

pub const ALLOWED_VALUES: &[&str] = &["border-box", "padding-box", "content-box"];

pub fn get_matching_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn is_matching_ident(ident: &CssIdent) -> bool {
    get_matching_ident(ident).is_some()
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    let mut count = 0;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(value_error(&val, NAME));
        }
        let ident = val.get_ident()?;
        if CssIdent::is_css_wide(ident) {
            if count > 0 || expression.get_count() > 1 {
                return Err(value_error(&val, NAME));
            }
        } else if get_matching_ident(ident).is_none() && *ident != CssIdent::get_ident(TEXT) {
            return Err(value_error(&val, NAME));
        }
        count += 1;
        expression.next();
        if !expression.end() && op != COMMA {
            return Err(operator_error(op));
        }
    }
    Ok(())
}
