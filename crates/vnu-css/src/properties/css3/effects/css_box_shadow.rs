//! Port of `org.w3c.css.properties.css3.CssBoxShadow`.

use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::{COMMA, SPACE};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "box-shadow";

/// `new CssBoxShadow(ac, expression, check)`: `none` or a comma separated
/// list of shadows.
pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if expression.get_count() == 1 {
        let val = current_value(expression)?;
        if val.get_type() == types::CSS_IDENT {
            let id = val.get_ident()?;
            if CssIdent::is_css_wide(id) || CssIdent::get_ident("none") == *id {
                expression.next();
                return Ok(());
            }
        }
        return Err(value_error(&val, NAME));
    }
    let mut single_layer: Option<CssExpression> = None;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        let layer = single_layer.get_or_insert_with(CssExpression::new);
        layer.add_value(val);
        layer.set_operator(op);
        expression.next();
        if !expression.end() {
            if op == COMMA {
                layer.set_operator(SPACE);
                check_layer(ac, layer, check)?;
                single_layer = None;
            } else if op != SPACE {
                return Err(operator_error(op));
            }
        }
    }
    if let Some(layer) = &mut single_layer {
        check_layer(ac, layer, check)?;
    }
    Ok(())
}

/// `check(ac, expression, check)`: one shadow, `inset? && <length>{2,4} &&
/// <color>?`.
pub fn check_layer(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 6 {
        return Err(unrecognize());
    }
    let mut length_ok = true;
    let mut got_length = 0;
    let mut got_color = false;
    let mut got_shadow_mod = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        let mut is_color = false;
        match val.get_type() {
            types::CSS_NUMBER | types::CSS_LENGTH => {
                if val.get_type() == types::CSS_NUMBER {
                    val.get_checkable_value()?.check_equals_zero(ac, NAME)?;
                }
                if !length_ok {
                    return Err(value_error(&val, NAME));
                }
                got_length += 1;
                match got_length {
                    1 | 2 | 4 => {}
                    3 => val.get_checkable_value()?.check_positiveness(ac, NAME)?,
                    _ => return Err(value_error(&val, NAME)),
                }
            }
            types::CSS_IDENT => {
                if got_length != 0 {
                    length_ok = false;
                }
                let id = val.get_ident()?;
                if CssIdent::is_css_wide(id) {
                    return Err(value_error(&val, NAME));
                }
                if CssIdent::get_ident("inset") == *id && !got_shadow_mod {
                    got_shadow_mod = true;
                } else {
                    is_color = true;
                }
            }
            types::CSS_HASH_IDENT | types::CSS_COLOR | types::CSS_FUNCTION => is_color = true,
            _ => return Err(value_error(&val, NAME)),
        }
        if is_color {
            if got_color {
                return Err(value_error(&val, NAME));
            }
            if got_length != 0 {
                length_ok = false;
            }
            let mut exp = CssExpression::new();
            exp.add_value(val.clone());
            crate::properties::css3::color::css_color::parse(ac, &mut exp, check)?;
            got_color = true;
        }
        if op != SPACE {
            return Err(InvalidParam::new("operator", &[&val.to_string(), NAME]));
        }
        expression.next();
    }
    if got_length < 2 {
        return Err(unrecognize());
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
        e.add_value(id("inset"));
        e.add_value(CssLength::new());
        e.add_value(CssLength::new());
        e.add_value(id("red"));
        e.set_operator(COMMA);
        e.add_value(CssNumber::new());
        e.add_value(CssNumber::new());
        assert!(parse(&mut ac, &mut e, true).is_ok());
    }

    #[test]
    fn one_length_only() {
        let mut ac = ApplContext::default();
        let mut e = CssExpression::new();
        e.add_value(CssLength::new());
        e.add_value(id("red"));
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "unrecognize"
        );
    }

    #[test]
    fn length_after_color() {
        let mut ac = ApplContext::default();
        let mut e = CssExpression::new();
        e.add_value(CssLength::new());
        e.add_value(id("red"));
        e.add_value(CssLength::new());
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "value"
        );
    }

    #[test]
    fn single_value() {
        let mut ac = ApplContext::default();
        let mut e = CssExpression::new();
        e.add_value(id("none"));
        assert!(parse(&mut ac, &mut e, true).is_ok());
        let mut e = CssExpression::new();
        e.add_value(CssLength::new());
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "value"
        );
    }
}
