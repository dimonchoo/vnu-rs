//! Helpers shared by the property ports. The value-level helpers live in
//! [`crate::values`] and are re-exported here so property code has one
//! place to import from.

use crate::util::{ApplContext, InvalidParam, catch_invalid};
use crate::values::operator::COMMA;
use crate::values::{CssExpression, CssIdent, CssLayerList, CssValue, types};

pub use crate::values::{
    current_value, empty_list_get, find_ident, null_pointer, operator_error, unrecognize,
    value_error, value_is_ident,
};

/// The loop of the comma-separated list properties (`animation-direction`,
/// `background-clip`, ...): each item is a CSS-wide keyword, which must
/// then be the only item, or a value that `item` accepts (`Ok(false)` is
/// a `value` error). Returns the single value or a `CssLayerList`.
pub fn parse_comma_list(
    expression: &mut CssExpression,
    property: &str,
    mut item: impl FnMut(&CssValue) -> Result<bool, InvalidParam>,
) -> Result<CssValue, InvalidParam> {
    let mut values = Vec::new();
    let mut single = None;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() == types::CSS_IDENT && CssIdent::is_css_wide(val.get_ident()?) {
            single = Some(val.to_string());
        } else if !item(&val)? {
            return Err(value_error(&val, property));
        }
        values.push(val);
        expression.next();
        if !expression.end() && op != COMMA {
            return Err(operator_error(op));
        }
    }
    if let Some(s) = single
        && values.len() > 1
    {
        return Err(value_error(&s, property));
    }
    if values.len() == 1 {
        return Ok(values.remove(0));
    }
    Ok(CssLayerList::with_values(values).into())
}

/// `try { new CssColor(ac, expression, check) } catch
/// (InvalidParamException e) { throw value error }`, the error naming
/// the current value. Runtime exceptions pass through.
pub fn parse_color(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
    property: &str,
) -> Result<(), InvalidParam> {
    let result = crate::properties::css3::color::css_color::parse(ac, expression, check);
    catch_invalid(result, |_| {
        Err(value_error(&current_value(expression)?, property))
    })
}

/// `val.getType() == CSS_IDENT && CssIdent.isCssWide(val.getIdent())`;
/// a failing `getIdent()` is an error, not `false`.
pub fn is_css_wide_value(val: &CssValue) -> Result<bool, InvalidParam> {
    Ok(val.get_type() == types::CSS_IDENT && CssIdent::is_css_wide(val.get_ident()?))
}

/// `val.getType() == CSS_IDENT && ident.equals(val.getIdent())`; unlike
/// `values::is_ident`, a failing `getIdent()` is an error, not `false`.
pub fn try_is_ident(val: &CssValue, name: &str) -> Result<bool, InvalidParam> {
    Ok(val.get_type() == types::CSS_IDENT && CssIdent::get_ident(name) == *val.get_ident()?)
}

/// `ArrayList<CssValue>.toString()`: `[a, b]`.
pub fn java_list_string(values: &[CssValue]) -> String {
    let parts: Vec<String> = values.iter().map(|v| v.to_string()).collect();
    format!("[{}]", parts.join(", "))
}

/// `AtRuleViewport.checkViewportLenght(v, caller, ac)`.
pub fn check_viewport_length(
    ac: &ApplContext,
    v: &CssValue,
    caller: &str,
) -> Result<(), InvalidParam> {
    match v.get_type() {
        types::CSS_NUMBER => v.get_checkable_value()?.check_equals_zero(ac, caller),
        types::CSS_LENGTH | types::CSS_PERCENTAGE => {
            v.get_checkable_value()?.check_positiveness(ac, caller)
        }
        types::CSS_IDENT if value_is_ident(v, "auto") => Ok(()),
        _ => Err(value_error(v, caller)),
    }
}

/// `AtRuleViewport.checkViewportZoom(v, caller, ac)`.
pub fn check_viewport_zoom(
    ac: &ApplContext,
    v: &CssValue,
    caller: &str,
) -> Result<(), InvalidParam> {
    match v.get_type() {
        types::CSS_NUMBER | types::CSS_PERCENTAGE => {
            v.get_checkable_value()?.check_positiveness(ac, caller)
        }
        types::CSS_IDENT if value_is_ident(v, "auto") => Ok(()),
        _ => Err(value_error(v, caller)),
    }
}
