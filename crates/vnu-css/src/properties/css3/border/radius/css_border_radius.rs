//! Port of `org.w3c.css.properties.css3.CssBorderRadius`.

// helper ported early by batch ae
use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, CssValue, types};

/// `parseBorderCornerRadius(ac, expression, check, caller)`. Java passes the
/// caller property object as the error's second argument; this passes
/// `caller`.
pub fn parse_border_corner_radius(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
    caller: &str,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut css_wide_val = None;
    let mut res = 0;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_NUMBER => {
                val.get_checkable_value()?.check_equals_zero(ac, caller)?;
                res += 1;
            }
            types::CSS_LENGTH | types::CSS_PERCENTAGE => {
                val.get_checkable_value()?.check_positiveness(ac, caller)?;
                res += 1;
            }
            types::CSS_IDENT if CssIdent::is_css_wide(val.get_ident()?) => {
                css_wide_val = Some(val);
            }
            _ => return Err(caller_value_error(&val, caller)),
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    if let Some(v) = css_wide_val
        && res != 0
    {
        return Err(caller_value_error(&v, caller));
    }
    Ok(())
}

/// `new InvalidParamException("value", val, caller, ac)` formats
/// `caller.toString()` with the value not set yet: `null` for a logical
/// radius, a `NullPointerException` for a physical one, whose `toString()`
/// reads that value. `handleDeclaration` reports that exception without a
/// message.
fn caller_value_error(val: &CssValue, caller: &str) -> InvalidParam {
    if caller.starts_with("border-top-") || caller.starts_with("border-bottom-") {
        InvalidParam::runtime("java.lang.NullPointerException", "")
    } else {
        value_error(val, "null")
    }
}

pub const NAME: &str = "border-radius";

/// `new CssBorderRadius(ac, expression, check)`: up to four horizontal radii,
/// optionally `/` and up to four vertical radii.
pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 9 {
        return Err(unrecognize());
    }
    let mut switched = false;
    let mut h_radius: Vec<CssValue> = Vec::new();
    let mut v_radius: Vec<CssValue> = Vec::new();
    while !expression.end() && h_radius.len() < 4 && v_radius.len() < 4 {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        let cur_radius = if switched {
            &mut v_radius
        } else {
            &mut h_radius
        };
        match val.get_type() {
            types::CSS_NUMBER => {
                val.get_checkable_value()?.check_equals_zero(ac, NAME)?;
                cur_radius.push(val);
            }
            types::CSS_LENGTH | types::CSS_PERCENTAGE => {
                val.get_checkable_value()?.check_positiveness(ac, NAME)?;
                cur_radius.push(val);
            }
            types::CSS_SWITCH => {
                if switched {
                    return Err(InvalidParam::new("operator", &[&val.to_string()]));
                }
                switched = true;
            }
            types::CSS_IDENT if CssIdent::is_css_wide(val.get_ident()?) => {
                if expression.get_count() > 1 {
                    return Err(value_error(&val, NAME));
                }
                cur_radius.push(val);
            }
            _ => return Err(value_error(&val, NAME)),
        }
        expression.next();
        if op != SPACE {
            return Err(operator_error(op));
        }
    }
    // `switch (h_radius.size())`: the loop caps both lists at four.
    if h_radius.is_empty() {
        return Err(unrecognize());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::{CssLength, CssSwitch};

    #[test]
    fn switch_and_counts() {
        let mut ac = ApplContext::default();
        let mut e = CssExpression::new();
        e.add_value(CssLength::new());
        e.add_value(CssSwitch::new());
        e.add_value(CssLength::new());
        assert!(parse(&mut ac, &mut e, true).is_ok());

        let mut e = CssExpression::new();
        e.add_value(CssSwitch::new());
        e.add_value(CssLength::new());
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "unrecognize"
        );

        let mut e = CssExpression::new();
        e.add_value(CssLength::new());
        e.add_value(CssSwitch::new());
        e.add_value(CssSwitch::new());
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "operator"
        );
    }

    #[test]
    fn css_wide_alone_only() {
        let mut ac = ApplContext::default();
        let mut e = CssExpression::new();
        e.add_value(CssIdent::get_ident("inherit"));
        e.add_value(CssLength::new());
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "value"
        );
    }
}
