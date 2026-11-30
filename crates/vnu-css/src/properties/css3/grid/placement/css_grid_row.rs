//! Port of `org.w3c.css.properties.css3.CssGridRow`.

use super::css_grid_row_start::check_grid_line;
use crate::properties::common::{current_value, operator_error, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, types};

pub const NAME: &str = "grid-row";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    parse_grid_lines(ac, expression, check, 0, NAME)
}

/// The shared constructor body of `CssGridRow`, `CssGridColumn` and
/// `CssGridArea`: `<grid-line> [ / <grid-line> ]*`, with at most
/// `max_switch + 1` slashes.
pub fn parse_grid_lines(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
    max_switch: usize,
    caller: &str,
) -> Result<(), InvalidParam> {
    let mut exp = CssExpression::new();
    let mut nb_switch = 0;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() == types::CSS_SWITCH {
            if nb_switch > max_switch {
                return Err(value_error(&val, caller));
            }
            check_grid_line(ac, &mut exp, check, caller)?;
            exp = CssExpression::new();
            nb_switch += 1;
        } else {
            exp.add_value(val);
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    check_grid_line(ac, &mut exp, check, caller)
}
