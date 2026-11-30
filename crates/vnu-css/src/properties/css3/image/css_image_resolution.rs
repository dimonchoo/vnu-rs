//! Port of `org.w3c.css.properties.css3.CssImageResolution`.
//!
//! Java quirk kept: while `snap` is unset, any unknown ident is taken as
//! `snap` (so `300dpi foo` is valid, `foo` alone is "few-value").

use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "image-resolution";

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 3 {
        return Err(unrecognize());
    }
    let (mut snap, mut from, mut res, mut inherit) = (false, false, false, false);
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_RESOLUTION => {
                if res {
                    return Err(value_error(&val, NAME));
                }
                res = true;
            }
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if CssIdent::get_ident("inherit") == *id {
                    if expression.get_count() != 1 {
                        return Err(value_error(&"inherit", NAME));
                    }
                    inherit = true;
                } else if !from && CssIdent::get_ident("from-image") == *id {
                    from = true;
                } else if !snap {
                    if CssIdent::get_ident("snap") == *id
                        && (from || res)
                        && expression.get_remaining_count() > 1
                    {
                        return Err(value_error(&val, NAME));
                    }
                    snap = true;
                } else {
                    return Err(value_error(&val, NAME));
                }
            }
            _ => return Err(value_error(&val, NAME)),
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    if !inherit && snap && !res && !from {
        return Err(InvalidParam::new("few-value", &[NAME]));
    }
    Ok(())
}
