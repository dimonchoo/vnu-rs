//! Port of `org.w3c.css.properties.css3.CssVerticalAlign`.

use super::{css_alignment_baseline, css_baseline_shift};
use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, operator::SPACE, types};

pub const NAME: &str = "vertical-align";

pub const ALLOWED_VALUES: &[&str] = &["first", "last"];

pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 3 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut got_shift = false;
    let mut got_alignment = false;
    let mut got_baseline_source = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_NUMBER | types::CSS_LENGTH | types::CSS_PERCENTAGE => {
                if val.get_type() == types::CSS_NUMBER {
                    val.get_checkable_value()?.check_equals_zero(ac, NAME)?;
                }
                if got_shift {
                    return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
                }
                got_shift = true;
            }
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if CssIdent::is_css_wide(id) {
                    if expression.get_count() > 1 {
                        return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
                    }
                } else if !got_baseline_source && get_allowed_ident(id).is_some() {
                    got_baseline_source = true;
                } else if !got_shift && css_baseline_shift::get_allowed_ident(id).is_some() {
                    got_shift = true;
                } else if !got_alignment && css_alignment_baseline::get_allowed_ident(id).is_some()
                {
                    got_alignment = true;
                } else {
                    return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
                }
            }
            _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
        }
        if op != SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
        expression.next();
    }
    Ok(())
}
