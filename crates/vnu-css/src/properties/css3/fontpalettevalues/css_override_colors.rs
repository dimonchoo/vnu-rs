//! Port of `org.w3c.css.properties.css3.fontpalettevalues.CssOverrideColors`.

use crate::properties::common::{current_value, operator_error, value_error};
use crate::properties::css3::color::css_color;
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::{COMMA, SPACE};
use crate::values::{CssExpression, types};

/// Java extends `CssBasePalette` and keeps its property name.
pub const NAME: &str = "base-palette";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    while !expression.end() {
        let val = current_value(expression)?;
        let mut op = expression.get_operator();
        if val.get_type() != types::CSS_NUMBER {
            return Err(value_error(&val, NAME));
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
        let mut exp = CssExpression::new();
        while !expression.end() && op != COMMA {
            let val = current_value(expression)?;
            op = expression.get_operator();
            exp.add_value(val);
            exp.set_operator(op);
            expression.next();
        }
        css_color::parse(ac, &mut exp, check)?;
    }
    Ok(())
}
