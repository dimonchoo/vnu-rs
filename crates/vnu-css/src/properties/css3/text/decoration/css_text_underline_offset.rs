//! Port of `org.w3c.css.properties.css3.CssTextUnderlineOffset`.

use crate::properties::common::current_value;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "text-underline-offset";

/// `CssTextUnderlineOffset.getAllowedValue(ident)`: `auto`.
pub fn get_allowed_value(ident: &CssIdent) -> Option<&'static str> {
    (CssIdent::get_ident("auto") == *ident).then_some("auto")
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
    let ok = match val.get_type() {
        types::CSS_NUMBER => {
            val.get_length()?;
            true
        }
        types::CSS_LENGTH | types::CSS_PERCENTAGE => true,
        types::CSS_IDENT => {
            let id = val.get_ident()?;
            CssIdent::is_css_wide(id) || get_allowed_value(id).is_some()
        }
        _ => false,
    };
    if !ok {
        return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
    }
    expression.next();
    Ok(())
}
