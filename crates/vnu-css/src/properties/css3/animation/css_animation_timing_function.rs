//! Port of `org.w3c.css.properties.css3.CssAnimationTimingFunction`.

use crate::properties::common::find_ident;
use crate::properties::common::{
    current_value, operator_error, parse_comma_list, unrecognize, value_error,
};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::COMMA;
use crate::values::{CssCheckableValue, CssExpression, CssIdent, CssLayerList, CssValue, types};

pub const NAME: &str = "animation-timing-function";

pub const ALLOWED_VALUES: &[&str] = &[
    "ease",
    "linear",
    "ease-in",
    "ease-out",
    "ease-in-out",
    "step-start",
    "step-end",
];

pub const STEPS_FUNC: &str = "steps";
pub const CUBIC_BEZIER_FUNC: &str = "cubic-bezier";

/// Which Java class checks the timing function: `CssTransitionTimingFunction`
/// has its own copy of the `steps()` and `cubic-bezier()` checks, with two
/// small differences (see `parse_steps_function` and
/// `parse_cubic_bezier_function`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimingOwner {
    Animation,
    Transition,
}

pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    parse_comma_list(expression, NAME, |val| match val.get_type() {
        types::CSS_FUNCTION => {
            parse_function_values(ac, val, NAME)?;
            Ok(true)
        }
        types::CSS_IDENT => Ok(get_allowed_ident(val.get_ident()?).is_some()),
        _ => Ok(false),
    })?;
    Ok(())
}

fn parse_steps_function(
    ac: &ApplContext,
    funcparam: &mut CssExpression,
    caller: &str,
    owner: TimingOwner,
) -> Result<CssValue, InvalidParam> {
    if funcparam.get_count() > 2 {
        return Err(unrecognize());
    }
    let mut values = Vec::new();
    let val = current_value(funcparam)?;
    let op = funcparam.get_operator();
    if val.get_type() != types::CSS_NUMBER {
        return Err(value_error(&val, caller));
    }
    let number = val.get_checkable_value()?;
    number.check_integer(ac, caller)?;
    number.check_strict_positiveness(ac, caller)?;
    values.push(val);
    funcparam.next();
    if !funcparam.end() {
        if op != COMMA {
            return Err(operator_error(op));
        }
        let val = current_value(funcparam)?;
        if val.get_type() != types::CSS_IDENT {
            return Err(value_error(&val, caller));
        }
        let keyword = match owner {
            // `start.equals(val)` only holds for a real identifier value.
            TimingOwner::Animation => match &val {
                CssValue::Ident(id) => Some(id.clone()),
                _ => None,
            },
            // `start.equals(val.getIdent())` also matches a `var()`
            // resolving to the keyword.
            TimingOwner::Transition => Some(val.get_ident()?.clone()),
        };
        match keyword {
            Some(id) if id == CssIdent::get_ident("start") || id == CssIdent::get_ident("end") => {
                values.push(val.clone())
            }
            _ => return Err(value_error(&val, caller)),
        }
        funcparam.next();
    }
    if values.len() == 1 {
        return Ok(values.remove(0));
    }
    Ok(CssLayerList::with_values(values).into())
}

fn parse_cubic_bezier_function(
    ac: &ApplContext,
    funcparam: &mut CssExpression,
    caller: &str,
    owner: TimingOwner,
) -> Result<CssValue, InvalidParam> {
    if funcparam.get_count() > 4 {
        return Err(unrecognize());
    }
    if funcparam.get_count() < 4 {
        return Err(InvalidParam::new("few-value", &[caller]));
    }
    let mut values = Vec::new();
    for i in 0..4 {
        let val = current_value(funcparam)?;
        let op = funcparam.get_operator();
        if val.get_type() != types::CSS_NUMBER {
            return Err(value_error(&val, caller));
        }
        if i & 1 == 0 {
            match owner {
                TimingOwner::Animation => {
                    val.get_checkable_value()?.check_positiveness(ac, caller)?;
                    if val.get_raw_type() == types::CSS_NUMBER {
                        val.get_number()?.check_lower_equal_than(ac, 1.0)?;
                    }
                }
                // `(CssNumber) val` first, so a `calc()` number fails here.
                TimingOwner::Transition => {
                    let number = val.get_number()?;
                    number.check_positiveness(ac, caller)?;
                    number.check_lower_equal_than(ac, 1.0)?;
                }
            }
        }
        values.push(val);
        funcparam.next();
        if !funcparam.end() && op != COMMA {
            return Err(operator_error(op));
        }
    }
    Ok(CssLayerList::with_values(values).into())
}

/// `parseFunctionValues`: checks a `steps()` or `cubic-bezier()` value.
pub fn parse_function_values(
    ac: &ApplContext,
    func: &CssValue,
    caller: &str,
) -> Result<CssValue, InvalidParam> {
    parse_timing_function(ac, func, caller, TimingOwner::Animation)
}

/// `parseFunctionValues` of `owner`'s Java class.
pub fn parse_timing_function(
    ac: &ApplContext,
    func: &CssValue,
    caller: &str,
    owner: TimingOwner,
) -> Result<CssValue, InvalidParam> {
    let mut function = func.get_function()?;
    let fname = function.get_name().to_lowercase();
    if fname == STEPS_FUNC {
        return parse_steps_function(ac, function.get_parameters_mut(), caller, owner);
    } else if fname == CUBIC_BEZIER_FUNC {
        return parse_cubic_bezier_function(ac, function.get_parameters_mut(), caller, owner);
    }
    Err(value_error(func, caller))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::{CssFunction, CssNumber};

    fn num(s: &str) -> CssValue {
        let mut n = CssNumber::new();
        n.set(s, &ApplContext::default()).unwrap();
        n.into()
    }

    fn func(name: &str, params: Vec<CssValue>) -> CssValue {
        let mut e = CssExpression::new();
        for (i, p) in params.into_iter().enumerate() {
            if i > 0 {
                e.set_operator(COMMA);
            }
            e.add_value(p);
        }
        e.starts();
        CssFunction::with_name(name, e).into()
    }

    fn check(values: Vec<CssValue>) -> Result<(), InvalidParam> {
        let mut e = CssExpression::new();
        for (i, v) in values.into_iter().enumerate() {
            if i > 0 {
                e.set_operator(COMMA);
            }
            e.add_value(v);
        }
        e.starts();
        parse(&mut ApplContext::default(), &mut e, true)
    }

    fn id(s: &str) -> CssValue {
        CssIdent::get_ident(s).into()
    }

    #[test]
    fn timing_function() {
        assert!(check(vec![id("ease"), id("linear")]).is_ok());
        assert!(check(vec![func("steps", vec![num("4"), id("end")])]).is_ok());
        let bezier = |a| {
            func(
                "cubic-bezier",
                vec![num(a), num("0.7"), num("1.0"), num("0.1")],
            )
        };
        assert!(check(vec![bezier("0.1")]).is_ok());
        assert!(check(vec![bezier("1.1")]).is_err());
        let few = func("cubic-bezier", vec![num("0.1"), num("0.7"), num("1.0")]);
        assert_eq!(check(vec![few]).unwrap_err().error_type, "few-value");
        assert!(check(vec![func("steps", vec![num("0")])]).is_err());
        assert!(check(vec![func("steps", vec![num("2"), id("middle")])]).is_err());
        assert!(check(vec![func("foo", vec![num("2")])]).is_err());
        assert!(check(vec![id("inherit"), id("ease")]).is_err());
        assert!(check(vec![id("bogus")]).is_err());
    }
}
