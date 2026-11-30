//! Port of `org.w3c.css.properties.css3.CssTop`.

use crate::properties::common::current_value;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, CssValue, types};

pub const NAME: &str = "top";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    parse_top(ac, expression, check, NAME)?;
    Ok(())
}

/// `CssTop.parseTop(ac, expression, check, caller)`, shared by `top`,
/// `right`, `bottom` and `left`.
pub fn parse_top(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
    caller: &str,
) -> Result<CssValue, InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let val = current_value(expression)?;
    match val.get_type() {
        types::CSS_NUMBER | types::CSS_LENGTH | types::CSS_PERCENTAGE => {
            if val.get_type() == types::CSS_NUMBER {
                val.get_checkable_value()?.check_equals_zero(ac, caller)?;
            }
            expression.next();
            return Ok(val);
        }
        types::CSS_IDENT => {
            let id = val.get_ident()?;
            if CssIdent::is_css_wide(id) || CssIdent::get_ident("auto") == *id {
                expression.next();
                return Ok(val);
            }
        }
        _ => {}
    }
    Err(InvalidParam::new("value", &[&val.to_string(), caller]))
}
