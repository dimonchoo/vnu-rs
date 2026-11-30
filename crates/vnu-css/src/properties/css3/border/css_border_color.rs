//! Port of `org.w3c.css.properties.css3.CssBorderColor`.

use crate::properties::common::{
    current_value, operator_error, parse_color, unrecognize, value_error,
};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, CssValue, types};

pub const NAME: &str = "border-color";

/// `new CssBorderColor(ac, expression, check)`: one to four colors.
pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 4 {
        return Err(unrecognize());
    }
    let mut res = 0;
    let mut css_wide: Option<CssValue> = None;
    while res < 4 && !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() == types::CSS_IDENT && CssIdent::is_css_wide(val.get_ident()?) {
            css_wide = Some(val);
        } else {
            let mut ex = CssExpression::new();
            ex.add_value(val.clone());
            parse_color(ac, &mut ex, check, NAME)?;
        }
        res += 1;
        expression.next();
        if op != SPACE {
            return Err(operator_error(op));
        }
    }
    if res > 1
        && let Some(wide) = &css_wide
    {
        return Err(value_error(wide, NAME));
    }
    if res == 0 {
        return Err(unrecognize());
    }
    Ok(())
}

/// `parseBorderSideColor(ac, expression, check, caller)`: the
/// `border-*-color` longhands.
pub fn parse_border_side_color(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
    caller: &str,
) -> Result<CssValue, InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    if !(val.get_type() == types::CSS_IDENT && CssIdent::is_css_wide(val.get_ident()?)) {
        parse_color(ac, expression, check, caller)?;
    }
    expression.next();
    Ok(val)
}
