//! Port of `org.w3c.css.properties.css3.CssWhiteSpaceTrim`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, CssValue, CssValueList, types};

pub const NAME: &str = "white-space-trim";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["discard-before", "discard-after", "discard-inner"];

/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 3 {
        return Err(unrecognize());
    }
    check_white_space_trim(ac, expression, NAME)?;
    Ok(())
}

/// `checkWhiteSpaceTrim(ac, expression, caller)`.
pub fn check_white_space_trim(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<CssValue, InvalidParam> {
    let mut values: Vec<CssValue> = Vec::new();
    if expression.get_count() > 3 {
        return Err(unrecognize());
    }
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(value_error(&val, caller));
        }
        let ident = val.get_ident()?.clone();
        if CssIdent::is_css_wide(&ident) || ident == CssIdent::get_ident("none") {
            if expression.get_count() > 1 {
                return Err(value_error(&val, caller));
            }
        } else if let Some(id) = get_allowed_ident(&ident) {
            // `values.contains(id)`: `CssIdent.equals` matches idents only.
            let id = CssIdent::get_ident(id);
            if values
                .iter()
                .any(|v| matches!(v, CssValue::Ident(i) if *i == id))
            {
                return Err(value_error(&val, caller));
            }
        } else {
            return Err(value_error(&val, caller));
        }
        values.push(val);
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    Ok(if values.len() == 1 {
        values.remove(0)
    } else {
        CssValueList::with_values(values).into()
    })
}
