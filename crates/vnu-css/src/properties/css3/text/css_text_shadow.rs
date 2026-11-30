//! Port of `org.w3c.css.properties.css3.CssTextShadow`.

use crate::properties::common::current_value;
use crate::properties::css3::color::css_color;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{
    CssExpression, CssIdent, CssValue,
    operator::{COMMA, SPACE},
    types,
};

pub const NAME: &str = "text-shadow";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    let mut single_expr: Option<CssExpression> = None;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() == types::CSS_IDENT {
            let id = val.get_ident()?;
            if CssIdent::get_ident("none") == *id || CssIdent::is_css_wide(id) {
                if expression.get_count() > 1 {
                    return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
                }
                expression.next();
                return Ok(());
            }
        }
        let single = single_expr.get_or_insert_with(CssExpression::new);
        single.add_value(val);
        single.set_operator(op);
        expression.next();
        if !expression.end() {
            if op == COMMA {
                if let Some(mut single) = single_expr.take() {
                    single.set_operator(SPACE);
                    check_shadow(ac, &mut single)?;
                }
            } else if op != SPACE {
                return Err(InvalidParam::new("operator", &[&op.to_string()]));
            }
        }
    }
    if let Some(mut single) = single_expr {
        check_shadow(ac, &mut single)?;
    }
    Ok(())
}

/// `check(ac, exp)`: one shadow, two or three lengths and an optional color.
fn check_shadow(ac: &mut ApplContext, exp: &mut CssExpression) -> Result<(), InvalidParam> {
    let count = exp.get_count();
    if !(2..=4).contains(&count) {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut values: Vec<CssValue> = Vec::with_capacity(4);
    let mut got_color = false;
    while !exp.end() {
        let mut val = current_value(exp)?;
        if val.get_type() == types::CSS_NUMBER {
            val = val.get_length()?.into();
        }
        if val.get_type() == types::CSS_LENGTH {
            values.push(val);
            exp.next();
        } else {
            if got_color {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
            css_color::parse(ac, exp, false)?;
            got_color = true;
            if !values.is_empty() && exp.get_remaining_count() != 0 {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
        }
    }
    if values.len() == 3 {
        values[2]
            .get_checkable_value()?
            .check_positiveness(ac, NAME)?;
    }
    if !(2..=3).contains(&values.len()) {
        let list: Vec<String> = values.iter().map(|v| v.to_string()).collect();
        return Err(InvalidParam::new("value", &[&list.join(" "), NAME]));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::{CssLength, CssNumber};

    fn px(n: f64) -> CssValue {
        let mut l = CssLength::new();
        l.set(&format!("{n}px"), &ApplContext::default()).unwrap();
        l.into()
    }

    fn run(values: Vec<(CssValue, char)>) -> Result<(), InvalidParam> {
        let mut e = CssExpression::new();
        for (v, op) in values {
            e.add_value(v);
            e.set_operator(op);
        }
        parse(&mut ApplContext::default(), &mut e, true)
    }

    fn red() -> CssValue {
        CssIdent::get_ident("red").into()
    }

    #[test]
    fn shadows() {
        assert!(run(vec![(px(1.0), SPACE), (px(1.0), SPACE), (red(), SPACE)]).is_ok());
        let two = vec![
            (px(1.0), SPACE),
            (px(1.0), COMMA),
            (CssNumber::new().into(), SPACE),
            (px(2.0), SPACE),
        ];
        assert!(run(two).is_ok());
        let e = run(vec![(px(1.0), SPACE), (red(), SPACE), (px(1.0), SPACE)]).unwrap_err();
        assert_eq!(e.error_type, "value");
        let e = run(vec![(px(1.0), SPACE), (px(1.0), SPACE), (px(-2.0), SPACE)]).unwrap_err();
        assert_eq!(e.error_type, "negative-value");
        let e = run(vec![(red(), SPACE), (px(1.0), SPACE)]).unwrap_err();
        assert_eq!(e.error_type, "value");
    }
}
