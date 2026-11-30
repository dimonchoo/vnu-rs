//! Port of `org.w3c.css.properties.css3.CssPerspectiveOrigin`.

use crate::properties::common::{current_value, find_ident};
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, CssValue, types};

pub const NAME: &str = "perspective-origin";

pub const ALLOWED_VALUES: &[&str] = &["top", "bottom", "left", "right", "center"];

/// `getMatchingIdent(ident)`.
pub fn get_matching_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

/// `isVerticalIdent(ident)`.
pub fn is_vertical_ident(ident: &CssIdent) -> bool {
    CssIdent::get_ident("top") == *ident || CssIdent::get_ident("bottom") == *ident
}

/// `isHorizontalIdent(ident)`.
pub fn is_horizontal_ident(ident: &CssIdent) -> bool {
    CssIdent::get_ident("left") == *ident || CssIdent::get_ident("right") == *ident
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    let mut values = Vec::new();
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() == types::CSS_IDENT && CssIdent::is_css_wide(val.get_ident()?) {
            if expression.get_count() > 1 {
                return Err(value_error(&val, NAME));
            }
            expression.next();
            return Ok(());
        }
        values.push(val);
        expression.next();
        if op != SPACE {
            return Err(operator_error(op));
        }
    }
    parse_perspective_origin(ac, &values, NAME)
}

/// `parsePerspectiveOrigin(ac, values, caller)`.
pub fn parse_perspective_origin(
    ac: &mut ApplContext,
    values: &[CssValue],
    caller: &str,
) -> Result<(), InvalidParam> {
    let nb_values = values.len();
    if nb_values > 2 || nb_values == 0 {
        return Err(unrecognize());
    }
    let mut nb_keyword = 0;
    for a_value in values {
        match a_value.get_type() {
            types::CSS_NUMBER => a_value
                .get_checkable_value()?
                .check_equals_zero(ac, caller)?,
            types::CSS_LENGTH | types::CSS_PERCENTAGE => {}
            types::CSS_IDENT => nb_keyword += 1,
            _ => return Err(value_error(a_value, caller)),
        }
    }
    if nb_keyword > 0 && nb_values == 2 {
        let (mut gothorizontal, mut gotvertical) = (false, false);
        if values[0].get_type() == types::CSS_IDENT {
            let id = values[0].get_ident()?;
            gothorizontal = is_horizontal_ident(id);
            if !gothorizontal {
                gotvertical = is_vertical_ident(id);
            }
        }
        if values[1].get_type() == types::CSS_IDENT {
            let id = values[1].get_ident()?;
            if (gothorizontal && is_horizontal_ident(id)) || (gotvertical && is_vertical_ident(id))
            {
                return Err(value_error(id, caller));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::CssLength;

    fn expr(vals: Vec<CssValue>) -> CssExpression {
        let mut e = CssExpression::new();
        for v in vals {
            e.add_value(v);
        }
        e.starts();
        e
    }

    fn id(s: &str) -> CssValue {
        CssIdent::get_ident(s).into()
    }

    #[test]
    fn axes() {
        let mut ac = ApplContext::default();
        assert!(parse(&mut ac, &mut expr(vec![id("left"), id("top")]), true).is_ok());
        assert!(
            parse(
                &mut ac,
                &mut expr(vec![CssLength::new().into(), id("top")]),
                true
            )
            .is_ok()
        );
        let e = parse(&mut ac, &mut expr(vec![id("left"), id("right")]), true).unwrap_err();
        assert_eq!(e.error_type, "value");
        let e = parse(&mut ac, &mut expr(vec![id("inherit"), id("top")]), true).unwrap_err();
        assert_eq!(e.error_type, "value");
    }
}
