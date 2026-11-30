//! Port of `org.w3c.css.properties.css3.CssScrollMargin`.

use crate::properties::common::{current_value, value_is_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, operator, types};

pub const NAME: &str = "scroll-margin";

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
            types::CSS_NUMBER => val.get_checkable_value()?.check_equals_zero(ac, NAME)?,
            types::CSS_LENGTH => {}
            types::CSS_IDENT if value_is_ident(&val, "inherit") => {
                if expression.get_count() > 1 {
                    return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
                }
            }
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
