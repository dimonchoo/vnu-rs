//! Port of `org.w3c.css.properties.svg.CssDominantBaseline`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, unrecognize, value_error};
use crate::properties::css3::inline::css_dominant_baseline as css3_dominant_baseline;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "dominant-baseline";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &[
    "auto",
    "use-script",
    "no-change",
    "reset-size",
    "ideographic",
    "alphabetic",
    "hanging",
    "mathematical",
    "central",
    "middle",
    "text-after-edge",
    "text-before-edge",
];

/// `getAllowedIdent(ident)`.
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
    // TODO(css-version): Java only tries the css3 values from CSS3 on;
    // ApplContext has no CSS version yet, so CSS3 or later is assumed.
    if !(CssIdent::is_css_wide(id)
        || get_allowed_ident(id).is_some()
        || css3_dominant_baseline::get_allowed_ident(id).is_some())
    {
        return Err(value_error(&val, NAME));
    }
    expression.next();
    Ok(())
}
