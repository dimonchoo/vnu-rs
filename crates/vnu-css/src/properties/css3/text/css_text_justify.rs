//! Port of `org.w3c.css.properties.css3.CssTextJustify`.

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, operator::SPACE, types};

pub const NAME: &str = "text-justify";

pub const ALLOWED_VALUES: &[&str] = &[
    "auto",
    "none",
    "inter-word",
    "inter-character",
    "ruby",
    "distribute",
];

/// `CssTextJustify.getMatchingIdent(ident)`.
pub fn get_matching_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut nb_values = 0;
    let mut got_no_compress = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
        }
        let id = val.get_ident()?;
        if CssIdent::is_css_wide(id) {
            if expression.get_count() > 1 {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
        } else if CssIdent::get_ident("no-compress") == *id {
            if got_no_compress {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
            got_no_compress = true;
        } else if get_matching_ident(id).is_some() {
            if !got_no_compress && nb_values != 0 {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
            // `distribute` is deprecated: a warning, dropped here.
        } else {
            return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
        }
        nb_values += 1;
        if op != SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string(), NAME]));
        }
        expression.next();
    }
    Ok(())
}
