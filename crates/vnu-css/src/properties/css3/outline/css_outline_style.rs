//! Port of `org.w3c.css.properties.css3.CssOutlineStyle`.

use crate::properties::common::current_value;
use crate::properties::common::{unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "outline-style";

/// `getMatchingIdent(ident)`: `auto` or a `border-style` keyword.
pub fn get_matching_ident(ident: &CssIdent) -> Option<CssIdent> {
    if CssIdent::get_ident("auto") == *ident {
        return Some(CssIdent::get_ident("auto"));
    }
    crate::properties::css3::border::css_border_style::get_allowed_ident(ident)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    if val.get_type() == types::CSS_IDENT {
        let id = val.get_ident()?;
        if CssIdent::is_css_wide(id) || CssIdent::get_ident("auto") == *id {
            expression.next();
            return Ok(());
        }
    }
    let value = crate::properties::css3::border::css_border_style::parse_border_side_style(
        ac, expression, check, NAME,
    )?;
    if value.get_type() == types::CSS_IDENT
        && CssIdent::get_ident("hidden") == *value.get_ident()?
    {
        return Err(value_error(&"hidden", NAME));
    }
    Ok(())
}
