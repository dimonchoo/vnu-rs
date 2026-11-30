//! Port of `org.w3c.css.properties.css3.CssBorderInlineStyle`.

use crate::properties::common::value_is_ident;
use crate::properties::common::{operator_error, unrecognize};
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;
use crate::values::operator::SPACE;

pub const NAME: &str = "border-inline-style";

/// `new CssBorderInlineStyle(ac, expression, check)`: one or two values; `inherit`
/// may not be one of two.
pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    let op = expression.get_operator();
    let first = crate::properties::css3::border::css_border_style::parse_border_side_style(
        ac, expression, false, NAME,
    )?;
    if op != SPACE {
        return Err(operator_error(op));
    }
    if !expression.end() {
        let second = crate::properties::css3::border::css_border_style::parse_border_side_style(
            ac, expression, false, NAME,
        )?;
        if value_is_ident(&first, "inherit") || value_is_ident(&second, "inherit") {
            return Err(InvalidParam::new("value", &["inherit", NAME]));
        }
    }
    Ok(())
}
