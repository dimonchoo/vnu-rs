//! Port of `org.w3c.css.properties.css3.CssTransitionProperty`.

use crate::properties::common::current_value;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, operator::COMMA, types};

pub const NAME: &str = "transition-property";

/// `getAllowedIdent(ac, ident)`: `none`, `all` or the ident itself (Java
/// warns about an unknown property name). The result is `none` only for
/// `none`.
pub fn get_allowed_ident(ident: &CssIdent) -> CssIdent {
    for name in ["none", "all"] {
        let id = CssIdent::get_ident(name);
        if id == *ident {
            return id;
        }
    }
    ident.clone()
}

/// `getAllowedIdent(ac, ident) == none`.
pub fn is_none(ident: &CssIdent) -> bool {
    CssIdent::get_ident("none") == *ident
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    let mut nb_values = 0;
    let mut s_value = None;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
        }
        let id = val.get_ident()?;
        if CssIdent::is_css_wide(id) || is_none(id) {
            s_value = Some(val.to_string());
        }
        nb_values += 1;
        expression.next();
        if !expression.end() && op != COMMA {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
    }
    if let Some(s) = s_value
        && nb_values > 1
    {
        return Err(InvalidParam::new("value", &[&s, NAME]));
    }
    Ok(())
}
