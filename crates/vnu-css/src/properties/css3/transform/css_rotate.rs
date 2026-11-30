//! Port of `org.w3c.css.properties.css3.CssRotate`.

use crate::properties::common::{current_value, find_ident, java_list_string};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, operator, types};

pub const NAME: &str = "rotate";

/// `CssRotate.allowedValues`.
pub const ALLOWED_VALUES: &[&str] = &["x", "y", "z"];

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 4 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut v = Vec::new();
    let mut nb_number = 0;
    let mut got_ident = false;
    let mut got_angle = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        let bad = || InvalidParam::new("value", &[&val.to_string(), NAME]);
        match val.get_type() {
            types::CSS_NUMBER => {
                if got_ident || nb_number == 3 {
                    return Err(bad());
                }
                nb_number += 1;
            }
            types::CSS_ANGLE => {
                if got_angle || nb_number == 1 || nb_number == 2 {
                    return Err(bad());
                }
                got_angle = true;
            }
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if CssIdent::get_ident("none") == *id || CssIdent::is_css_wide(id) {
                    if expression.get_count() > 1 {
                        return Err(bad());
                    }
                } else if !got_ident && nb_number == 0 && find_ident(id, ALLOWED_VALUES).is_some() {
                    got_ident = true;
                } else {
                    return Err(bad());
                }
            }
            _ => return Err(bad()),
        }
        v.push(val.clone());
        if op != operator::SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
        expression.next();
    }
    if (nb_number > 0 && nb_number != 3) || ((got_ident || nb_number != 0) && !got_angle) {
        return Err(InvalidParam::new("value", &[&java_list_string(&v), NAME]));
    }
    Ok(())
}
