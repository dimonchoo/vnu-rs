//! Port of `org.w3c.css.properties.css3.CssVoiceStress`.

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "voice-stress";

pub const ALLOWED_VALUES: &[&str] = &["normal", "strong", "moderate", "none", "reduced"];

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
    if val.get_type() != types::CSS_IDENT {
        return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
    }
    let id = val.get_ident()?;
    if !CssIdent::is_css_wide(id) && get_allowed_ident(id).is_none() {
        return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
    }
    expression.next();
    Ok(())
}
