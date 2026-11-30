//! Port of `org.w3c.css.properties.css3.CssTextSizeAdjust`.

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "text-size-adjust";

pub const ALLOWED_VALUES: &[&str] = &["auto", "none"];

/// `CssTextSizeAdjust.getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

/// Java never calls `expression.next()` here, so neither does this.
pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let val = current_value(expression)?;
    match val.get_type() {
        types::CSS_IDENT => {
            let id = val.get_ident()?;
            if !CssIdent::is_css_wide(id) && get_allowed_ident(id).is_none() {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
        }
        types::CSS_NUMBER => val.get_checkable_value()?.check_equals_zero(ac, NAME)?,
        types::CSS_PERCENTAGE => {}
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
    }
    Ok(())
}
