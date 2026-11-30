//! Port of `org.w3c.css.properties.css3.CssScrollPadding`.

use crate::properties::common::{current_value, value_is_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, CssValue, operator, types};

pub const NAME: &str = "scroll-padding";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 4 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut i = 0;
    while i < 4 && !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_NUMBER | types::CSS_LENGTH | types::CSS_PERCENTAGE => {
                if val.get_type() == types::CSS_NUMBER {
                    val.get_checkable_value()?.check_equals_zero(ac, NAME)?;
                }
                val.get_checkable_value()?.check_positiveness(ac, NAME)?;
            }
            types::CSS_IDENT if CssIdent::is_css_wide(val.get_ident()?) => {
                if expression.get_count() > 1 {
                    return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
                }
            }
            types::CSS_IDENT if CssIdent::get_ident("auto") == *val.get_ident()? => {}
            _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
        }
        if op != operator::SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
        expression.next();
        i += 1;
    }
    Ok(())
}

/// `CssScrollPadding.checkPaddingValue(ac, expression, caller)`.
pub fn check_padding_value(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<CssValue, InvalidParam> {
    let val = current_value(expression)?;
    match val.get_type() {
        types::CSS_NUMBER | types::CSS_LENGTH | types::CSS_PERCENTAGE => {
            if val.get_type() == types::CSS_NUMBER {
                val.get_checkable_value()?.check_equals_zero(ac, caller)?;
            }
            val.get_checkable_value()?.check_positiveness(ac, caller)?;
        }
        types::CSS_IDENT
            if CssIdent::is_css_wide(val.get_ident()?) || value_is_ident(&val, "auto") => {}
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), caller])),
    }
    expression.next();
    Ok(val)
}
