//! Port of `org.w3c.css.properties.css3.CssTextAlign`.

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "text-align";

pub const ALLOWED_VALUES: &[&str] = &[
    "start",
    "end",
    "left",
    "right",
    "center",
    "justify",
    "match-parent",
    "justify-all",
];

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let val = current_value(expression)?;
    if check && expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    match val.get_type() {
        types::CSS_IDENT => {
            let id = val.get_ident()?;
            if !CssIdent::is_css_wide(id) && find_ident(id, ALLOWED_VALUES).is_none() {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
        }
        // A string longer than three UTF-16 units, quotes included.
        types::CSS_STRING => {
            if val.get_raw_type() == types::CSS_STRING && val.to_string().encode_utf16().count() > 3
            {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
        }
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
    }
    expression.next();
    Ok(())
}
