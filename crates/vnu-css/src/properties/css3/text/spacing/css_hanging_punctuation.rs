//! Port of `org.w3c.css.properties.css3.CssHangingPunctuation`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "hanging-punctuation";

/// `endValues`.
pub const END_VALUES: &[&str] = &["force-end", "allow-end"];

/// `getEndValue(ident)`.
pub fn get_end_value(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, END_VALUES)
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 3 {
        return Err(unrecognize());
    }
    let mut val = current_value(expression)?;
    let mut op = expression.get_operator();
    if val.get_type() != types::CSS_IDENT {
        return Err(value_error(&val, NAME));
    }
    let mut ident = val.get_ident()?.clone();
    if CssIdent::is_css_wide(&ident) || CssIdent::get_ident("none") == ident {
        if check && expression.get_count() != 1 {
            return Err(value_error(&val, NAME));
        }
    } else {
        let (mut got_first, mut got_last, mut got_end) = (false, false, false);
        let mut nbgot = 0;
        loop {
            let matched = if !got_first && CssIdent::get_ident("first") == ident {
                got_first = true;
                true
            } else if !got_last && CssIdent::get_ident("last") == ident {
                got_last = true;
                true
            } else if !got_end && get_end_value(&ident).is_some() {
                got_end = true;
                true
            } else {
                false
            };
            if !matched {
                return Err(value_error(&val, NAME));
            }
            nbgot += 1;
            if expression.get_remaining_count() == 1 || (!check && nbgot == 3) {
                break;
            }
            if op != SPACE {
                return Err(operator_error(op));
            }
            expression.next();
            val = current_value(expression)?;
            op = expression.get_operator();
            if val.get_type() != types::CSS_IDENT {
                return Err(value_error(&val, NAME));
            }
            ident = val.get_ident()?.clone();
            if expression.end() {
                break;
            }
        }
    }
    expression.next();
    Ok(())
}
