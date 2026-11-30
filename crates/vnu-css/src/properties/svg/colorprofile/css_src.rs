//! Port of `org.w3c.css.properties.svg.colorprofile.CssSrc`.

use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssFunction, CssIdent, types};

pub const NAME: &str = "src";

/// `sRGB`, or a URL and/or a `local("name")`.
pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    let mut got_values = false;
    let mut got_iri = false;
    let mut got_local = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_URL => {
                if got_iri {
                    return Err(value_error(&val, NAME));
                }
                got_iri = true;
                got_values = true;
            }
            types::CSS_FUNCTION => {
                if got_local || got_iri {
                    return Err(value_error(&val, NAME));
                }
                parse_local(&val.get_function()?)?;
                got_values = true;
            }
            types::CSS_IDENT if *val.get_ident()? == CssIdent::get_ident("sRGB") && !got_values => {
                got_iri = true;
                got_local = true;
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

/// `parseLocal(f, ac)`: `local()` with one string.
fn parse_local(f: &CssFunction) -> Result<(), InvalidParam> {
    if f.get_name() == "local" {
        let exp = f.get_parameters();
        if exp.get_count() == 1 && exp.get_value().map(|v| v.get_type()) == Some(types::CSS_STRING)
        {
            return Ok(());
        }
    }
    Err(value_error(f, NAME))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srgb_only_first() {
        let mut ac = ApplContext::default();
        let mut e = CssExpression::new();
        e.add_value(CssIdent::get_ident("sRGB"));
        assert!(parse(&mut ac, &mut e, true).is_ok());
        let mut e = CssExpression::new();
        e.add_value(CssIdent::get_ident("foo"));
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "value"
        );
    }
}
