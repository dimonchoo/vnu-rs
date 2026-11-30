//! Port of `org.w3c.css.properties.css3.CssNavUp`.

use crate::properties::common::{current_value, find_ident};
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, CssValue, CssValueList, types};

pub const NAME: &str = "nav-up";

pub const AUTO: &str = "auto";

pub const ALLOWED_VALUES: &[&str] = &["current", "root"];

/// `getMatchingNonUniqueIdent(ident)`.
pub fn get_matching_non_unique_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

/// `getMatchingIdent(ident)`.
pub fn get_matching_ident(ident: &CssIdent) -> Option<&'static str> {
    if CssIdent::get_ident(AUTO) == *ident {
        return Some(AUTO);
    }
    get_matching_non_unique_ident(ident)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    parse_nav(ac, expression, check, NAME)?;
    Ok(())
}

/// `parseNav(ac, expression, check, caller)`, shared by `nav-*`.
pub fn parse_nav(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
    caller: &str,
) -> Result<CssValue, InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    let mut val = current_value(expression)?;
    let op = expression.get_operator();
    let value = match val.get_type() {
        types::CSS_HASH_IDENT => {
            if expression.get_remaining_count() > 1 {
                if op != SPACE {
                    return Err(operator_error(op));
                }
                let first = val;
                expression.next();
                val = current_value(expression)?;
                match val.get_type() {
                    types::CSS_IDENT
                        if get_matching_non_unique_ident(val.get_ident()?).is_some() => {}
                    // Java: a STRING not starting with `_` is added, then
                    // falls through to `default`, so every STRING fails.
                    _ => return Err(value_error(&val, caller)),
                }
                CssValueList::with_values(vec![first, val]).into()
            } else {
                val
            }
        }
        types::CSS_IDENT => {
            let ide = val.get_ident()?;
            if CssIdent::is_css_wide(ide) {
                if expression.get_count() > 1 {
                    return Err(value_error(&"inherit", caller));
                }
            } else if CssIdent::get_ident(AUTO) == *ide {
                if expression.get_count() > 1 {
                    return Err(value_error(&AUTO, caller));
                }
            } else {
                return Err(value_error(&val, caller));
            }
            val
        }
        _ => return Err(value_error(&val, caller)),
    };
    expression.next();
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::CssHashIdent;

    #[test]
    fn hash_then_target() {
        let mut ac = ApplContext::default();
        let mut e = CssExpression::new();
        e.add_value(CssHashIdent::with_value("a"));
        e.add_value(CssIdent::get_ident("root"));
        e.starts();
        assert!(parse(&mut ac, &mut e, true).is_ok());
        assert!(e.end());

        let mut e = CssExpression::new();
        e.add_value(CssIdent::get_ident("auto"));
        e.add_value(CssIdent::get_ident("root"));
        e.starts();
        let err = parse(&mut ac, &mut e, true).unwrap_err();
        assert_eq!(err.error_type, "value");
    }
}
