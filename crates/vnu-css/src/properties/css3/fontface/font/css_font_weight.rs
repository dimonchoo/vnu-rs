//! Port of `org.w3c.css.properties.css3.fontface.CssFontWeight`.

use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::properties::css3::font::css_font_weight::get_allowed_absolute_value;
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "font-weight";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    let mut count = 0;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_NUMBER => {
                if val.get_raw_type() == types::CSS_NUMBER {
                    let num = val.get_number()?;
                    num.check_greater_equal_than(ac, 1.0)?;
                    num.check_lower_equal_than(ac, 1000.0)?;
                } else {
                    val.get_checkable_value()?
                        .check_strict_positiveness(ac, NAME)?;
                }
            }
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if *id == CssIdent::get_ident("auto") {
                    if expression.get_count() > 1 {
                        return Err(unrecognize());
                    }
                } else if get_allowed_absolute_value(id).is_none() {
                    return Err(value_error(&val, NAME));
                }
            }
            _ => return Err(value_error(&val, NAME)),
        }
        count += 1;
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    if count == 0 {
        return Err(InvalidParam::new("few-value", &[NAME]));
    }
    Ok(())
}
