//! Port of `org.w3c.css.properties.css3.CssVoiceBalance`.

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "voice-balance";

pub const ALLOWED_VALUES: &[&str] = &["left", "center", "right", "leftwards", "rightwards"];

pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let val = current_value(expression)?;
    match val.get_type() {
        // Java only warns outside -100..100.
        types::CSS_NUMBER => {
            val.get_number()?;
        }
        types::CSS_IDENT
            if {
                let id = val.get_ident()?;
                CssIdent::is_css_wide(id) || get_allowed_ident(id).is_some()
            } => {}
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
    }
    expression.next();
    Ok(())
}
