//! Port of `org.w3c.css.properties.css3.CssTransform`.

use crate::properties::common::current_value;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{
    CssExpression, CssIdent, CssValue,
    operator::{COMMA, SPACE},
    types,
};

pub const NAME: &str = "transform";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    let mut nb_values = 0;
    let mut s_value: Option<CssValue> = None;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_FUNCTION => parse_function_values(ac, &val, NAME)?,
            types::CSS_IDENT
                if {
                    let id = val.get_ident()?;
                    CssIdent::is_css_wide(id) || CssIdent::get_ident("none") == *id
                } =>
            {
                s_value = Some(val.clone());
            }
            _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
        }
        nb_values += 1;
        expression.next();
        if !expression.end() && op != SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
    }
    if let Some(s) = s_value
        && nb_values > 1
    {
        return Err(InvalidParam::new("value", &[&s.to_string(), NAME]));
    }
    Ok(())
}

/// `CssTransform.parseFunctionValues(ac, func, caller)`: checks one
/// transform function.
pub fn parse_function_values(
    ac: &mut ApplContext,
    func: &CssValue,
    caller: &str,
) -> Result<(), InvalidParam> {
    let mut function = func.get_function()?;
    let fname = function.get_name().to_lowercase();
    let params = function.get_parameters_mut();
    match fname.as_str() {
        "matrix" => parse_exactly_n_x(ac, params, 6, caller),
        "translate" => parse_translate_function(ac, params, caller),
        "translatex" | "translatey" => parse_translate_axis_function(ac, params, caller),
        "scale" => parse_at_most_x(
            params,
            2,
            &[types::CSS_NUMBER, types::CSS_PERCENTAGE],
            caller,
        ),
        "scalex" | "scaley" => {
            parse_one_x2(ac, params, types::CSS_NUMBER, types::CSS_PERCENTAGE, caller)
        }
        "rotate" | "skewx" | "skewy" | "rotatex" | "rotatey" | "rotatez" => {
            parse_one_x(ac, params, types::CSS_ANGLE, caller)
        }
        "skew" => parse_at_most_x(params, 2, &[types::CSS_ANGLE], caller),
        "matrix3d" => parse_exactly_n_x(ac, params, 16, caller),
        "translate3d" => parse_translate3d_function(ac, params, caller),
        "translatez" => parse_one_x(ac, params, types::CSS_LENGTH, caller),
        "scale3d" => parse_exactly_n_x(ac, params, 3, caller),
        "scalez" => parse_one_x(ac, params, types::CSS_NUMBER, caller),
        "rotate3d" => parse_rotate3d_function(ac, params, caller),
        "perspective" => parse_perspective(ac, params, caller),
        _ => Err(InvalidParam::new("value", &[&func.to_string(), caller])),
    }
}

fn few_value(caller: &str) -> InvalidParam {
    InvalidParam::new("few-value", &[caller])
}

fn parse_perspective(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    if expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    if expression.get_count() == 0 {
        return Err(few_value(caller));
    }
    let val = current_value(expression)?;
    if val.get_type() == types::CSS_IDENT && CssIdent::get_ident("none") == *val.get_ident()? {
        return Ok(());
    }
    parse_one_x(ac, expression, types::CSS_LENGTH, caller)
}

/// `parseExactlyNX`: Java checks numbers whatever the type it is given.
fn parse_exactly_n_x(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    n: usize,
    caller: &str,
) -> Result<(), InvalidParam> {
    if expression.get_count() < n {
        return Err(few_value(caller));
    }
    parse_at_most_x(expression, n, &[types::CSS_NUMBER], caller)
}

/// Both `parseAtMostX` overloads: `kinds` holds one or two types. A number
/// is checked against the first type, then the second.
fn parse_at_most_x(
    expression: &mut CssExpression,
    at_most: usize,
    kinds: &[i32],
    caller: &str,
) -> Result<(), InvalidParam> {
    if expression.get_count() > at_most {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() == types::CSS_NUMBER {
            let mut accepted = false;
            for &kind in kinds {
                match kind {
                    types::CSS_LENGTH => {
                        val.get_length()?;
                    }
                    types::CSS_ANGLE => {
                        val.get_angle()?;
                    }
                    types::CSS_NUMBER => {}
                    _ => continue,
                }
                accepted = true;
                break;
            }
            if !accepted {
                return Err(InvalidParam::new("value", &[&val.to_string(), caller]));
            }
        } else if !kinds.contains(&val.get_type()) {
            return Err(InvalidParam::new("value", &[&val.to_string(), caller]));
        }
        expression.next();
        if !expression.end() && op != COMMA {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
    }
    Ok(())
}

fn parse_one_x(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    kind: i32,
    caller: &str,
) -> Result<(), InvalidParam> {
    if expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    if expression.get_count() == 0 {
        return Err(few_value(caller));
    }
    let val = current_value(expression)?;
    if val.get_type() == types::CSS_NUMBER
        && kind != types::CSS_NUMBER
        && (kind == types::CSS_LENGTH || kind == types::CSS_ANGLE)
    {
        val.get_checkable_value()?.check_equals_zero(ac, caller)?;
        expression.next();
        return Ok(());
    }
    if val.get_type() != kind {
        return Err(InvalidParam::new("value", &[&val.to_string(), caller]));
    }
    expression.next();
    Ok(())
}

fn parse_one_x2(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    kind1: i32,
    kind2: i32,
    caller: &str,
) -> Result<(), InvalidParam> {
    if expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    if expression.get_count() == 0 {
        return Err(few_value(caller));
    }
    let val = current_value(expression)?;
    let zero_ok = [types::CSS_LENGTH, types::CSS_ANGLE, types::CSS_PERCENTAGE];
    if val.get_type() == types::CSS_NUMBER
        && kind1 != types::CSS_NUMBER
        && kind2 != types::CSS_NUMBER
        && (zero_ok.contains(&kind1) || zero_ok.contains(&kind2))
    {
        val.get_checkable_value()?.check_equals_zero(ac, caller)?;
        expression.next();
        return Ok(());
    }
    if val.get_type() != kind1 && val.get_type() != kind2 {
        return Err(InvalidParam::new("value", &[&val.to_string(), caller]));
    }
    expression.next();
    Ok(())
}

/// A `<length-percentage>`, a number being a zero length.
fn check_length_percentage(val: &CssValue, caller: &str) -> Result<(), InvalidParam> {
    match val.get_type() {
        types::CSS_NUMBER => {
            val.get_length()?;
            Ok(())
        }
        types::CSS_LENGTH | types::CSS_PERCENTAGE => Ok(()),
        _ => Err(InvalidParam::new("value", &[&val.to_string(), caller])),
    }
}

fn parse_translate_function(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    if expression.get_count() > 2 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    if expression.get_count() == 0 {
        return Err(few_value(caller));
    }
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        check_length_percentage(&val, caller)?;
        expression.next();
        if !expression.end() && op != COMMA {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
    }
    Ok(())
}

fn parse_translate_axis_function(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    if expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    if expression.get_count() == 0 {
        return Err(few_value(caller));
    }
    check_length_percentage(&current_value(expression)?, caller)?;
    expression.next();
    Ok(())
}

fn parse_translate3d_function(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    if expression.get_count() < 3 {
        return Err(few_value(caller));
    }
    if expression.get_count() > 3 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    for _ in 0..2 {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        check_length_percentage(&val, caller)?;
        expression.next();
        if op != COMMA {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
    }
    let val = current_value(expression)?;
    if val.get_type() == types::CSS_NUMBER {
        val.get_length()?;
    } else if val.get_type() != types::CSS_LENGTH {
        return Err(InvalidParam::new("value", &[&val.to_string(), caller]));
    }
    expression.next();
    Ok(())
}

fn parse_rotate3d_function(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    if expression.get_count() < 4 {
        return Err(few_value(caller));
    }
    if expression.get_count() > 4 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    for _ in 0..3 {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_NUMBER {
            return Err(InvalidParam::new("value", &[&val.to_string(), caller]));
        }
        expression.next();
        if op != COMMA {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
    }
    let val = current_value(expression)?;
    if val.get_type() != types::CSS_ANGLE {
        return Err(InvalidParam::new("value", &[&val.to_string(), caller]));
    }
    expression.next();
    Ok(())
}
