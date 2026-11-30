//! Port of `org.w3c.css.properties.css3.CssVoiceRange`: the same checks as
//! `CssVoicePitch`.

use super::css_voice_pitch;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent};

pub const NAME: &str = "voice-range";

pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    css_voice_pitch::get_allowed_ident(ident)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    css_voice_pitch::parse_pitch(ac, expression, check, NAME)
}
