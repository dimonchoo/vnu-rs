//! Port of `org.w3c.css.properties.css3.CssFontLanguageOverride`.

use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

use crate::properties::css3::fontface::css_font_language_override::check_string_tag;

pub const NAME: &str = "font-language-override";

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    match val.get_type() {
        types::CSS_STRING => check_string_tag(&val)?,
        types::CSS_IDENT
            if CssIdent::is_css_wide(val.get_ident()?)
                || CssIdent::get_ident("normal") == *val.get_ident()? => {}
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}
