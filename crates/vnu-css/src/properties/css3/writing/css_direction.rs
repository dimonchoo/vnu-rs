//! Port of `org.w3c.css.properties.css3.CssDirection`.

use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, ValueError, types};

pub const NAME: &str = "direction";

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
    let ok = val.get_type() == types::CSS_IDENT && {
        let id = val.get_ident()?;
        CssIdent::is_css_wide(id)
            || CssIdent::get_ident("ltr") == *id
            || CssIdent::get_ident("rtl") == *id
    };
    if !ok {
        return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
    }
    expression.next();
    Ok(())
}
