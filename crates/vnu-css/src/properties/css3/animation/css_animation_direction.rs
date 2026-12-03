//! Port of `org.w3c.css.properties.css3.CssAnimationDirection`.

use crate::properties::common::find_ident;
use crate::properties::common::parse_comma_list;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "animation-direction";

pub const ALLOWED_VALUES: &[&str] = &["normal", "reverse", "alternate", "alternate-reverse"];

pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    parse_comma_list(expression, NAME, |val| {
        Ok(val.get_type() == types::CSS_IDENT && get_allowed_ident(val.get_ident()?).is_some())
    })?;
    Ok(())
}
