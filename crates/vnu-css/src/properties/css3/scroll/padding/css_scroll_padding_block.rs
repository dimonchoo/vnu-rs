//! Port of `org.w3c.css.properties.css3.CssScrollPaddingBlock`.

use crate::properties::common::{current_value, value_is_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, operator, types};

pub const NAME: &str = "scroll-padding-block";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    parse_start_end(ac, expression, check, NAME)
}

/// The constructor of `CssScrollPaddingBlock`, which
/// `CssScrollPaddingInline` repeats with its own name.
pub(super) fn parse_start_end(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
    name: &str,
) -> Result<(), InvalidParam> {
    let val = current_value(expression)?;
    let op = expression.get_operator();
    if check && expression.get_count() > 2 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    match val.get_type() {
        types::CSS_NUMBER | types::CSS_LENGTH | types::CSS_PERCENTAGE => {
            if val.get_type() == types::CSS_NUMBER {
                val.get_checkable_value()?.check_equals_zero(ac, name)?;
            }
            val.get_checkable_value()?.check_positiveness(ac, name)?;
        }
        types::CSS_IDENT if CssIdent::is_css_wide(val.get_ident()?) => {
            if expression.get_count() > 1 {
                return Err(InvalidParam::new("value", &[&val.to_string(), name]));
            }
        }
        types::CSS_IDENT if CssIdent::get_ident("auto") == *val.get_ident()? => {}
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), name])),
    }
    expression.next();
    if !expression.end() {
        if op != operator::SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
        let val = current_value(expression)?;
        match val.get_type() {
            types::CSS_NUMBER | types::CSS_LENGTH | types::CSS_PERCENTAGE => {
                if val.get_type() == types::CSS_NUMBER {
                    val.get_checkable_value()?.check_equals_zero(ac, name)?;
                }
                val.get_checkable_value()?.check_positiveness(ac, name)?;
            }
            types::CSS_IDENT if value_is_ident(&val, "auto") => {}
            _ => return Err(InvalidParam::new("value", &[&val.to_string(), name])),
        }
        expression.next();
    }
    Ok(())
}
