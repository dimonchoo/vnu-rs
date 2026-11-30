//! Port of `org.w3c.css.properties.css3.CssAnimationName`.

use crate::properties::common::parse_comma_list;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "animation-name";

/// `getAllowedIdent(ac, ident)`: any identifier is a name.
pub fn get_allowed_ident(_ac: &ApplContext, ident: &CssIdent) -> Option<CssIdent> {
    Some(ident.clone())
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    parse_comma_list(expression, NAME, |val| {
        Ok(val.get_type() == types::CSS_IDENT && get_allowed_ident(ac, val.get_ident()?).is_some())
    })?;
    Ok(())
}
