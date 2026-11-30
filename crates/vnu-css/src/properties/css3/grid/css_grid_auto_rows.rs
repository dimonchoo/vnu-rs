//! Port of `org.w3c.css.properties.css3.CssGridAutoRows`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::{COMMA, SPACE};
use crate::values::{CssExpression, CssFunction, CssIdent, CssValue, types};

pub const NAME: &str = "grid-auto-rows";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["min-content", "max-content", "auto"];

pub const MINMAX: &str = "minmax";
pub const FIT_CONTENT: &str = "fit-content";

/// `ArgType`.
#[derive(Clone, Copy, Debug)]
pub enum ArgType {
    InflexibleBreadth,
    TrackBreadth,
    FixedBreadth,
}

/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    parse_track_list(ac, expression, NAME)
}

/// The shared constructor body of `CssGridAutoRows` / `CssGridAutoColumns`.
pub fn parse_track_list(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() == types::CSS_IDENT && CssIdent::is_css_wide(val.get_ident()?) {
            if expression.get_count() > 1 {
                return Err(unrecognize());
            }
        } else {
            parse_track_size(ac, &val, caller)?;
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    Ok(())
}

/// `parseTrackSize(ac, value, caller)`.
pub fn parse_track_size(
    ac: &mut ApplContext,
    value: &CssValue,
    caller: &str,
) -> Result<(), InvalidParam> {
    match value.get_type() {
        types::CSS_IDENT
        | types::CSS_NUMBER
        | types::CSS_LENGTH
        | types::CSS_PERCENTAGE
        | types::CSS_FLEX => parse_track_breadth(ac, value, caller),
        types::CSS_FUNCTION => {
            let function = value.get_function()?;
            let fname = function.get_name().to_lowercase();
            if fname == MINMAX {
                parse_minmax_function(
                    ac,
                    &function,
                    ArgType::InflexibleBreadth,
                    ArgType::TrackBreadth,
                    caller,
                )
            } else if fname == FIT_CONTENT {
                parse_fit_content(ac, &function, caller)
            } else {
                Err(value_error(value, caller))
            }
        }
        _ => Err(value_error(value, caller)),
    }
}

/// `parseFixedSize(ac, value, caller)`.
pub fn parse_fixed_size(
    ac: &mut ApplContext,
    value: &CssValue,
    caller: &str,
) -> Result<(), InvalidParam> {
    match value.get_type() {
        types::CSS_NUMBER | types::CSS_LENGTH | types::CSS_PERCENTAGE => {
            parse_fixed_breadth(ac, value, caller)
        }
        types::CSS_FUNCTION => {
            let function = value.get_function()?;
            let fname = function.get_name().to_lowercase();
            if fname == MINMAX {
                match parse_minmax_function(
                    ac,
                    &function,
                    ArgType::FixedBreadth,
                    ArgType::TrackBreadth,
                    caller,
                ) {
                    Err(e) if !e.is_java_runtime() => {}
                    r => return r,
                }
                parse_minmax_function(
                    ac,
                    &function,
                    ArgType::InflexibleBreadth,
                    ArgType::FixedBreadth,
                    caller,
                )
            } else if fname == FIT_CONTENT {
                parse_fit_content(ac, &function, caller)
            } else {
                Err(value_error(value, caller))
            }
        }
        _ => Err(value_error(value, caller)),
    }
}

/// `parseTrackBreadth(ac, value, caller)`.
pub fn parse_track_breadth(
    ac: &mut ApplContext,
    value: &CssValue,
    caller: &str,
) -> Result<(), InvalidParam> {
    match value.get_type() {
        types::CSS_NUMBER => value.get_checkable_value()?.check_equals_zero(ac, caller)?,
        types::CSS_LENGTH | types::CSS_PERCENTAGE | types::CSS_FLEX => value
            .get_checkable_value()?
            .check_positiveness(ac, caller)?,
        types::CSS_IDENT if get_allowed_ident(value.get_ident()?).is_some() => {}
        _ => return Err(value_error(value, caller)),
    }
    Ok(())
}

/// `parseInflexibleBreadth(ac, value, caller)`.
pub fn parse_inflexible_breadth(
    ac: &mut ApplContext,
    value: &CssValue,
    caller: &str,
) -> Result<(), InvalidParam> {
    match value.get_type() {
        types::CSS_NUMBER => value.get_checkable_value()?.check_equals_zero(ac, caller)?,
        types::CSS_LENGTH | types::CSS_PERCENTAGE => value
            .get_checkable_value()?
            .check_positiveness(ac, caller)?,
        types::CSS_IDENT if get_allowed_ident(value.get_ident()?).is_some() => {}
        _ => return Err(value_error(value, caller)),
    }
    Ok(())
}

/// `parseFixedBreadth(ac, value, caller)`.
pub fn parse_fixed_breadth(
    ac: &mut ApplContext,
    value: &CssValue,
    caller: &str,
) -> Result<(), InvalidParam> {
    match value.get_type() {
        types::CSS_NUMBER => value.get_checkable_value()?.check_equals_zero(ac, caller)?,
        types::CSS_LENGTH | types::CSS_PERCENTAGE => value
            .get_checkable_value()?
            .check_positiveness(ac, caller)?,
        _ => return Err(value_error(value, caller)),
    }
    Ok(())
}

fn parse_breadth(
    ac: &mut ApplContext,
    value: &CssValue,
    arg: ArgType,
    caller: &str,
) -> Result<(), InvalidParam> {
    match arg {
        ArgType::InflexibleBreadth => parse_inflexible_breadth(ac, value, caller),
        ArgType::TrackBreadth => parse_track_breadth(ac, value, caller),
        ArgType::FixedBreadth => parse_fixed_breadth(ac, value, caller),
    }
}

/// `parseMinmaxFunction(ac, func, type1, type2, caller)`.
pub fn parse_minmax_function(
    ac: &mut ApplContext,
    func: &CssFunction,
    type1: ArgType,
    type2: ArgType,
    caller: &str,
) -> Result<(), InvalidParam> {
    // Java walks the parameters in place; `parseFixedSize` rewinds them
    // with `starts()` on failure, so a fresh copy is the same.
    let mut exp = func.get_parameters().clone();
    if exp.get_count() != 2 {
        return Err(unrecognize());
    }
    let val = current_value(&exp)?;
    let op = exp.get_operator();
    parse_breadth(ac, &val, type1, caller)?;
    if op != COMMA {
        return Err(operator_error(op));
    }
    exp.next();
    let val = current_value(&exp)?;
    parse_breadth(ac, &val, type2, caller)
}

/// `parseFitContent(ac, func, caller)`.
pub fn parse_fit_content(
    ac: &mut ApplContext,
    func: &CssFunction,
    caller: &str,
) -> Result<(), InvalidParam> {
    let exp = func.get_parameters();
    if exp.get_count() != 1 {
        return Err(unrecognize());
    }
    let val = current_value(exp)?;
    match val.get_type() {
        types::CSS_NUMBER => val.get_checkable_value()?.check_equals_zero(ac, caller)?,
        types::CSS_LENGTH | types::CSS_PERCENTAGE => {
            val.get_checkable_value()?.check_positiveness(ac, caller)?
        }
        _ => return Err(value_error(&val, caller)),
    }
    Ok(())
}
