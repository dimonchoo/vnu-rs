//! Port of `org.w3c.css.properties.css3.CssScrollMarginBlock`.

use crate::properties::common::{current_value, value_is_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, operator, types};

pub const NAME: &str = "scroll-margin-block";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    parse_start_end(ac, expression, check, NAME)
}

/// The constructor of `CssScrollMarginBlock`, which `CssScrollMarginInline`
/// repeats with its own name.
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
        types::CSS_NUMBER => val.get_checkable_value()?.check_equals_zero(ac, name)?,
        types::CSS_LENGTH => {}
        types::CSS_IDENT if value_is_ident(&val, "inherit") => {
            if expression.get_count() > 1 {
                return Err(InvalidParam::new("value", &[&val.to_string(), name]));
            }
        }
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), name])),
    }
    expression.next();
    if !expression.end() {
        if op != operator::SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
        let val = current_value(expression)?;
        match val.get_type() {
            types::CSS_NUMBER => val.get_checkable_value()?.check_equals_zero(ac, name)?,
            types::CSS_LENGTH => {}
            _ => return Err(InvalidParam::new("value", &[&val.to_string(), name])),
        }
        expression.next();
    }
    Ok(())
}
