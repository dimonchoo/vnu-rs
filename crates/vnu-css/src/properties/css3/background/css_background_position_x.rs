//! Port of `org.w3c.css.properties.css3.CssBackgroundPositionX`.

use crate::properties::common::{current_value, find_ident};
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::{COMMA, SPACE};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "background-position-x";

/// `CssBackgroundPositionX.allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["left", "right", "x-start", "x-end"];

/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

/// `new CssBackgroundPositionX(ac, expression, check)`.
pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    parse_axis(ac, expression, ALLOWED_VALUES, NAME)
}

/// `checkBackgroundPositionXLayer(ac, expression, caller)`.
pub fn check_background_position_x_layer(
    ac: &ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    check_axis_layer(ac, expression, ALLOWED_VALUES, caller)
}

/// The constructor shared by `background-position-x` and `-y`; they differ
/// only in their allowed keywords.
pub fn parse_axis(
    ac: &ApplContext,
    expression: &mut CssExpression,
    allowed: &[&'static str],
    caller: &str,
) -> Result<(), InvalidParam> {
    let mut nex = CssExpression::new();
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() == types::CSS_IDENT && CssIdent::is_css_wide(val.get_ident()?) {
            if expression.get_count() > 1 {
                return Err(unrecognize());
            }
            expression.next();
            continue;
        }
        nex.add_value(val);
        if op == COMMA {
            check_axis_layer(ac, &mut nex, allowed, caller)?;
            nex = CssExpression::new();
        } else if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    if nex.get_count() != 0 {
        check_axis_layer(ac, &mut nex, allowed, caller)?;
    }
    Ok(())
}

/// `checkBackgroundPosition[XY]Layer`: one layer, with the axis keywords.
pub fn check_axis_layer(
    ac: &ApplContext,
    expression: &mut CssExpression,
    allowed: &[&'static str],
    caller: &str,
) -> Result<(), InvalidParam> {
    let mut got_ident = false;
    let mut got_center = false;
    let mut got_lp = false;
    if expression.get_count() > 2 {
        return Err(unrecognize());
    }
    while !expression.end() {
        let val = current_value(expression)?;
        match val.get_type() {
            types::CSS_NUMBER | types::CSS_LENGTH | types::CSS_PERCENTAGE => {
                if val.get_type() == types::CSS_NUMBER {
                    if got_lp {
                        return Err(value_error(&val, caller));
                    }
                    val.get_checkable_value()?.check_equals_zero(ac, caller)?;
                }
                got_lp = true;
            }
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if *id == CssIdent::get_ident("center") && !got_center && !got_ident && !got_lp {
                    got_center = true;
                } else if find_ident(id, allowed).is_some() && !got_ident && !got_lp {
                    got_ident = true;
                } else {
                    return Err(value_error(&val, caller));
                }
            }
            _ => return Err(value_error(&val, caller)),
        }
        expression.next();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::{CssLength, CssNumber};

    fn id(s: &str) -> CssIdent {
        CssIdent::get_ident(s)
    }

    #[test]
    fn layers() {
        let mut ac = ApplContext::default();
        let mut e = CssExpression::new();
        e.add_value(id("center"));
        e.set_operator(COMMA);
        e.add_value(id("left"));
        e.add_value(CssLength::new());
        assert!(parse(&mut ac, &mut e, true).is_ok());

        let mut e = CssExpression::new();
        e.add_value(id("top"));
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "value"
        );

        let mut e = CssExpression::new();
        e.add_value(CssLength::new());
        e.add_value(id("left"));
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "value"
        );

        let mut e = CssExpression::new();
        e.add_value(CssLength::new());
        e.add_value(CssNumber::new());
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "value"
        );

        let mut e = CssExpression::new();
        e.add_value(id("inherit"));
        e.add_value(id("left"));
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "unrecognize"
        );
    }
}
