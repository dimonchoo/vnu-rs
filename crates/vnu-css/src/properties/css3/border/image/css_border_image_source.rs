//! Port of `org.w3c.css.properties.css3.CssBorderImageSource`.

use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "border-image-source";

/// `isMatchingIdent(ident)`: `none`.
pub fn is_matching_ident(ident: &CssIdent) -> bool {
    CssIdent::get_ident("none") == *ident
}

/// `new CssBorderImageSource(ac, expression, check)`.
pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    match val.get_type() {
        types::CSS_URL | types::CSS_IMAGE => {}
        types::CSS_IDENT
            if CssIdent::is_css_wide(val.get_ident()?) || is_matching_ident(val.get_ident()?) => {}
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}
