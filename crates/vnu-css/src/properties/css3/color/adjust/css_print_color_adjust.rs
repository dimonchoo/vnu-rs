//! Port of `org.w3c.css.properties.css3.CssPrintColorAdjust`.

use crate::properties::common::current_value;
use crate::properties::common::find_ident;
use crate::properties::common::{unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

// helper ported early by batch ab
/// `getMatchingIdent(ident)`.
pub fn get_matching_ident(ident: &CssIdent) -> Option<CssIdent> {
    find_ident(ident, &["economy", "exact"]).map(CssIdent::get_ident)
}

pub const NAME: &str = "print-color-adjust";
/// Java extends `css.CssColorAdjust`, so `getPropertyName()` in its errors is
/// `color-adjust`.
const CALLER: &str = "color-adjust";

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let val = current_value(expression)?;
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    if val.get_type() != types::CSS_IDENT {
        return Err(value_error(&val, CALLER));
    }
    let ident = val.get_ident()?;
    if !CssIdent::is_css_wide(ident) && get_matching_ident(ident).is_none() {
        return Err(value_error(&val, CALLER));
    }
    expression.next();
    Ok(())
}
