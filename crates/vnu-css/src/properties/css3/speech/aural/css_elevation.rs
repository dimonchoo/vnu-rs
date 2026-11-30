//! Port of `org.w3c.css.properties.css3.CssElevation`.

use crate::properties::common::find_ident;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, ValueError, types};

pub const NAME: &str = "elevation";

pub const ALLOWED_VALUES: &[&str] = &["below", "level", "above", "higher", "lower"];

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
    match val.get_type() {
        types::CSS_NUMBER | types::CSS_ANGLE => {
            let raw = val.get_raw_type();
            if raw == types::CSS_ANGLE || raw == types::CSS_NUMBER {
                let v = val.get_angle()?.get_degree();
                if v > 90.0 && v < 270.0 {
                    return Err(InvalidParam::new("elevation.range", &[]));
                }
            }
        }
        types::CSS_IDENT
            if CssIdent::is_css_wide(val.get_ident()?)
                || get_allowed_ident(val.get_ident()?).is_some() => {}
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
    }
    expression.next();
    Ok(())
}
