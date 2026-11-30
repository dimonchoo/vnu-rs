//! Port of `org.w3c.css.properties.css3.CssTextWrap`.

use super::{css_text_wrap_mode, css_text_wrap_style};
use crate::properties::common::current_value;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, operator::SPACE, types};

pub const NAME: &str = "text-wrap";

/// Reads at most two values, as Java does.
pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut got_mode = false;
    let mut got_style = false;
    let mut i = 0;
    while i < 2 && !expression.end() {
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
            break;
        }
        if css_text_wrap_mode::get_allowed_ident(id).is_some() {
            if got_mode {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
            got_mode = true;
        } else {
            if got_style || css_text_wrap_style::get_allowed_ident(id).is_none() {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
            got_style = true;
        }
        if op != SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string(), NAME]));
        }
        expression.next();
        i += 1;
    }
    Ok(())
}
