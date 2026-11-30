//! Port of `org.w3c.css.properties.css3.CssSpeak`.

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "speak";

pub const ALLOWED_VALUES: &[&str] = &["auto", "never", "always"];

/// `org.w3c.css.properties.css21.CssSpeak.allowed_values`: still accepted,
/// with a `deprecated` warning (dropped here).
const CSS21_ALLOWED_VALUES: &[&str] = &["normal", "none", "spell-out"];

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let val = current_value(expression)?;
    match val.get_type() {
        types::CSS_IDENT
            if CssIdent::is_css_wide(val.get_ident()?)
                || find_ident(val.get_ident()?, ALLOWED_VALUES).is_some()
                || find_ident(val.get_ident()?, CSS21_ALLOWED_VALUES).is_some() => {}
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
    }
    expression.next();
    Ok(())
}
