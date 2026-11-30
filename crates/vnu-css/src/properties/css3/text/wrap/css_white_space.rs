//! Port of `org.w3c.css.properties.css3.CssWhiteSpace`.

use super::{css_text_wrap_mode, css_white_space_collapse};
use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, operator::SPACE, types};

pub const NAME: &str = "white-space";

pub const ALLOWED_VALUES: &[&str] = &["normal", "pre", "pre-wrap", "pre-line"];

pub fn get_single_value_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

/// Java tests `CssTextWrapMode` twice, so the `white-space-trim` branch is
/// never reached and trim keywords are value errors. A lone CSS-wide keyword
/// never gets here (the property factory handles it), and with more values
/// it is a value error first.
pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 5 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut got_collapse = false;
    let mut got_wrap_mode = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
        }
        let id = val.get_ident()?;
        if CssIdent::is_css_wide(id) && expression.get_count() > 1 {
            return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
        }
        if get_single_value_ident(id).is_some() {
            if expression.get_count() > 1 {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
        } else if css_white_space_collapse::get_allowed_ident(id).is_some() {
            if got_collapse {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
            got_collapse = true;
        } else if css_text_wrap_mode::get_allowed_ident(id).is_some() {
            if got_wrap_mode {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
            got_wrap_mode = true;
        } else {
            return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
        }
        if op != SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string(), NAME]));
        }
        expression.next();
    }
    Ok(())
}
