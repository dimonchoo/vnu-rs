//! Port of `org.w3c.css.properties.css3.CssGridTemplate`.
//!
//! Java's `parseRepeatFunction` walks the function's own parameter list and
//! only rewinds it on success; here every parse works on a copy, so a
//! `repeat()` seen twice is always checked from its start.

use crate::properties::common::find_ident;
use crate::properties::common::{
    current_value, operator_error, try_is_ident, unrecognize, value_error,
};
use crate::properties::css3::grid::css_grid_auto_rows::{parse_fixed_size, parse_track_size};
use crate::util::{ApplContext, InvalidParam, catch_invalid};
use crate::values::operator::{COMMA, SPACE};
use crate::values::{
    CssBracket, CssExpression, CssFunction, CssIdent, CssValue, ValueError, types,
};

pub const NAME: &str = "grid-template";

/// `allowed_repeat_values`.
pub const ALLOWED_REPEAT_VALUES: &[&str] = &["auto-fill", "auto-fit"];

/// `repeat_func` (matched case-sensitively, as in Java).
pub const REPEAT_FUNC: &str = "repeat";

/// `RepeatType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepeatType {
    TrackRepeat,
    AutoRepeat,
    FixedRepeat,
    NameRepeat,
}

/// `getAllowedRepeatIdent(ident)`.
pub fn get_allowed_repeat_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_REPEAT_VALUES)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    parse_grid_template(ac, expression, NAME)
}

/// `(CssBracket) val`.
fn bracket(val: &CssValue) -> Result<&CssBracket, InvalidParam> {
    match val {
        CssValue::Bracket(b) => Ok(b),
        _ => Err(ValueError::class_cast().into()),
    }
}

/// `parseGridTemplate(ac, expression, caller, areas, columns, rows)`.
pub fn parse_grid_template(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    if expression.get_count() == 1 {
        let val = current_value(expression)?;
        match val.get_type() {
            types::CSS_STRING => {}
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if CssIdent::get_ident("none") != *id && !CssIdent::is_css_wide(id) {
                    return Err(value_error(&val, caller));
                }
            }
            _ => return Err(value_error(&val, caller)),
        }
        expression.next();
        return Ok(());
    }
    let mut got_string = false;
    while !expression.end() && !got_string {
        got_string = current_value(expression)?.get_type() == types::CSS_STRING;
        expression.next();
    }
    expression.starts();
    if !got_string {
        let mut nex = CssExpression::new();
        let mut got_slash = false;
        while !got_slash && !expression.end() {
            let val = current_value(expression)?;
            let op = expression.get_operator();
            got_slash = val.get_type() == types::CSS_SWITCH;
            if got_slash {
                if op != SPACE {
                    return Err(operator_error(op));
                }
            } else {
                nex.add_value(val);
                nex.set_operator(op);
            }
            expression.next();
        }
        if !got_slash {
            return Err(unrecognize());
        }
        parse_template_rows(ac, &mut nex, caller)?;
        let mut nex = CssExpression::new();
        while !expression.end() {
            let val = current_value(expression)?;
            let op = expression.get_operator();
            nex.add_value(val);
            nex.set_operator(op);
            expression.next();
        }
        parse_template_rows(ac, &mut nex, caller)?;
    } else {
        let mut got_slash = false;
        let mut in_line_names = false;
        let mut got_line_names = 1;
        while !got_slash && !expression.end() {
            let val = current_value(expression)?;
            let op = expression.get_operator();
            match val.get_type() {
                types::CSS_STRING => {
                    if in_line_names {
                        return Err(value_error(&val, caller));
                    }
                    got_line_names = 0;
                }
                types::CSS_BRACKET => {
                    if bracket(&val)?.is_left() {
                        if in_line_names || got_line_names > 2 {
                            return Err(value_error(&val, caller));
                        }
                        in_line_names = true;
                    } else {
                        if !in_line_names {
                            return Err(value_error(&val, caller));
                        }
                        got_line_names += 1;
                        in_line_names = false;
                    }
                }
                types::CSS_SWITCH => got_slash = true,
                types::CSS_IDENT if in_line_names => {}
                _ => parse_track_size(ac, &val, caller)?,
            }
            if op != SPACE {
                return Err(operator_error(op));
            }
            expression.next();
        }
        if got_slash {
            let mut nex = CssExpression::new();
            while !expression.end() {
                let val = current_value(expression)?;
                let op = expression.get_operator();
                nex.add_value(val);
                nex.set_operator(op);
                expression.next();
            }
            parse_explicit_track_list(ac, &mut nex, caller)?;
        }
    }
    Ok(())
}

/// `parseTemplateRows(ac, exp, caller)`.
pub fn parse_template_rows(
    ac: &mut ApplContext,
    exp: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    if exp.get_count() == 1 {
        let val = current_value(exp)?;
        if try_is_ident(&val, "none")? {
            exp.next();
            return Ok(());
        }
    }
    let val = current_value(exp)?;
    if try_is_ident(&val, "subgrid")? {
        return parse_subgrid(ac, exp, caller);
    }
    exp.mark();
    let result = parse_track_list(ac, exp, caller);
    catch_invalid(result, |_| {
        exp.reset();
        parse_auto_track_list(ac, exp, caller)
    })
}

/// `parseSubgrid(ac, exp, caller)`.
pub fn parse_subgrid(
    ac: &mut ApplContext,
    exp: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    let mut in_line_names = false;
    let val = current_value(exp)?;
    let op = exp.get_operator();
    if !try_is_ident(&val, "subgrid")? {
        return Err(value_error(&val, caller));
    }
    if op != SPACE {
        return Err(operator_error(op));
    }
    exp.next();
    while !exp.end() {
        let val = current_value(exp)?;
        let op = exp.get_operator();
        match val.get_type() {
            types::CSS_BRACKET => {
                let b = bracket(&val)?;
                if b.is_left() {
                    if in_line_names {
                        return Err(value_error(&val, caller));
                    }
                    in_line_names = true;
                } else if b.is_right() {
                    if !in_line_names {
                        return Err(value_error(&val, caller));
                    }
                    in_line_names = false;
                }
            }
            types::CSS_IDENT => {
                if !in_line_names {
                    return Err(value_error(&val, caller));
                }
            }
            types::CSS_FUNCTION => {
                if in_line_names {
                    return Err(value_error(&val, caller));
                }
                let function = val.get_function()?;
                if function.get_name() != REPEAT_FUNC {
                    return Err(value_error(&val, caller));
                }
                parse_repeat_function(ac, &function, RepeatType::NameRepeat, caller)?;
            }
            _ => return Err(value_error(&val, caller)),
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        exp.next();
    }
    Ok(())
}

/// `parseTrackList(ac, exp, caller)`.
pub fn parse_track_list(
    ac: &mut ApplContext,
    exp: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    let mut count = 0;
    let mut in_line_names = false;
    let mut got_line_names = false;
    let mut got_size = false;
    while !exp.end() {
        let val = current_value(exp)?;
        let op = exp.get_operator();
        match val.get_type() {
            types::CSS_BRACKET => {
                if bracket(&val)?.is_left() {
                    if in_line_names || got_line_names {
                        return Err(value_error(&val, caller));
                    }
                    in_line_names = true;
                } else {
                    if !in_line_names {
                        return Err(value_error(&val, caller));
                    }
                    got_line_names = true;
                    in_line_names = false;
                }
            }
            types::CSS_IDENT if in_line_names => {}
            types::CSS_FUNCTION if val.get_function()?.get_name() == REPEAT_FUNC => {
                parse_repeat_function(ac, &val.get_function()?, RepeatType::TrackRepeat, caller)?;
                got_line_names = false;
                got_size = true;
            }
            _ => {
                parse_track_size(ac, &val, caller)?;
                got_line_names = false;
                got_size = true;
            }
        }
        count += 1;
        if op != SPACE {
            return Err(operator_error(op));
        }
        exp.next();
    }
    if count == 0 || !got_size {
        return Err(unrecognize());
    }
    Ok(())
}

/// `parseExplicitTrackList(ac, exp, caller)`.
pub fn parse_explicit_track_list(
    ac: &mut ApplContext,
    exp: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    let mut count = 0;
    let mut in_line_names = false;
    let mut got_line_names = false;
    let mut got_size = false;
    while !exp.end() {
        let val = current_value(exp)?;
        let op = exp.get_operator();
        match val.get_type() {
            types::CSS_BRACKET => {
                if bracket(&val)?.is_left() {
                    if in_line_names || got_line_names {
                        return Err(value_error(&val, caller));
                    }
                    in_line_names = true;
                } else {
                    if !in_line_names {
                        return Err(value_error(&val, caller));
                    }
                    got_line_names = true;
                    in_line_names = false;
                }
            }
            types::CSS_IDENT if in_line_names => {}
            _ => {
                parse_track_size(ac, &val, caller)?;
                got_size = true;
                got_line_names = false;
            }
        }
        count += 1;
        if op != SPACE {
            return Err(operator_error(op));
        }
        exp.next();
    }
    if count == 0 || !got_size {
        return Err(unrecognize());
    }
    Ok(())
}

/// `parseAutoTrackList(ac, exp, caller)`.
pub fn parse_auto_track_list(
    ac: &mut ApplContext,
    exp: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    let mut count = 0;
    let mut in_line_names = false;
    let mut got_line_names = false;
    let mut got_auto = false;
    while !exp.end() {
        let val = current_value(exp)?;
        let op = exp.get_operator();
        match val.get_type() {
            types::CSS_BRACKET => {
                if bracket(&val)?.is_left() {
                    if in_line_names || got_line_names {
                        return Err(value_error(&val, caller));
                    }
                    in_line_names = true;
                } else {
                    if !in_line_names {
                        return Err(value_error(&val, caller));
                    }
                    got_line_names = true;
                    in_line_names = false;
                }
            }
            types::CSS_IDENT => {
                if !in_line_names {
                    return Err(value_error(&val, caller));
                }
            }
            types::CSS_FUNCTION if val.get_function()?.get_name() == REPEAT_FUNC => {
                let function = val.get_function()?;
                if got_auto {
                    parse_repeat_function(ac, &function, RepeatType::FixedRepeat, caller)?;
                } else if current_value(function.get_parameters())?.get_type() == types::CSS_IDENT {
                    parse_repeat_function(ac, &function, RepeatType::AutoRepeat, caller)?;
                    got_auto = true;
                } else {
                    parse_repeat_function(ac, &function, RepeatType::FixedRepeat, caller)?;
                }
                got_line_names = false;
            }
            _ => {
                parse_track_size(ac, &val, caller)?;
                got_line_names = false;
            }
        }
        count += 1;
        if op != SPACE {
            return Err(operator_error(op));
        }
        exp.next();
    }
    if count == 0 || !got_auto {
        return Err(unrecognize());
    }
    Ok(())
}

/// `parseRepeatFunction(ac, func, type, caller)`.
pub fn parse_repeat_function(
    ac: &mut ApplContext,
    func: &CssFunction,
    kind: RepeatType,
    caller: &str,
) -> Result<(), InvalidParam> {
    let mut exp = func.get_parameters().clone();
    if exp.get_count() < 2 {
        return Err(unrecognize());
    }
    let mut val = current_value(&exp)?;
    let op = exp.get_operator();
    match val.get_type() {
        types::CSS_IDENT => {
            let id = val.get_ident()?;
            let auto_fill_name =
                kind == RepeatType::NameRepeat && CssIdent::get_ident("auto-fill") == *id;
            if !auto_fill_name
                && (get_allowed_repeat_ident(id).is_none() || kind != RepeatType::AutoRepeat)
            {
                return Err(value_error(&val, caller));
            }
        }
        types::CSS_NUMBER => {
            if kind == RepeatType::AutoRepeat {
                return Err(value_error(&val, caller));
            }
            let v = val.get_checkable_value()?;
            v.check_integer(ac, caller)?;
            v.check_positiveness(ac, caller)?;
        }
        _ => return Err(value_error(&val, caller)),
    }
    if op != COMMA {
        return Err(operator_error(op));
    }
    exp.next();
    let mut got_line_names = false;
    let mut in_line_names = false;
    while !exp.end() {
        val = current_value(&exp)?;
        let op = exp.get_operator();
        match val.get_type() {
            types::CSS_BRACKET => {
                if bracket(&val)?.is_left() {
                    if in_line_names || (got_line_names && kind != RepeatType::NameRepeat) {
                        return Err(value_error(&val, caller));
                    }
                    in_line_names = true;
                } else {
                    if !in_line_names {
                        return Err(value_error(&val, caller));
                    }
                    got_line_names = true;
                    in_line_names = false;
                }
            }
            types::CSS_IDENT if in_line_names => {}
            types::CSS_IDENT | types::CSS_FLEX => {
                if kind == RepeatType::TrackRepeat {
                    parse_track_size(ac, &val, caller)?;
                    got_line_names = false;
                }
                if kind == RepeatType::AutoRepeat {
                    parse_fixed_size(ac, &val, caller)?;
                    got_line_names = false;
                }
            }
            types::CSS_NUMBER | types::CSS_LENGTH | types::CSS_PERCENTAGE | types::CSS_FUNCTION => {
                match kind {
                    RepeatType::AutoRepeat | RepeatType::FixedRepeat => {
                        parse_fixed_size(ac, &val, caller)?
                    }
                    RepeatType::TrackRepeat => parse_track_size(ac, &val, caller)?,
                    RepeatType::NameRepeat => return Err(value_error(&val, caller)),
                }
                got_line_names = false;
            }
            _ => return Err(value_error(&val, caller)),
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        exp.next();
    }
    if in_line_names {
        return Err(value_error(&val, caller));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::{CssNumber, CssString};

    fn ident(s: &str) -> CssValue {
        CssIdent::get_ident(s).into()
    }

    fn number(s: &str) -> CssValue {
        let mut n = CssNumber::new();
        n.set(s, &ApplContext::default()).unwrap();
        n.into()
    }

    #[test]
    fn single_string_ok() {
        let mut s = CssString::new();
        s.set("\"a\"", &ApplContext::default());
        let mut e = CssExpression::new();
        e.add_value(s);
        assert!(parse(&mut ApplContext::default(), &mut e, true).is_ok());
    }

    #[test]
    fn rows_without_slash_unrecognized() {
        let mut e = CssExpression::new();
        e.add_value(ident("auto"));
        e.add_value(ident("auto"));
        let err = parse(&mut ApplContext::default(), &mut e, true).unwrap_err();
        assert_eq!(err.error_type, "unrecognize");
    }

    #[test]
    fn repeat_needs_two_params() {
        let mut params = CssExpression::new();
        params.add_value(number("2"));
        let f = CssFunction::with_name("repeat", params);
        let err = parse_repeat_function(
            &mut ApplContext::default(),
            &f,
            RepeatType::TrackRepeat,
            NAME,
        )
        .unwrap_err();
        assert_eq!(err.error_type, "unrecognize");
    }

    #[test]
    fn auto_repeat_rejects_number() {
        let mut params = CssExpression::new();
        params.add_value(number("2"));
        params.set_operator(COMMA);
        params.add_value(ident("auto"));
        let f = CssFunction::with_name("repeat", params);
        let err = parse_repeat_function(
            &mut ApplContext::default(),
            &f,
            RepeatType::AutoRepeat,
            NAME,
        )
        .unwrap_err();
        assert_eq!(err.error_type, "value");
    }
}
