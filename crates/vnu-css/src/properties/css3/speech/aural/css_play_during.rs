//! Port of `org.w3c.css.properties.css3.CssPlayDuring`.

use crate::properties::common::current_value;
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "play-during";

/// `getAllowedIdent(ident)`: `auto` or `none`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    ["auto", "none"]
        .into_iter()
        .find(|s| CssIdent::get_ident(s) == *ident)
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
    match val.get_type() {
        types::CSS_URL => {
            if expression.get_remaining_count() > 1 {
                expression.next();
                if op != SPACE {
                    return Err(operator_error(op));
                }
                val = current_value(expression)?;
                op = expression.get_operator();
                if val.get_type() != types::CSS_IDENT {
                    return Err(value_error(&val, NAME));
                }
                let (mut got_repeat, mut got_mix) = (false, false);
                if value_is("repeat", &val)? {
                    got_repeat = true;
                } else if value_is("mix", &val)? {
                    got_mix = true;
                } else {
                    return Err(value_error(&val, NAME));
                }
                if expression.get_remaining_count() > 1 {
                    expression.next();
                    if op != SPACE {
                        return Err(operator_error(op));
                    }
                    val = current_value(expression)?;
                    if val.get_type() != types::CSS_IDENT {
                        return Err(value_error(&val, NAME));
                    }
                    let ok = (!got_repeat && value_is("repeat", &val)?)
                        || (!got_mix && value_is("mix", &val)?);
                    if !ok {
                        return Err(value_error(&val, NAME));
                    }
                }
            }
        }
        types::CSS_IDENT if expression.get_count() == 1 => {
            let id = val.get_ident()?;
            if !CssIdent::is_css_wide(id) && get_allowed_ident(id).is_none() {
                return Err(value_error(&val, NAME));
            }
        }
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}

/// `repeat.equals(val)` / `mix.equals(val)` on an ident value.
fn value_is(name: &str, val: &crate::values::CssValue) -> Result<bool, InvalidParam> {
    Ok(CssIdent::get_ident(name) == *val.get_ident()?)
}
