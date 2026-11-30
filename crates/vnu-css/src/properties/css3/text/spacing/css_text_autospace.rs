//! Port of `org.w3c.css.properties.css3.CssTextAutospace`.

use crate::properties::common::{current_value, find_ident, value_is_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, operator, types};

pub const NAME: &str = "text-autospace";

pub const ALLOWED_VALUES: &[&str] = &[
    "normal",
    "auto",
    "no-autospace",
    "ideograph-alpha",
    "ideograph-numeric",
    "punctuation",
    "insert",
    "replace",
];
pub const IDEOGRAPH_AXIS: &[&str] = &["ideograph-alpha", "ideograph-numeric", "punctuation"];
pub const BEHAVIOUR_AXIS: &[&str] = &["insert", "replace"];
const SINGLE_VAL: &str = "no-autospace";

/// `CssTextAutospace.getAutospaceIdent(ident)`.
pub fn get_autospace_ident(ident: &CssIdent) -> Option<&'static str> {
    if CssIdent::get_ident(SINGLE_VAL) == *ident {
        return Some(SINGLE_VAL);
    }
    find_ident(ident, IDEOGRAPH_AXIS).or_else(|| find_ident(ident, BEHAVIOUR_AXIS))
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let val = current_value(expression)?;
    if check && expression.get_count() > 4 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    if val.get_type() != types::CSS_IDENT {
        return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
    }
    let id = val.get_ident()?;
    if CssIdent::is_css_wide(id) {
        if expression.get_count() > 1 {
            return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
        }
        expression.next();
    } else if find_ident(id, ALLOWED_VALUES).is_some() {
        if get_autospace_ident(id).is_some() {
            check_auto_space(ac, expression, NAME)?;
        } else {
            if expression.get_count() > 1 {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
            expression.next();
        }
    } else {
        return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
    }
    Ok(())
}

/// `CssTextAutospace.checkAutoSpace(ac, expression, caller)`. Returns the
/// accepted values.
pub fn check_auto_space(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<Vec<crate::values::CssValue>, InvalidParam> {
    let mut values = Vec::new();
    let mut got_behaviour = false;
    if expression.get_count() > 4 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(InvalidParam::new("value", &[&val.to_string(), caller]));
        }
        let id = val.get_ident()?;
        if get_autospace_ident(id).is_none() {
            return Err(InvalidParam::new("value", &[&val.to_string(), caller]));
        }
        let ideograph = find_ident(id, IDEOGRAPH_AXIS).is_some();
        let behaviour = find_ident(id, BEHAVIOUR_AXIS).is_some();
        if !ideograph && !behaviour {
            if expression.get_count() > 1 {
                return Err(InvalidParam::new("value", &[&val.to_string(), caller]));
            }
        } else {
            if behaviour {
                if got_behaviour {
                    return Err(InvalidParam::new("value", &[&val.to_string(), caller]));
                }
                got_behaviour = true;
            }
            // `values.contains(id)`: `CssIdent.equals` matches only idents.
            let name = id.to_string();
            if values.iter().any(|v| value_is_ident(v, &name)) {
                return Err(InvalidParam::new("value", &[&val.to_string(), caller]));
            }
        }
        values.push(val);
        if op != operator::SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string(), caller]));
        }
        expression.next();
    }
    Ok(values)
}
