//! Port of `org.w3c.css.properties.css3.CssOutlineColor`.

use crate::properties::common::current_value;
use crate::properties::common::{parse_color, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "outline-color";

/// `getMatchingIdent(ident)`: only `invert`.
pub fn get_matching_ident(ident: &CssIdent) -> Option<CssIdent> {
    (CssIdent::get_ident("invert") == *ident).then(|| ident.clone())
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    match val.get_type() {
        types::CSS_COLOR => {}
        types::CSS_HASH_IDENT => {
            // TODO(batch ac): Java runs `CssColor.setShortRGBColor` on the hash;
            // its validation lives in the `values` color stubs.
            val.get_hash_ident()?;
        }
        types::CSS_IDENT | types::CSS_FUNCTION => {
            if val.get_type() == types::CSS_IDENT {
                let id = val.get_ident()?;
                if CssIdent::get_ident("invert") == *id || CssIdent::is_css_wide(id) {
                    expression.next();
                    return Ok(());
                }
            }
            // `CssColor` calls next().
            return parse_color(ac, expression, check, NAME);
        }
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}
