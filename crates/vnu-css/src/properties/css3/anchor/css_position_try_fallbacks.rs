//! Port of `org.w3c.css.properties.css3.CssPositionTryFallbacks`.

use super::css_position_area::{is_area_keyword, parse_position_area};
use crate::properties::common::{current_value, find_ident};
use crate::properties::common::{operator_error, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::{COMMA, SPACE};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "position-try-fallbacks";

/// `tryTactics`.
pub const TRY_TACTICS: &[&str] = &[
    "flip-block",
    "flip-inline",
    "flip-start",
    "flip-x",
    "flip-y",
];

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    let val = current_value(expression)?;
    if val.get_type() == types::CSS_IDENT {
        let id = val.get_ident()?;
        if CssIdent::is_css_wide(id) || CssIdent::get_ident("none") == *id {
            expression.next();
            if !expression.end() {
                return Err(value_error(&val, NAME));
            }
            return Ok(());
        }
    }
    let mut fallback: Option<CssExpression> = None;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        let f = fallback.get_or_insert_with(CssExpression::new);
        f.add_value(val);
        f.set_operator(op);
        expression.next();
        if !expression.end() {
            if op == COMMA {
                f.set_operator(SPACE);
                if let Some(mut f) = fallback.take() {
                    parse_fallback(ac, &mut f)?;
                }
            } else if op != SPACE {
                return Err(operator_error(op));
            }
        }
    }
    if let Some(mut f) = fallback {
        parse_fallback(ac, &mut f)?;
    }
    Ok(())
}

/// `parseFallback(ac, fallback)`: a position-area, or a dashed name plus try
/// tactics (each at most once).
fn parse_fallback(ac: &mut ApplContext, fallback: &mut CssExpression) -> Result<(), InvalidParam> {
    let val = current_value(fallback)?;
    if val.get_type() == types::CSS_IDENT && is_area_keyword(val.get_ident()?) {
        parse_position_area(ac, fallback, NAME)?;
        return Ok(());
    }
    let mut tactics: Vec<CssIdent> = Vec::new();
    let mut got_name = false;
    while !fallback.end() {
        let val = current_value(fallback)?;
        if val.get_type() == types::CSS_DASHED_IDENT && !got_name {
            got_name = true;
        } else if val.get_type() == types::CSS_IDENT
            && find_ident(val.get_ident()?, TRY_TACTICS).is_some()
            && !tactics.contains(val.get_ident()?)
        {
            tactics.push(val.get_ident()?.clone());
        } else {
            return Err(value_error(&val, NAME));
        }
        fallback.next();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::CssDashedIdent;

    #[test]
    fn tactics_and_areas() {
        let mut ac = ApplContext::default();
        let mut e = CssExpression::new();
        e.add_value(CssIdent::get_ident("flip-x"));
        e.add_value(CssIdent::get_ident("flip-y"));
        e.set_operator(COMMA);
        e.add_value(CssIdent::get_ident("top"));
        assert!(parse(&mut ac, &mut e, true).is_ok());

        let mut e = CssExpression::new();
        e.add_value(CssIdent::get_ident("flip-x"));
        e.add_value(CssIdent::get_ident("flip-x"));
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "value"
        );

        let mut e = CssExpression::new();
        e.add_value(CssDashedIdent::with_value("--a"));
        e.add_value(CssIdent::get_ident("flip-block"));
        assert!(parse(&mut ac, &mut e, true).is_ok());
    }
}
