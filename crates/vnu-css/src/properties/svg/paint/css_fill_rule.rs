//! Port of `org.w3c.css.properties.svg.CssFillRule`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "fill-rule";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["nonzero", "evenodd"];

/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let val = current_value(expression)?;
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    if val.get_type() != types::CSS_IDENT {
        return Err(value_error(&val, NAME));
    }
    let id = val.get_ident()?;
    if !(CssIdent::is_css_wide(id) || get_allowed_ident(id).is_some()) {
        return Err(value_error(&val, NAME));
    }
    expression.next();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_rule_values() {
        let mut ac = ApplContext::default();
        for (s, ok) in [
            ("evenodd", true),
            ("NonZero", true),
            ("inherit", true),
            ("odd", false),
        ] {
            let mut e = CssExpression::new();
            e.add_value(CssIdent::get_ident(s));
            assert_eq!(parse(&mut ac, &mut e, true).is_ok(), ok, "{s}");
        }
    }
}
