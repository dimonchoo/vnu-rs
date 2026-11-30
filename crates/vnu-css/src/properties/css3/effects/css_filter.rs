//! Port of `org.w3c.css.properties.css3.CssFilter`.

// helper ported early by batch aa: `parseFilter` and the function checks it
// needs, for `backdrop-filter`.

use crate::properties::common::{current_value, find_ident};
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssCheckableValue, CssExpression, CssIdent, CssValue, types};

pub const NAME: &str = "filter";

const DROP_SHADOW: &str = "drop-shadow";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    parse_filter(ac, expression, check, NAME)
}

pub const LEGACY_IE_IDENTS: &[&str] = &["gray", "fliph", "flipv", "xray"];

pub fn get_legacy_ie_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, LEGACY_IE_IDENTS)
}

/// `parseFilter`: `none`, a CSS-wide keyword, a legacy IE keyword (v.Nu
/// treats vendor extensions as warnings) or a list of urls and filter
/// functions.
pub fn parse_filter(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
    caller: &str,
) -> Result<(), InvalidParam> {
    let mut count = 0;
    let mut single: Option<CssValue> = None;
    while !expression.end() {
        let val = current_value(expression)?;
        match val.get_type() {
            types::CSS_URL => count += 1,
            types::CSS_FUNCTION => {
                parse_function_values(ac, &val, caller)?;
                count += 1;
            }
            types::CSS_IDENT
                if CssIdent::is_css_wide(val.get_ident()?)
                    || *val.get_ident()? == CssIdent::get_ident("none")
                    || get_legacy_ie_ident(val.get_ident()?).is_some() =>
            {
                single = Some(val);
            }
            _ => return Err(value_error(&val, caller)),
        }
        expression.next();
    }
    // Java counts only the urls and functions here.
    if let Some(single) = single
        && count > 1
    {
        return Err(value_error(&single, caller));
    }
    Ok(())
}

/// `parseFunctionValues(ac, func, caller)`.
pub fn parse_function_values(
    ac: &mut ApplContext,
    func: &CssValue,
    caller: &str,
) -> Result<(), InvalidParam> {
    let mut function = func.get_function()?;
    let fname = function.get_name().to_lowercase();
    let params = function.get_parameters_mut();
    match fname.as_str() {
        "blur" => parse_one_x(params, types::CSS_LENGTH, caller),
        "brightness" | "contrast" | "grayscale" | "invert" | "opacity" | "saturate" | "sepia" => {
            parse_at_most_one_non_negative_num_percent(ac, params, caller)
        }
        "drop-shadow" => parse_drop_shadow_function(ac, params, caller),
        "hue-rotate" => parse_one_x(params, types::CSS_ANGLE, caller),
        _ => Err(value_error(func, caller)),
    }
}

fn parse_one_x(expression: &mut CssExpression, ty: i32, caller: &str) -> Result<(), InvalidParam> {
    if expression.get_count() > 1 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    if val.get_type() == types::CSS_NUMBER
        && (ty == types::CSS_LENGTH || ty == types::CSS_ANGLE)
        && val.get_number()?.is_zero()
    {
        expression.next();
        return Ok(());
    }
    if val.get_type() != ty {
        return Err(value_error(&val, caller));
    }
    expression.next();
    Ok(())
}

fn parse_at_most_one_non_negative_num_percent(
    ac: &ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    if expression.get_count() > 1 {
        return Err(unrecognize());
    }
    if expression.get_count() == 0 {
        return Ok(());
    }
    let val = current_value(expression)?;
    let op = expression.get_operator();
    match val.get_type() {
        types::CSS_NUMBER | types::CSS_PERCENTAGE => {
            val.get_checkable_value()?.check_positiveness(ac, caller)?
        }
        _ => return Err(value_error(&val, caller)),
    }
    if op != SPACE {
        return Err(operator_error(op));
    }
    expression.next();
    Ok(())
}

fn parse_drop_shadow_function(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    if expression.get_count() > 4 {
        return Err(unrecognize());
    }
    let mut nb_length = 0;
    let mut got_color = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_NUMBER | types::CSS_LENGTH => {
                if val.get_type() == types::CSS_NUMBER {
                    val.get_checkable_value()?.check_equals_zero(ac, caller)?;
                }
                if got_color || nb_length == 3 {
                    return Err(value_error(&val, DROP_SHADOW));
                }
                nb_length += 1;
                expression.next();
            }
            _ => {
                if nb_length < 2 {
                    return Err(value_error(&val, DROP_SHADOW));
                }
                // `new CssColor(ac, expression, false)`; Java catches any
                // exception there.
                if crate::properties::css3::color::css_color::parse(ac, expression, false).is_err()
                {
                    return Err(value_error(&val, DROP_SHADOW));
                }
                got_color = true;
            }
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
    }
    Ok(())
}
