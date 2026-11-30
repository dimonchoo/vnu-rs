//! Port of `org.w3c.css.properties.css3.CssContent`.

use crate::properties::common::find_ident;
use crate::properties::css3::list::css_list_style_type;
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::{COMMA, SPACE};
use crate::values::{CssExpression, CssFunction, CssIdent, ValueError, types};

pub const NAME: &str = "content";

pub const ALLOWED_QUOTE_VALUES: &[&str] = &[
    "open-quote",
    "close-quote",
    "no-open-quote",
    "no-close-quote",
];
pub const ALLOWED_TARGET_TEXT_VALUES: &[&str] = &["content", "before", "after", "first-letter"];
pub const ALLOWED_LEADER_VALUES: &[&str] = &["dotted", "solid", "space"];

fn find(table: &[&str], ident: &CssIdent) -> Option<CssIdent> {
    find_ident(ident, table).map(CssIdent::get_ident)
}

/// `getMatchingQuoteIdent(ident)`.
pub fn get_matching_quote_ident(ident: &CssIdent) -> Option<CssIdent> {
    find(ALLOWED_QUOTE_VALUES, ident)
}

/// `getTargetTextIdent(ident)`.
pub fn get_target_text_ident(ident: &CssIdent) -> Option<CssIdent> {
    find(ALLOWED_TARGET_TEXT_VALUES, ident)
}

/// `getLeaderIdent(ident)`.
pub fn get_leader_ident(ident: &CssIdent) -> Option<CssIdent> {
    find(ALLOWED_LEADER_VALUES, ident)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    let mut got_slash = false;
    while !got_slash && !expression.end() {
        let val = expression
            .get_value()
            .cloned()
            .ok_or_else(|| ValueError::npe_get_type("val"))?;
        let op = expression.get_operator();
        let value_err = || InvalidParam::new("value", &[&val.to_string(), NAME]);
        match val.get_type() {
            types::CSS_SWITCH => got_slash = true,
            types::CSS_IMAGE | types::CSS_STRING | types::CSS_URL => {}
            types::CSS_FUNCTION => {
                let mut f = val.get_function()?;
                match f.get_name() {
                    "counter" => check_counter_function(ac, &mut f, NAME)?,
                    "counters" => check_counters_function(ac, &mut f, NAME)?,
                    "target-counter" => check_target_counter_function(ac, &mut f, NAME)?,
                    "target-counters" => check_target_counters_function(ac, &mut f, NAME)?,
                    "target-text" => check_target_text_function(ac, &mut f, NAME)?,
                    "leader" => check_leader_function(ac, &mut f, NAME)?,
                    _ => return Err(value_err()),
                }
            }
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if CssIdent::is_css_wide(id)
                    || CssIdent::get_ident("normal") == *id
                    || CssIdent::get_ident("none") == *id
                {
                    if expression.get_count() > 1 {
                        return Err(InvalidParam::new("unrecognize", &[]));
                    }
                } else if get_matching_quote_ident(id).is_none()
                    && CssIdent::get_ident("contents") != *id
                {
                    return Err(value_err());
                }
            }
            _ => return Err(value_err()),
        }
        if op != SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
        expression.next();
    }
    if got_slash {
        let mut got_one = false;
        while !expression.end() {
            let val = expression
                .get_value()
                .cloned()
                .ok_or_else(|| ValueError::npe_get_type("val"))?;
            let op = expression.get_operator();
            // Java ignores every other value type after the slash.
            if val.get_type() == types::CSS_FUNCTION {
                let mut f = val.get_function()?;
                match f.get_name() {
                    "counter" => check_counter_function(ac, &mut f, NAME)?,
                    "counters" => check_counters_function(ac, &mut f, NAME)?,
                    _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
                }
            }
            got_one = true;
            if op != SPACE {
                return Err(InvalidParam::new("operator", &[&op.to_string()]));
            }
            expression.next();
        }
        if !got_one {
            return Err(InvalidParam::new("unrecognize", &[]));
        }
    }
    Ok(())
}

fn value_of(exp: &CssExpression, var: &str) -> Result<crate::values::CssValue, ValueError> {
    exp.get_value()
        .cloned()
        .ok_or_else(|| ValueError::npe_get_type(var))
}

/// `checkCounterFunction(ac, function, property)`.
pub fn check_counter_function(
    _ac: &mut ApplContext,
    function: &mut CssFunction,
    caller: &str,
) -> Result<(), InvalidParam> {
    if function.get_name() != "counter" {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let exp = function.get_parameters_mut();
    if exp.get_count() > 2 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let v = value_of(exp, "v")?;
    let op = exp.get_operator();
    if v.get_type() != types::CSS_IDENT {
        return Err(InvalidParam::new("value", &[&v.to_string(), caller]));
    }
    exp.next();
    if !exp.end() {
        if op != COMMA {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
        let v = value_of(exp, "v")?;
        // Java checks the list-style-type ident but ignores the result.
        if v.get_type() != types::CSS_IDENT {
            return Err(InvalidParam::new("value", &[&v.to_string(), caller]));
        }
    }
    Ok(())
}

/// `checkCountersFunction(ac, function, property)`.
pub fn check_counters_function(
    _ac: &mut ApplContext,
    function: &mut CssFunction,
    caller: &str,
) -> Result<(), InvalidParam> {
    if function.get_name() != "counters" {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let exp = function.get_parameters_mut();
    if exp.get_count() < 2 || exp.get_count() > 3 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let v = value_of(exp, "v")?;
    let op = exp.get_operator();
    if v.get_type() != types::CSS_IDENT {
        return Err(InvalidParam::new("value", &[&v.to_string(), caller]));
    }
    exp.next();
    if op != COMMA {
        return Err(InvalidParam::new("operator", &[&op.to_string()]));
    }
    let v = value_of(exp, "v")?;
    let op = exp.get_operator();
    if v.get_type() != types::CSS_STRING {
        return Err(InvalidParam::new("value", &[&v.to_string(), caller]));
    }
    exp.next();
    if !exp.end() {
        if op != COMMA {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
        let v = value_of(exp, "v")?;
        if v.get_type() == types::CSS_IDENT
            && css_list_style_type::get_allowed_ident(v.get_ident()?).is_none()
        {
            return Err(InvalidParam::new("value", &[&v.to_string(), caller]));
        }
    }
    Ok(())
}

/// The optional trailing `<counter-style>` of `target-counter()` and
/// `target-counters()`: any failure becomes a "value" error.
fn check_trailing_list_style_type(
    ac: &mut ApplContext,
    exp: &mut CssExpression,
    op: char,
    caller: &str,
) -> Result<(), InvalidParam> {
    if !exp.end() {
        if op != COMMA {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
        let v = exp.get_value().cloned();
        let mut e = CssExpression::new();
        if let Some(v) = &v {
            e.add_value(v.clone());
        }
        if css_list_style_type::parse(ac, &mut e, false).is_err() {
            let s = v.map_or("null".to_string(), |v| v.to_string());
            return Err(InvalidParam::new("value", &[&s, caller]));
        }
    }
    Ok(())
}

/// `checkTargetCounterFunction(ac, function, property)`.
pub fn check_target_counter_function(
    ac: &mut ApplContext,
    function: &mut CssFunction,
    caller: &str,
) -> Result<(), InvalidParam> {
    if function.get_name() != "target-counter" {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let exp = function.get_parameters_mut();
    if exp.get_count() < 2 || exp.get_count() > 3 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let v = value_of(exp, "v")?;
    let op = exp.get_operator();
    if v.get_type() != types::CSS_URL && v.get_type() != types::CSS_STRING {
        return Err(InvalidParam::new("value", &[&v.to_string(), caller]));
    }
    if op != COMMA {
        return Err(InvalidParam::new("operator", &[&op.to_string()]));
    }
    exp.next();
    let v = value_of(exp, "v")?;
    let op = exp.get_operator();
    if v.get_type() != types::CSS_IDENT || CssIdent::is_css_wide(v.get_ident()?) {
        return Err(InvalidParam::new("value", &[&v.to_string(), caller]));
    }
    exp.next();
    check_trailing_list_style_type(ac, exp, op, caller)
}

/// `checkTargetCountersFunction(ac, function, property)`.
pub fn check_target_counters_function(
    ac: &mut ApplContext,
    function: &mut CssFunction,
    caller: &str,
) -> Result<(), InvalidParam> {
    if function.get_name() != "target-counters" {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let exp = function.get_parameters_mut();
    if exp.get_count() < 3 || exp.get_count() > 4 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let v = value_of(exp, "v")?;
    let op = exp.get_operator();
    if v.get_type() != types::CSS_URL && v.get_type() != types::CSS_STRING {
        return Err(InvalidParam::new("value", &[&v.to_string(), caller]));
    }
    if op != COMMA {
        return Err(InvalidParam::new("operator", &[&op.to_string()]));
    }
    exp.next();
    let v = value_of(exp, "v")?;
    let op = exp.get_operator();
    if v.get_type() != types::CSS_IDENT || CssIdent::is_css_wide(v.get_ident()?) {
        return Err(InvalidParam::new("value", &[&v.to_string(), caller]));
    }
    if op != COMMA {
        return Err(InvalidParam::new("operator", &[&op.to_string()]));
    }
    exp.next();
    let v = value_of(exp, "v")?;
    let op = exp.get_operator();
    if v.get_type() != types::CSS_STRING {
        return Err(InvalidParam::new("value", &[&v.to_string(), caller]));
    }
    exp.next();
    check_trailing_list_style_type(ac, exp, op, caller)
}

/// `checkTargetTextFunction(ac, function, property)`.
pub fn check_target_text_function(
    _ac: &mut ApplContext,
    function: &mut CssFunction,
    caller: &str,
) -> Result<(), InvalidParam> {
    if function.get_name() != "target-text" {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let exp = function.get_parameters_mut();
    if exp.get_count() < 1 || exp.get_count() > 2 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let v = value_of(exp, "v")?;
    let op = exp.get_operator();
    if v.get_type() != types::CSS_URL && v.get_type() != types::CSS_STRING {
        return Err(InvalidParam::new("value", &[&v.to_string(), caller]));
    }
    exp.next();
    if !exp.end() {
        if op != COMMA {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
        let v = value_of(exp, "v")?;
        if v.get_type() != types::CSS_IDENT || get_target_text_ident(v.get_ident()?).is_none() {
            return Err(InvalidParam::new("value", &[&v.to_string(), caller]));
        }
    }
    Ok(())
}

/// `checkLeaderFunction(ac, function, property)`.
pub fn check_leader_function(
    _ac: &mut ApplContext,
    function: &mut CssFunction,
    caller: &str,
) -> Result<(), InvalidParam> {
    if function.get_name() != "leader" {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let exp = function.get_parameters_mut();
    if exp.get_count() != 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let v = value_of(exp, "v")?;
    let ok = match v.get_type() {
        types::CSS_STRING => true,
        types::CSS_IDENT => get_leader_ident(v.get_ident()?).is_some(),
        _ => false,
    };
    if !ok {
        return Err(InvalidParam::new("value", &[&v.to_string(), caller]));
    }
    exp.next();
    Ok(())
}
