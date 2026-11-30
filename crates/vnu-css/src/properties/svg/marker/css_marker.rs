//! Port of `org.w3c.css.properties.svg.CssMarker`.

use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

/// Java's `CssMarker` extends `css.CssMarkerStart`, so its
/// `getPropertyName()` is "marker-start"; kept as is.
pub const NAME: &str = "marker-start";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    check_marker_value(ac, expression, check, NAME)
}

/// `checkMarkerValue(property, ac, expression, check)`: a URL, a CSS-wide
/// keyword or `none`.
pub fn check_marker_value(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
    caller: &str,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    match val.get_type() {
        types::CSS_URL => {}
        types::CSS_IDENT
            if {
                let id = val.get_ident()?;
                CssIdent::is_css_wide(id) || *id == CssIdent::get_ident("none")
            } => {}
        _ => return Err(value_error(&val, caller)),
    }
    expression.next();
    Ok(())
}
