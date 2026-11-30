//! Port of `org.w3c.css.properties.css3.CssGap`.

use super::css_row_gap::parse_row_gap;
use crate::properties::common::{is_css_wide_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;
use crate::values::operator::SPACE;

pub const NAME: &str = "gap";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    let op = expression.get_operator();
    let val = parse_row_gap(ac, expression, NAME)?;
    if !expression.end() {
        if op != SPACE {
            return Err(operator_error(op));
        }
        if is_css_wide_value(&val)? {
            return Err(value_error(&val, NAME));
        }
        let val = parse_row_gap(ac, expression, NAME)?;
        if is_css_wide_value(&val)? {
            return Err(value_error(&val, NAME));
        }
    }
    Ok(())
}
