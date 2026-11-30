//! Port of `org.w3c.css.properties.css3.CssVoiceRate`.

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, operator::SPACE, types};

pub const NAME: &str = "voice-rate";

pub const ALLOWED_VALUES: &[&str] = &["normal", "x-slow", "slow", "medium", "fast", "x-fast"];

pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut got_pct = false;
    let mut got_ident = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_PERCENTAGE => {
                val.get_checkable_value()?.check_positiveness(ac, NAME)?;
                if got_pct {
                    return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
                }
                got_pct = true;
            }
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if CssIdent::is_css_wide(id) {
                    if expression.get_count() > 1 {
                        return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
                    }
                    got_ident = true;
                } else if !got_ident && get_allowed_ident(id).is_some() {
                    got_ident = true;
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
