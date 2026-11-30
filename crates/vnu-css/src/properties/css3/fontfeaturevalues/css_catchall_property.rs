//! Port of `org.w3c.css.properties.css3.fontfeaturevalues.CssCatchallProperty`.

use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, types};

/// The name Java gives the property when none is passed; the real name is
/// the one written in the rule.
pub const NAME: &str = "**catchall**";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    parse_named(ac, NAME, expression, check)
}

/// `CssCatchallProperty(ac, propertyName, expression, check)`.
pub fn parse_named(
    _ac: &mut ApplContext,
    property_name: &str,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    if expression.get_remaining_count() > 1 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    if val.get_type() != types::CSS_NUMBER {
        return Err(value_error(&val, property_name));
    }
    expression.next();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::{CssIdent, CssNumber};

    #[test]
    fn number_only() {
        let mut ac = ApplContext::default();
        let mut e = CssExpression::new();
        e.add_value(CssNumber::with_float(3.0));
        assert!(parse_named(&mut ac, "swash", &mut e, true).is_ok());
        let mut e = CssExpression::new();
        e.add_value(CssIdent::get_ident("a"));
        let err = parse_named(&mut ac, "swash", &mut e, true).unwrap_err();
        assert_eq!(err, value_error(&"a", "swash"));
    }
}
