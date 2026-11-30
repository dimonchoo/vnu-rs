//! Port of `org.w3c.css.properties.css3.CssGrid`.

use super::css_grid_auto_rows::parse_track_size;
use super::css_grid_template::{parse_grid_template, parse_template_rows};
use crate::properties::common::{current_value, operator_error, try_is_ident, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "grid";

/// `auto_flow`.
pub const AUTO_FLOW: &str = "auto-flow";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    let mut got_auto_flow = false;
    let mut got_switch = false;
    let mut auto_flow_first = false;
    expression.mark();
    while !(expression.end() || (got_auto_flow && got_switch)) {
        let val = current_value(expression)?;
        if val.get_type() == types::CSS_SWITCH {
            got_switch = true;
            if got_auto_flow {
                auto_flow_first = true;
            }
        } else if val.get_type() == types::CSS_IDENT && !got_auto_flow {
            got_auto_flow = try_is_ident(&val, AUTO_FLOW)?;
        }
        expression.next();
    }
    expression.reset();
    if got_auto_flow && !got_switch {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    if !got_auto_flow {
        if let Some(val) = expression.get_value()
            && expression.get_count() == 1
            && val.get_type() == types::CSS_IDENT
            && CssIdent::is_css_wide(val.get_ident()?)
        {
            expression.next();
            return Ok(());
        }
        return parse_grid_template(ac, expression, NAME);
    }
    if auto_flow_first {
        parse_auto_flow_first(ac, expression)
    } else {
        parse_auto_flow_last(ac, expression)
    }
}

/// `auto-flow && dense? <'grid-auto-rows'>? / <'grid-template-columns'>`.
fn parse_auto_flow_first(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
) -> Result<(), InvalidParam> {
    let val = current_value(expression)?;
    let op = expression.get_operator();
    if val.get_type() != types::CSS_IDENT {
        return Err(value_error(&val, NAME));
    }
    if try_is_ident(&val, AUTO_FLOW)? {
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if try_is_ident(&val, "dense")? {
            if op != SPACE {
                return Err(operator_error(op));
            }
            expression.next();
        }
    } else if try_is_ident(&val, "dense")? {
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if !try_is_ident(&val, AUTO_FLOW)? {
            return Err(value_error(&val, NAME));
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    } else {
        return Err(value_error(&val, NAME));
    }
    loop {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        let is_switch = val.get_type() == types::CSS_SWITCH;
        if !is_switch {
            parse_track_size(ac, &val, NAME)?;
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
        if is_switch {
            break;
        }
    }
    parse_template_rows(ac, expression, NAME)
}

/// `<'grid-template-rows'> / auto-flow && dense? <'grid-auto-columns'>?`.
fn parse_auto_flow_last(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
) -> Result<(), InvalidParam> {
    let mut exp = CssExpression::new();
    loop {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        let is_switch = val.get_type() == types::CSS_SWITCH;
        if !is_switch {
            exp.add_value(val);
            exp.set_operator(op);
        }
        expression.next();
        if is_switch {
            break;
        }
    }
    parse_template_rows(ac, &mut exp, NAME)?;
    let val = current_value(expression)?;
    let op = expression.get_operator();
    if val.get_type() != types::CSS_IDENT {
        return Err(value_error(&val, NAME));
    }
    if try_is_ident(&val, AUTO_FLOW)? {
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
        if !expression.end() {
            let val = current_value(expression)?;
            let op = expression.get_operator();
            if try_is_ident(&val, "dense")? {
                if op != SPACE {
                    return Err(operator_error(op));
                }
                expression.next();
            }
        }
    } else if try_is_ident(&val, "dense")? {
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
        if expression.end() {
            return Err(value_error(&val, NAME));
        }
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if !try_is_ident(&val, AUTO_FLOW)? {
            return Err(value_error(&val, NAME));
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    } else {
        return Err(value_error(&val, NAME));
    }
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        parse_track_size(ac, &val, NAME)?;
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::CssValue;

    fn ident(s: &str) -> CssValue {
        CssIdent::get_ident(s).into()
    }

    #[test]
    fn auto_flow_without_slash() {
        let mut e = CssExpression::new();
        e.add_value(ident("auto-flow"));
        e.add_value(ident("dense"));
        let err = parse(&mut ApplContext::default(), &mut e, true).unwrap_err();
        assert_eq!(err.error_type, "unrecognize");
    }

    #[test]
    fn css_wide_alone() {
        let mut e = CssExpression::new();
        e.add_value(ident("inherit"));
        assert!(parse(&mut ApplContext::default(), &mut e, true).is_ok());
    }
}
