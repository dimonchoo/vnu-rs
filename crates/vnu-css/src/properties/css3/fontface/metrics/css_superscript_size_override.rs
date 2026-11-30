//! Port of `org.w3c.css.properties.css3.fontface.CssSuperscriptSizeOverride`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "superscript-size-override";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["normal", "from-font"];

/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_PERCENTAGE => {
                val.get_checkable_value()?.check_positiveness(ac, NAME)?;
            }
            types::CSS_IDENT if get_allowed_ident(val.get_ident()?).is_some() => {}
            _ => return Err(value_error(&val, NAME)),
        }
        expression.next();
        if !expression.end() && op != SPACE {
            return Err(operator_error(op));
        }
    }
    Ok(())
}
