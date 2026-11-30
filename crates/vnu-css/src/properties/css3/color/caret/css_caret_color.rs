//! Port of `org.w3c.css.properties.css3.CssCaretColor`.

use crate::properties::common::current_value;
use crate::properties::common::{parse_color, unrecognize};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "caret-color";

pub const AUTO: &str = "auto";

pub fn get_matching_ident(ident: &CssIdent) -> Option<&'static str> {
    (*ident == CssIdent::get_ident(AUTO)).then_some(AUTO)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let val = current_value(expression)?;
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    let keyword = val.get_type() == types::CSS_IDENT && {
        let ident = val.get_ident()?;
        CssIdent::is_css_wide(ident) || get_matching_ident(ident).is_some()
    };
    if !keyword {
        parse_color(ac, expression, check, NAME)?;
    }
    // Java steps again after the color, which is harmless at the end.
    expression.next();
    Ok(())
}
