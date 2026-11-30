//! Port of `org.w3c.css.properties.css3.CssBackgroundImage`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, operator_error, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::COMMA;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "background-image";

pub const ALLOWED_VALUES: &[&str] = &["none"];

pub fn is_matching_ident(ident: &CssIdent) -> bool {
    find_ident(ident, ALLOWED_VALUES).is_some()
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
        match val.get_type() {
            types::CSS_URL | types::CSS_IMAGE => {}
            types::CSS_IDENT if CssIdent::is_css_wide(val.get_ident()?) => {
                if count > 0 || expression.get_count() > 1 {
                    return Err(value_error(&val, NAME));
                }
            }
            types::CSS_IDENT if is_matching_ident(val.get_ident()?) => {}
            _ => return Err(value_error(&val, NAME)),
        }
        count += 1;
        expression.next();
        if !expression.end() && op != COMMA {
            return Err(operator_error(op));
        }
    }
    Ok(())
}
