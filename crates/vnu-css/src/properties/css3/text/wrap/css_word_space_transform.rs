//! Port of `org.w3c.css.properties.css3.CssWordSpaceTransform`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "word-space-transform";

/// `allowed_action_values`.
pub const ALLOWED_ACTION_VALUES: &[&str] = &["space", "ideographic-space"];

/// `getMatchingMainIdent(ident)`.
pub fn get_matching_main_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_ACTION_VALUES)
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let mut got_main = false;
    let mut got_auto = false;
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(value_error(&val, NAME));
        }
        let ident = val.get_ident()?;
        if CssIdent::is_css_wide(ident) || *ident == CssIdent::get_ident("none") {
            if expression.get_count() > 1 {
                return Err(value_error(&val, NAME));
            }
        } else if *ident == CssIdent::get_ident("auto-phrase") && !got_auto {
            got_auto = true;
        } else if !got_main {
            if get_matching_main_ident(ident).is_none() {
                return Err(value_error(&val, NAME));
            }
            got_main = true;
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
