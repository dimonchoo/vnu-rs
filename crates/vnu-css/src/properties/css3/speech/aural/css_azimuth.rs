//! Port of `org.w3c.css.properties.css3.CssAzimuth` (deprecated).

use crate::properties::common::unrecognize;
use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, CssValue, types};

pub const NAME: &str = "azimuth";

pub const AZ_VALUES: &[&str] = &[
    "left-side",
    "far-left",
    "left",
    "center-left",
    "center",
    "center-right",
    "right",
    "far-right",
    "right-side",
];

/// `singleValues`: `inherit` (not the other CSS-wide keywords) and the
/// relative directions.
pub const SINGLE_VALUES: &[&str] = &["inherit", "leftwards", "rightwards"];

fn check_ident(ident: &CssIdent) -> bool {
    find_ident(ident, AZ_VALUES).is_some()
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    match val.get_type() {
        types::CSS_NUMBER | types::CSS_ANGLE => {
            if check && expression.get_count() > 1 {
                return Err(unrecognize());
            }
            // `getAngle()`: a number must be zero.
            if let CssValue::Number(n) = &val {
                n.get_angle()?;
            }
            expression.next();
        }
        types::CSS_IDENT => {
            let count = expression.get_count();
            let ident = val.get_ident()?;
            let op = expression.get_operator();
            if find_ident(ident, SINGLE_VALUES).is_some() {
                if count > 1 && check {
                    return Err(unrecognize());
                }
                expression.next();
                return Ok(());
            }
            let behind = CssIdent::get_ident("behind");
            let mut is_behind = false;
            if *ident == behind {
                is_behind = true;
            } else if !check_ident(ident) {
                return Err(unrecognize());
            }
            expression.next();
            if expression.get_count() > 1 {
                let val = current_value(expression)?;
                if val.get_type() != types::CSS_IDENT {
                    return Err(InvalidParam::new("value", &[&val.to_string()]));
                }
                let ident = val.get_ident()?;
                if op != SPACE {
                    return Err(InvalidParam::new("operator", &[&val.to_string(), NAME]));
                }
                if *ident == behind {
                    if is_behind {
                        return Err(unrecognize());
                    }
                    expression.next();
                } else if check_ident(ident) {
                    if !is_behind {
                        return Err(unrecognize());
                    }
                } else {
                    return Err(unrecognize());
                }
                expression.next();
            }
        }
        _ => return Err(InvalidParam::new("value", &[&val.to_string()])),
    }
    Ok(())
}
