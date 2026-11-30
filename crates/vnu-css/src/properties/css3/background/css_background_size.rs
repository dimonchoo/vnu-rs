//! Port of `org.w3c.css.properties.css3.CssBackgroundSize`.

use crate::properties::common::{current_value, find_ident};
use crate::properties::common::{operator_error, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::{COMMA, SPACE};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "background-size";

/// `CssBackgroundSize.allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["auto", "cover", "contain"];

/// `getMatchingIdent(ident)`.
pub fn get_matching_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

/// `isMatchingIdent(ident)`.
pub fn is_matching_ident(ident: &CssIdent) -> bool {
    get_matching_ident(ident).is_some()
}

/// `new CssBackgroundSize(ac, expression, check)`.
pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    check_background_size(ac, expression, NAME)
}

/// `checkBackgroundSize(ac, expression, caller)`: layers separated by
/// commas, each one keyword or a pair of sizes.
pub fn check_background_size(
    ac: &ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    // Number of entries in Java's `values` list.
    let mut values = 0;
    let mut is_complete = true;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_NUMBER | types::CSS_LENGTH | types::CSS_PERCENTAGE => {
                let checkable = val.get_checkable_value()?;
                if val.get_type() == types::CSS_NUMBER {
                    checkable.check_equals_zero(ac, caller)?;
                }
                checkable.check_positiveness(ac, caller)?;
                if !is_complete {
                    values += 1;
                }
                is_complete = !is_complete;
            }
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if CssIdent::is_css_wide(id) {
                    if values > 0 || expression.get_count() > 1 {
                        return Err(value_error(&val, caller));
                    }
                    values += 1;
                } else if *id == CssIdent::get_ident("auto") {
                    if !is_complete {
                        values += 1;
                    }
                    is_complete = !is_complete;
                } else if is_matching_ident(id) && is_complete {
                    values += 1;
                } else {
                    return Err(value_error(&val, caller));
                }
            }
            _ => return Err(value_error(&val, caller)),
        }
        expression.next();
        if !expression.end() {
            if !is_complete && op == COMMA {
                values += 1;
                is_complete = true;
            }
            if (is_complete && op != COMMA) || (!is_complete && op != SPACE) {
                return Err(operator_error(op));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::CssLength;

    fn id(s: &str) -> CssIdent {
        CssIdent::get_ident(s)
    }

    #[test]
    fn layers() {
        let mut ac = ApplContext::default();
        // auto 0, cover
        let mut e = CssExpression::new();
        e.add_value(id("auto"));
        e.add_value(CssLength::new());
        e.set_operator(COMMA);
        e.add_value(id("cover"));
        assert!(parse(&mut ac, &mut e, true).is_ok());
        // auto, 0
        let mut e = CssExpression::new();
        e.add_value(id("auto"));
        e.set_operator(COMMA);
        e.add_value(CssLength::new());
        assert!(parse(&mut ac, &mut e, true).is_ok());
        // cover contain: two keywords in one layer
        let mut e = CssExpression::new();
        e.add_value(id("cover"));
        e.add_value(id("contain"));
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "operator"
        );
        // auto cover
        let mut e = CssExpression::new();
        e.add_value(id("auto"));
        e.add_value(id("cover"));
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "value"
        );
    }
}
