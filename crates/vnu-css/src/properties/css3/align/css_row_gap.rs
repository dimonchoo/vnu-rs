//! Port of `org.w3c.css.properties.css3.CssRowGap`.

use crate::properties::common::unrecognize;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, CssValue, ValueError, types};

pub const NAME: &str = "row-gap";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    parse_row_gap(ac, expression, NAME)?;
    Ok(())
}

/// `parseRowGap(ac, expression, caller)`.
pub fn parse_row_gap(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<CssValue, InvalidParam> {
    let val = expression
        .get_value()
        .cloned()
        .ok_or_else(|| ValueError::npe_get_type("val"))?;
    match val.get_type() {
        types::CSS_NUMBER => val.get_checkable_value()?.check_equals_zero(ac, caller)?,
        types::CSS_PERCENTAGE | types::CSS_LENGTH => {
            val.get_checkable_value()?.check_positiveness(ac, caller)?
        }
        types::CSS_IDENT
            if {
                let id = val.get_ident()?;
                CssIdent::get_ident("normal") == *id || CssIdent::is_css_wide(id)
            } => {}
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), caller])),
    }
    expression.next();
    Ok(val)
}
