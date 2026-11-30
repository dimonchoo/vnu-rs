//! Port of `org.w3c.css.properties.css3.CssContentVisibility`.

use crate::properties::common::find_ident;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, ValueError, types};

pub const NAME: &str = "content-visibility";

pub const ALLOWED_VALUES: &[&str] = &["visible", "auto", "hidden"];

/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<CssIdent> {
    find_ident(ident, ALLOWED_VALUES).map(CssIdent::get_ident)
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let val = expression
        .get_value()
        .cloned()
        .ok_or_else(|| ValueError::npe_get_type("val"))?;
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
