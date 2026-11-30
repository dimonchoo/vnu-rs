//! Port of `org.w3c.css.properties.css3.CssCaret`.

use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam, catch_invalid};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, CssValue, types};

pub const NAME: &str = "caret";

/// `getMatchingIdent(ident)`: `auto`.
pub fn is_matching_ident(ident: &CssIdent) -> bool {
    CssIdent::get_ident("auto") == *ident
}

/// `new CssCaret(ac, expression, check)`: `<caret-color> || <caret-shape>`.
pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let mut got_color = false;
    let mut got_shape = false;
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        let mut matched = false;
        if val.get_type() == types::CSS_IDENT {
            let ident = val.get_ident()?;
            if CssIdent::is_css_wide(ident) {
                if expression.get_count() > 1 {
                    return Err(unrecognize());
                }
                matched = true;
            } else if is_matching_ident(ident) {
                matched = true;
            } else if super::css_caret_shape::get_matching_ident(ident).is_some() {
                if got_shape {
                    return Err(value_error(&val, NAME));
                }
                got_shape = true;
                matched = true;
            }
        }
        if !matched {
            // Java's try/catch turns every InvalidParamException into a
            // "value" error for the current value.
            catch_invalid(parse_color(ac, check, &val, &mut got_color), |_| {
                Err(value_error(&val, NAME))
            })?;
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    Ok(())
}

/// The body of the `try` block in the `default` branch.
fn parse_color(
    ac: &mut ApplContext,
    check: bool,
    val: &CssValue,
    got_color: &mut bool,
) -> Result<(), InvalidParam> {
    let mut nex = CssExpression::new();
    nex.add_value(val.clone());
    crate::properties::css3::color::css_color::parse(ac, &mut nex, check)?;
    if *got_color {
        return Err(value_error(val, NAME));
    }
    *got_color = true;
    Ok(())
}
