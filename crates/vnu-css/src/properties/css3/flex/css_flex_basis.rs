//! Port of `org.w3c.css.properties.css3.CssFlexBasis`.

use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam, catch_invalid};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "flex-basis";

/// `getAllowedIdent(ident)`: `content` or a `width` keyword.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    if CssIdent::get_ident("content") == *ident {
        return Some("content");
    }
    crate::properties::css3::box_model::sizing::css_width::get_allowed_ident(ident)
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
    let keyword = val.get_type() == types::CSS_IDENT && {
        let ident = val.get_ident()?;
        CssIdent::is_css_wide(ident) || CssIdent::get_ident("content") == *ident
    };
    if !keyword {
        let mut e = CssExpression::new();
        e.add_value(val.clone());
        let result =
            crate::properties::css3::box_model::sizing::css_width::parse(ac, &mut e, check);
        catch_invalid(result, |_| Err(value_error(&val, NAME)))?;
    }
    expression.next();
    Ok(())
}
