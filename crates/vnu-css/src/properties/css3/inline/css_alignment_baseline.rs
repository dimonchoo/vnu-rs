//! Port of `org.w3c.css.properties.css3.CssAlignmentBaseline`.

use crate::properties::common::{current_value, find_ident};
use crate::properties::common::{unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "alignment-baseline";

pub const ALLOWED_VALUES: &[&str] = &[
    "baseline",
    "text-bottom",
    "alphabetic",
    "ideographic",
    "middle",
    "central",
    "mathematical",
    "text-top",
];

pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    if val.get_type() != types::CSS_IDENT {
        return Err(value_error(&val, NAME));
    }
    let id = val.get_ident()?;
    // The SVG-profile fallback table never applies: v.Nu uses css3svg.
    if !CssIdent::is_css_wide(id) && get_allowed_ident(id).is_none() {
        return Err(value_error(&val, NAME));
    }
    expression.next();
    Ok(())
}
