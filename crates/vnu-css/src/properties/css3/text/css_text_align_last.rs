//! Port of `org.w3c.css.properties.css3.CssTextAlignLast`.

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "text-align-last";

pub const ALLOWED_VALUES: &[&str] = &[
    "auto",
    "start",
    "end",
    "left",
    "right",
    "center",
    "justify",
    "match-parent",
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
    if val.get_type() != types::CSS_IDENT {
        return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
    }
    let id = val.get_ident()?;
    if !CssIdent::is_css_wide(id) && find_ident(id, ALLOWED_VALUES).is_none() {
        return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
    }
    expression.next();
    Ok(())
}
