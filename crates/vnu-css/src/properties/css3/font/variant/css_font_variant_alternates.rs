//! Port of `org.w3c.css.properties.css3.CssFontVariantAlternates`.

use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::{COMMA, SPACE};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "font-variant-alternates";

/// `getAllowedIdent(ident)`: only `historical-forms`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    if CssIdent::get_ident("historical-forms") == *ident {
        return Some("historical-forms");
    }
    None
}

/// `checkFuncExpression(ac, expression, multipleValues)`.
fn check_func_expression(
    expression: &mut CssExpression,
    multiple_values: bool,
) -> Result<(), InvalidParam> {
    if expression.get_count() == 0 || (!multiple_values && expression.get_count() > 1) {
        return Err(unrecognize());
    }
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(value_error(&val, NAME));
        }
        expression.next();
        if !expression.end() && op != COMMA {
            return Err(operator_error(op));
        }
    }
    Ok(())
}

/// Function names in Java check order, with `multipleValues`.
const FUNCTIONS: &[(&str, bool)] = &[
    ("stylistic", false),
    ("styleset", true),
    ("character-variant", true),
    ("swash", false),
    ("ornaments", false),
    ("annotation", false),
];

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 7 {
        return Err(unrecognize());
    }
    let mut hist_value = false;
    let mut seen = [false; 6];
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_IDENT => {
                let ident = val.get_ident()?;
                if CssIdent::is_css_wide(ident) || CssIdent::get_ident("normal") == *ident {
                    if expression.get_count() != 1 {
                        return Err(value_error(&val, NAME));
                    }
                } else {
                    let matched = !hist_value && get_allowed_ident(ident).is_some();
                    if !matched {
                        return Err(value_error(&val, NAME));
                    }
                    hist_value = true;
                }
            }
            types::CSS_FUNCTION => {
                let func = val.get_function()?;
                let funcname = func.get_name().to_lowercase();
                let slot = FUNCTIONS
                    .iter()
                    .position(|(name, _)| *name == funcname)
                    .filter(|&i| !seen[i]);
                let Some(i) = slot else {
                    return Err(value_error(&val, NAME));
                };
                check_func_expression(&mut func.get_parameters().clone(), FUNCTIONS[i].1)?;
                seen[i] = true;
            }
            _ => return Err(value_error(&val, NAME)),
        }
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
    use crate::values::CssFunction;

    fn ident(s: &str) -> CssIdent {
        CssIdent::get_ident(s)
    }

    #[test]
    fn swash_takes_one_ident() {
        let mut params = CssExpression::new();
        params.add_value(ident("a"));
        params.add_value(ident("b"));
        let mut e = CssExpression::new();
        e.add_value(CssFunction::with_name("swash", params));
        let err = parse(&mut ApplContext::default(), &mut e, true).unwrap_err();
        assert_eq!(err.error_type, "unrecognize");
    }

    #[test]
    fn duplicate_function_is_rejected() {
        let mut e = CssExpression::new();
        for _ in 0..2 {
            let mut params = CssExpression::new();
            params.add_value(ident("a"));
            e.add_value(CssFunction::with_name("ornaments", params));
        }
        let err = parse(&mut ApplContext::default(), &mut e, true).unwrap_err();
        assert_eq!(err.error_type, "value");
    }
}
