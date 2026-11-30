//! Port of `org.w3c.css.properties.css3.CssVoicePitch`.

use crate::properties::common::{current_value, find_ident, null_pointer};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, CssValue, operator::SPACE, types};

pub const NAME: &str = "voice-pitch";

pub const ALLOWED_VALUES: &[&str] = &["x-low", "low", "medium", "high", "x-high"];

pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    parse_pitch(ac, expression, check, NAME)
}

/// The constructor of `CssVoicePitch`, which `CssVoiceRange` repeats with
/// its own name.
pub fn parse_pitch(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
    property: &str,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut num_val: Option<CssValue> = None;
    let mut got_ident = false;
    // `identVal == absolute`: an identity test on the interned ident, so
    // only a plain lowercase `absolute` counts.
    let mut is_absolute = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_FREQUENCY | types::CSS_SEMITONE | types::CSS_PERCENTAGE => {
                if num_val.is_some() {
                    return Err(InvalidParam::new("value", &[&val.to_string(), property]));
                }
                num_val = Some(val);
            }
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if CssIdent::is_css_wide(id) {
                    if expression.get_count() > 1 {
                        return Err(InvalidParam::new("value", &["inherit", property]));
                    }
                } else if !got_ident && CssIdent::get_ident("absolute") == *id {
                    got_ident = true;
                    is_absolute = matches!(&val, CssValue::Ident(i) if i.to_string() == "absolute");
                } else if !got_ident && get_allowed_ident(id).is_some() {
                    got_ident = true;
                } else {
                    return Err(InvalidParam::new("value", &[&val.to_string(), property]));
                }
            }
            _ => return Err(InvalidParam::new("value", &[&val.to_string(), property])),
        }
        if op != SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
        expression.next();
    }
    if expression.get_count() > 1 && is_absolute {
        // `warnPositiveness` only warns.
        if num_val.ok_or_else(null_pointer)?.get_type() != types::CSS_FREQUENCY {
            return Err(InvalidParam::new(
                "value",
                &[&expression.to_string_from_start(), property],
            ));
        }
    }
    Ok(())
}
