//! Port of `org.w3c.css.properties.css3.CssBorderImage`.

use super::{
    css_border_image_outset, css_border_image_repeat, css_border_image_slice,
    css_border_image_source, css_border_image_width,
};
use crate::properties::common::null_pointer;
use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, CssValue, types};

pub const NAME: &str = "border-image";

/// Which longhands the shorthand has set so far.
#[derive(Default)]
struct Seen {
    source: bool,
    slice: bool,
    width: bool,
    outset: bool,
    repeat: bool,
}

impl Seen {
    /// `(state == 1 && width == null) || (state == 2 && outset == null)`.
    fn missing(&self, state: u8) -> bool {
        (state == 1 && !self.width) || (state == 2 && !self.outset)
    }
}

/// `new CssBorderImage(ac, expression, check)`: `<source> || <slice> [ /
/// <width> | / <width>? / <outset> ]? || <repeat>`.
pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let mut state: u8 = 0;
    let mut seen = Seen::default();
    let mut last: Option<CssValue> = None;
    while !expression.end() {
        let val = current_value(expression)?;
        last = Some(val.clone());
        let mut op = expression.get_operator();
        let err = || value_error(&val, NAME);
        match val.get_type() {
            types::CSS_URL | types::CSS_IMAGE => {
                if seen.source {
                    return Err(unrecognize());
                }
                if state > 0 && (!seen.slice || seen.missing(state)) {
                    return Err(err());
                }
                css_border_image_source::parse(ac, expression, false)?;
                seen.source = true;
                state = 0;
                op = expression.get_operator();
            }
            types::CSS_SWITCH => {
                state += 1;
                if !seen.slice || state > 2 {
                    return Err(err());
                }
                expression.next();
            }
            types::CSS_IDENT => {
                let id = val.get_ident()?.clone();
                if CssIdent::is_css_wide(&id) {
                    if expression.get_count() > 1 {
                        return Err(unrecognize());
                    }
                    expression.next();
                } else {
                    parse_ident(ac, expression, check, &id, &mut state, &mut seen, &val)?;
                }
            }
            types::CSS_PERCENTAGE => match state {
                0 => parse_slice(ac, expression, check, &mut seen, &val)?,
                1 => parse_width(ac, expression, check, &mut seen, &val)?,
                _ => return Err(err()),
            },
            types::CSS_LENGTH => match state {
                0 => return Err(err()),
                1 => parse_width(ac, expression, check, &mut seen, &val)?,
                _ => parse_outset(ac, expression, check, &mut seen, &val)?,
            },
            types::CSS_NUMBER => match state {
                0 => parse_slice(ac, expression, check, &mut seen, &val)?,
                1 => parse_width(ac, expression, check, &mut seen, &val)?,
                _ => parse_outset(ac, expression, check, &mut seen, &val)?,
            },
            _ => return Err(err()),
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
    }
    match last {
        None => Err(null_pointer()),
        Some(val) if val.get_type() == types::CSS_SWITCH => Err(value_error(&val, NAME)),
        Some(_) => Ok(()),
    }
}

/// The `CSS_IDENT` branch of the constructor's state machine.
fn parse_ident(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
    id: &CssIdent,
    state: &mut u8,
    seen: &mut Seen,
    val: &CssValue,
) -> Result<(), InvalidParam> {
    if *state == 0 {
        if css_border_image_slice::is_matching_ident(id) {
            return parse_slice(ac, expression, check, seen, val);
        }
        if let Some(mut newexp) = get_repeat_expression(expression)? {
            if seen.repeat {
                return Err(value_error(val, NAME));
            }
            css_border_image_repeat::parse(ac, &mut newexp, check)?;
            seen.repeat = true;
            return Ok(());
        }
        if css_border_image_source::is_matching_ident(id) {
            if seen.source {
                return Err(value_error(val, NAME));
            }
            css_border_image_source::parse(ac, expression, false)?;
            seen.source = true;
            return Ok(());
        }
        return Err(value_error(val, NAME));
    }
    if *state == 1 && css_border_image_width::is_matching_ident(id) {
        return parse_width(ac, expression, check, seen, val);
    }
    // `case 2`, also reached from `case 1` by fall-through.
    if let Some(mut newexp) = get_repeat_expression(expression)? {
        if seen.repeat || seen.missing(*state) {
            return Err(value_error(val, NAME));
        }
        css_border_image_repeat::parse(ac, &mut newexp, check)?;
        seen.repeat = true;
        *state = 0;
        return Ok(());
    }
    if css_border_image_source::is_matching_ident(id) {
        if seen.source || seen.missing(*state) {
            return Err(value_error(val, NAME));
        }
        css_border_image_source::parse(ac, expression, false)?;
        seen.source = true;
        *state = 0;
        return Ok(());
    }
    Err(value_error(val, NAME))
}

fn parse_slice(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
    seen: &mut Seen,
    val: &CssValue,
) -> Result<(), InvalidParam> {
    if seen.slice {
        return Err(value_error(val, NAME));
    }
    let mut newexp = get_slice_expression(expression)?;
    css_border_image_slice::parse(ac, &mut newexp, check)?;
    seen.slice = true;
    Ok(())
}

fn parse_width(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
    seen: &mut Seen,
    val: &CssValue,
) -> Result<(), InvalidParam> {
    if seen.width {
        return Err(value_error(val, NAME));
    }
    let mut newexp = get_width_expression(expression)?;
    css_border_image_width::parse(ac, &mut newexp, check)?;
    seen.width = true;
    Ok(())
}

fn parse_outset(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
    seen: &mut Seen,
    val: &CssValue,
) -> Result<(), InvalidParam> {
    if seen.outset {
        return Err(value_error(val, NAME));
    }
    let mut newexp = get_outset_expression(expression)?;
    css_border_image_outset::parse(ac, &mut newexp, check)?;
    seen.outset = true;
    Ok(())
}

/// `true` when `val` is an ident accepted by `border-image-repeat`.
fn is_repeat_ident(val: &CssValue) -> Result<bool, InvalidParam> {
    Ok(val.get_type() == types::CSS_IDENT
        && css_border_image_repeat::get_matching_ident(val.get_ident()?).is_some())
}

/// `getRepeatExpression(ac, expression)`: one or two repeat keywords, or
/// `None` when the current value is not one.
fn get_repeat_expression(
    expression: &mut CssExpression,
) -> Result<Option<CssExpression>, InvalidParam> {
    let val = current_value(expression)?;
    let op = expression.get_operator();
    if !is_repeat_ident(&val)? {
        return Ok(None);
    }
    let mut exp = CssExpression::new();
    exp.add_value(val);
    expression.next();
    if !expression.end() && op == SPACE {
        let val = current_value(expression)?;
        if is_repeat_ident(&val)? {
            exp.add_value(val);
            expression.next();
        }
    }
    Ok(Some(exp))
}

/// Shared loop of `getSliceExpression`, `getWidthExpression` and
/// `getOutsetExpression`: take up to `max` values while `accept` holds.
fn take_values(
    expression: &mut CssExpression,
    max: usize,
    accept: impl Fn(&CssValue) -> Result<bool, InvalidParam>,
) -> Result<CssExpression, InvalidParam> {
    let mut exp = CssExpression::new();
    while exp.get_count() < max && !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if !accept(&val)? {
            return Ok(exp);
        }
        exp.add_value(val);
        expression.next();
        if op != SPACE {
            return Ok(exp);
        }
    }
    Ok(exp)
}

/// `getSliceExpression(ac, expression)`.
fn get_slice_expression(expression: &mut CssExpression) -> Result<CssExpression, InvalidParam> {
    take_values(expression, 5, |val| {
        Ok(match val.get_type() {
            types::CSS_NUMBER | types::CSS_PERCENTAGE => true,
            types::CSS_IDENT => css_border_image_slice::is_matching_ident(val.get_ident()?),
            _ => false,
        })
    })
}

/// `getWidthExpression(ac, expression)`.
fn get_width_expression(expression: &mut CssExpression) -> Result<CssExpression, InvalidParam> {
    take_values(expression, 4, |val| {
        Ok(match val.get_type() {
            types::CSS_LENGTH | types::CSS_NUMBER | types::CSS_PERCENTAGE => true,
            types::CSS_IDENT => css_border_image_width::is_matching_ident(val.get_ident()?),
            _ => false,
        })
    })
}

/// `getOutsetExpression(ac, expression)`.
fn get_outset_expression(expression: &mut CssExpression) -> Result<CssExpression, InvalidParam> {
    take_values(expression, 4, |val| {
        Ok(matches!(
            val.get_type(),
            types::CSS_LENGTH | types::CSS_NUMBER
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::{CssNumber, CssSwitch};

    fn id(s: &str) -> CssIdent {
        CssIdent::get_ident(s)
    }

    #[test]
    fn slice_width_outset_repeat() {
        let mut ac = ApplContext::default();
        let mut e = CssExpression::new();
        e.add_value(CssNumber::new());
        e.add_value(CssSwitch::new());
        e.add_value(CssNumber::new());
        e.add_value(CssSwitch::new());
        e.add_value(CssNumber::new());
        e.add_value(id("round"));
        e.add_value(id("space"));
        assert!(parse(&mut ac, &mut e, true).is_ok());
    }

    #[test]
    fn switch_without_slice() {
        let mut ac = ApplContext::default();
        let mut e = CssExpression::new();
        e.add_value(id("round"));
        e.add_value(CssSwitch::new());
        e.add_value(CssNumber::new());
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "value"
        );
    }

    #[test]
    fn trailing_switch() {
        let mut ac = ApplContext::default();
        let mut e = CssExpression::new();
        e.add_value(CssNumber::new());
        e.add_value(CssSwitch::new());
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "value"
        );
    }

    #[test]
    fn two_repeats_groups() {
        let mut ac = ApplContext::default();
        let mut e = CssExpression::new();
        e.add_value(id("round"));
        e.add_value(id("none"));
        e.add_value(id("space"));
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "value"
        );
    }
}
