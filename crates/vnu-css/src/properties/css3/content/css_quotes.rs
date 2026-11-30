//! Port of `org.w3c.css.properties.css3.CssQuotes`.

use crate::properties::common::current_value;
use crate::properties::common::{operator_error, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "quotes";

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    if expression.get_count() == 1 {
        let val = current_value(expression)?;
        if val.get_type() != types::CSS_IDENT {
            return Err(value_error(&val, NAME));
        }
        let ident = val.get_ident()?;
        if CssIdent::is_css_wide(ident)
            || CssIdent::get_ident("none") == *ident
            || CssIdent::get_ident("auto") == *ident
        {
            expression.next();
            return Ok(());
        }
        return Err(value_error(&val, NAME));
    }
    if expression.get_count() % 2 == 1 {
        return Err(InvalidParam::new("few-value", &[NAME]));
    }
    while !expression.end() {
        for _ in 0..2 {
            let val = current_value(expression)?;
            let op = expression.get_operator();
            if val.get_type() != types::CSS_STRING {
                return Err(value_error(&val, NAME));
            }
            if op != SPACE {
                return Err(operator_error(op));
            }
            expression.next();
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::CssString;

    #[test]
    fn pairs_of_strings() {
        let mut ac = ApplContext::default();
        let mut e = CssExpression::new();
        e.add_value(CssString::with_value("\"a\""));
        e.add_value(CssString::with_value("\"b\""));
        assert!(parse(&mut ac, &mut e, true).is_ok());

        let mut e = CssExpression::new();
        for s in ["\"a\"", "\"b\"", "\"c\""] {
            e.add_value(CssString::with_value(s));
        }
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "few-value"
        );

        let mut e = CssExpression::new();
        e.add_value(CssIdent::get_ident("auto"));
        assert!(parse(&mut ac, &mut e, true).is_ok());
    }
}
