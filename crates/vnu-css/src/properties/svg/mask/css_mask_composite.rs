//! Port of `org.w3c.css.properties.svg.CssMaskComposite`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::COMMA;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "mask-composite";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["add", "subtract", "intersect", "exclude"];

/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(value_error(&val, NAME));
        }
        let id = val.get_ident()?;
        if CssIdent::is_css_wide(id) {
            if expression.get_count() > 1 {
                return Err(unrecognize());
            }
        } else if get_allowed_ident(id).is_none() {
            return Err(value_error(&val, NAME));
        }
        expression.next();
        if op != COMMA && !expression.end() {
            return Err(operator_error(op));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mask_composite_list() {
        let mut ac = ApplContext::default();
        let mut e = CssExpression::new();
        e.add_value(CssIdent::get_ident("add"));
        e.set_operator(COMMA);
        e.add_value(CssIdent::get_ident("exclude"));
        assert!(parse(&mut ac, &mut e, true).is_ok());
        let mut e = CssExpression::new();
        e.add_value(CssIdent::get_ident("add"));
        e.add_value(CssIdent::get_ident("exclude"));
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "operator"
        );
        let mut e = CssExpression::new();
        e.add_value(CssIdent::get_ident("xor"));
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "value"
        );
    }
}
