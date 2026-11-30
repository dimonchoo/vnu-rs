//! Port of `org.w3c.css.properties.css3.CssAccentColor`.

use crate::properties::common::current_value;
use crate::properties::common::{parse_color, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "accent-color";

pub const AUTO: &str = "auto";

pub fn get_matching_ident(ident: &CssIdent) -> Option<&'static str> {
    (*ident == CssIdent::get_ident(AUTO)).then_some(AUTO)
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
    match val.get_type() {
        types::CSS_COLOR => expression.next(),
        types::CSS_HASH_IDENT => {
            // `setShortRGBColor`: the color property runs the same check,
            // and its error is not caught here either.
            super::css_color::parse(ac, expression, false)?;
        }
        types::CSS_IDENT
            if get_matching_ident(val.get_ident()?).is_some()
                || CssIdent::is_css_wide(val.get_ident()?) =>
        {
            expression.next()
        }
        types::CSS_IDENT | types::CSS_FUNCTION => parse_color(ac, expression, check, NAME)?,
        _ => return Err(value_error(&val, NAME)),
    }
    Ok(())
}
