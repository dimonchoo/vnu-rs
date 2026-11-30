//! Port of `org.w3c.css.properties.css3.CssBorderSpacing`.

use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "border-spacing";

/// `new CssBorderSpacing(ac, expression, check)`: one or two lengths.
pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    let mut i = 0;
    while !expression.end() && i < 2 {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_NUMBER => val.get_checkable_value()?.check_equals_zero(ac, NAME)?,
            types::CSS_LENGTH => val.get_checkable_value()?.check_positiveness(ac, NAME)?,
            types::CSS_IDENT
                if CssIdent::is_css_wide(val.get_ident()?) && expression.get_count() == 1 => {}
            _ => return Err(value_error(&val, NAME)),
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
        i += 1;
    }
    Ok(())
}
