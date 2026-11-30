//! Port of `org.w3c.css.properties.css3.CssContainIntrinsicSize`.

use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, CssValue, ValueError, types};

pub const NAME: &str = "contain-intrinsic-size";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let auto = CssIdent::get_ident("auto");
    let none = CssIdent::get_ident("none");
    let mut got_auto = false;
    let mut got_length = false;
    let mut got_width = false;
    if check && expression.get_count() > 4 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    while !expression.end() {
        let val = expression
            .get_value()
            .cloned()
            .ok_or_else(|| ValueError::npe_get_type("val"))?;
        let op = expression.get_operator();
        let value_err = || InvalidParam::new("value", &[&val.to_string(), NAME]);
        match val.get_type() {
            types::CSS_NUMBER | types::CSS_LENGTH => {
                if val.get_type() == types::CSS_NUMBER {
                    val.get_checkable_value()?.check_equals_zero(ac, NAME)?;
                }
                if got_width && got_length {
                    return Err(value_err());
                }
                if got_length {
                    got_width = true;
                    got_auto = false;
                }
                val.get_checkable_value()?.check_positiveness(ac, NAME)?;
                got_length = true;
            }
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if CssIdent::is_css_wide(id) {
                    if expression.get_count() > 1 {
                        return Err(value_err());
                    }
                } else if auto == *id && got_length && !got_width {
                    got_width = true;
                    got_length = false;
                    got_auto = true;
                } else if auto == *id && !got_auto {
                    got_auto = true;
                } else if none == *id {
                    if got_length {
                        got_width = true;
                        got_auto = false;
                    }
                    got_length = true;
                } else {
                    return Err(value_err());
                }
            }
            _ => return Err(value_err()),
        }
        if op != SPACE {
            return Err(InvalidParam::new("operator", &[&val.to_string(), NAME]));
        }
        expression.next();
    }
    Ok(())
}

/// `parseContainIntrinsic(ac, expression, caller)`.
pub fn parse_contain_intrinsic(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    let auto = CssIdent::get_ident("auto");
    let none = CssIdent::get_ident("none");
    let mut got_auto = false;
    let mut got_length = false;
    if expression.get_count() > 2 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut v: Vec<CssValue> = Vec::new();
    while !expression.end() {
        let val = expression
            .get_value()
            .cloned()
            .ok_or_else(|| ValueError::npe_get_type("val"))?;
        let op = expression.get_operator();
        let value_err = || InvalidParam::new("value", &[&val.to_string(), caller]);
        match val.get_type() {
            types::CSS_NUMBER | types::CSS_LENGTH => {
                if val.get_type() == types::CSS_NUMBER {
                    val.get_checkable_value()?.check_equals_zero(ac, caller)?;
                }
                if got_length {
                    return Err(value_err());
                }
                val.get_checkable_value()?.check_positiveness(ac, caller)?;
                got_length = true;
            }
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if CssIdent::is_css_wide(id) {
                    if expression.get_count() > 1 {
                        return Err(value_err());
                    }
                } else if !got_auto && !got_length && auto == *id {
                    got_auto = true;
                } else if !got_length && none == *id {
                    got_length = true;
                } else {
                    return Err(value_err());
                }
            }
            _ => return Err(value_err()),
        }
        if op != SPACE {
            return Err(InvalidParam::new("operator", &[&val.to_string(), caller]));
        }
        v.push(val);
        expression.next();
    }
    if !got_length {
        let first = v
            .first()
            .ok_or_else(|| ValueError::Java("Index 0 out of bounds for length 0".to_string()))?;
        return Err(InvalidParam::new("value", &[&first.to_string(), caller]));
    }
    Ok(())
}
