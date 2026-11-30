//! Port of `org.w3c.css.properties.paged.Page`.

use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, CssValue};

pub const NAME: &str = "page";

/// `auto`, or a page name with an optional pseudo-page identifier.
pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    let op = expression.get_operator();
    match &val {
        CssValue::Ident(id) if *id == CssIdent::get_ident("auto") => {
            if expression.get_count() > 1 {
                return Err(unrecognize());
            }
            expression.next();
        }
        // `val instanceof CssIdent`.
        CssValue::Ident(_) => {
            expression.next();
            if !expression.end() {
                let val = current_value(expression)?;
                if op == SPACE && matches!(val, CssValue::Ident(_)) {
                    expression.next();
                    return Ok(());
                }
                return Err(value_error(&val, NAME));
            }
        }
        _ => return Err(value_error(&val, NAME)),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expr(idents: &[&str]) -> CssExpression {
        let mut e = CssExpression::new();
        for s in idents {
            e.add_value(CssIdent::get_ident(s));
        }
        e
    }

    #[test]
    fn page_values() {
        let mut ac = ApplContext::default();
        assert!(parse(&mut ac, &mut expr(&["auto"]), true).is_ok());
        assert!(parse(&mut ac, &mut expr(&["foo", "bar"]), true).is_ok());
        let e = parse(&mut ac, &mut expr(&["auto", "bar"]), true).unwrap_err();
        assert_eq!(e.error_type, "unrecognize");
        let e = parse(&mut ac, &mut expr(&["a", "b", "c"]), true).unwrap_err();
        assert_eq!(e.error_type, "unrecognize");
        let mut e = CssExpression::new();
        e.add_value(crate::values::CssNumber::with_float(1.0));
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "value"
        );
    }
}
