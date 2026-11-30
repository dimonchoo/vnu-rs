//! Port of `org.w3c.css.properties.css3.CssColumnCount`.

use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, ValueError, types};

pub const NAME: &str = "column-count";

pub fn parse(
    ac: &mut ApplContext,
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
    match val.get_type() {
        types::CSS_NUMBER => {
            let num = val.get_checkable_value()?;
            num.check_integer(ac, NAME)?;
            num.check_strict_positiveness(ac, NAME)?;
        }
        types::CSS_IDENT
            if {
                let ident = val.get_ident()?;
                CssIdent::get_ident("auto") == *ident || CssIdent::is_css_wide(ident)
            } => {}
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
    }
    expression.next();
    Ok(())
}
