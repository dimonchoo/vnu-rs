//! Port of `org.w3c.css.properties.css3.CssColumnSpan`.

use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, ValueError, types};

pub const NAME: &str = "column-span";

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let val = expression
        .get_value()
        .cloned()
        .ok_or_else(|| ValueError::npe_get_type("val"))?;
    if check && expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let ok = val.get_type() == types::CSS_IDENT && {
        let ident = val.get_ident()?;
        CssIdent::get_ident("all") == *ident
            || CssIdent::get_ident("none") == *ident
            || CssIdent::is_css_wide(ident)
    };
    if !ok {
        return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
    }
    // Java does not call `expression.next()` here.
    Ok(())
}
