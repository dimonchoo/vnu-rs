//! Port of `org.w3c.css.properties.css3.fontpalettevalues.CssFontFamily`.

use crate::properties::common::{current_value, operator_error, value_error};
use crate::properties::css3::font::css_font_family::get_generic_font_name;
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::{COMMA, SPACE};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "font-family";

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    while !expression.end() {
        let mut val = current_value(expression)?;
        let mut op = expression.get_operator();
        match val.get_type() {
            types::CSS_STRING => {}
            types::CSS_IDENT => {
                let mut idval: Vec<CssIdent> = vec![val.get_ident()?.clone()];
                while op == SPACE && expression.get_remaining_count() > 1 {
                    expression.next();
                    op = expression.get_operator();
                    val = current_value(expression)?;
                    if val.get_type() != types::CSS_IDENT {
                        return Err(value_error(&val, NAME));
                    }
                    idval.push(val.get_ident()?.clone());
                }
                check_expression(&idval)?;
            }
            _ => return Err(value_error(&val, NAME)),
        }
        expression.next();
        if !expression.end() && op != COMMA {
            return Err(operator_error(op));
        }
    }
    Ok(())
}

/// `checkExpression(ac, values)`: several idents make a quoted name (Java
/// warns); a single one must not be a generic family.
fn check_expression(values: &[CssIdent]) -> Result<(), InvalidParam> {
    if values.len() > 1 {
        return Ok(());
    }
    let val = &values[0];
    if get_generic_font_name(val).is_some() {
        return Err(value_error(val, NAME));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::CssString;

    fn run(vals: Vec<crate::values::CssValue>, ops: &[char]) -> Result<(), InvalidParam> {
        let mut e = CssExpression::new();
        for (i, v) in vals.into_iter().enumerate() {
            e.add_value(v);
            if let Some(op) = ops.get(i) {
                e.set_operator(*op);
            }
        }
        parse(&mut ApplContext::default(), &mut e, true)
    }

    #[test]
    fn names_and_generics() {
        let id = |s: &str| CssIdent::get_ident(s).into();
        assert!(run(vec![id("Foo"), id("Bar")], &[SPACE]).is_ok());
        assert!(
            run(
                vec![CssString::with_value("\"x\"").into(), id("y")],
                &[COMMA]
            )
            .is_ok()
        );
        assert_eq!(
            run(vec![id("serif")], &[]).unwrap_err(),
            value_error(&"serif", NAME)
        );
    }
}
