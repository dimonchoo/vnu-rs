//! Port of `org.w3c.css.properties.css3.CssTextTransform`.

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, operator::SPACE, types};

pub const NAME: &str = "text-transform";

pub const ALLOWED_ACTION_VALUES: &[&str] = &["capitalize", "uppercase", "lowercase"];

/// `CssTextTransform.getMatchingActionIdent(ident)`.
pub fn get_matching_action_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_ACTION_VALUES)
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 3 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut got_action = false;
    let mut got_full_width = false;
    let mut got_full_size_kana = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
        }
        let id = val.get_ident()?;
        if CssIdent::is_css_wide(id) || CssIdent::get_ident("none") == *id {
            if expression.get_count() > 1 {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
        } else if CssIdent::get_ident("full-width") == *id && !got_full_width {
            got_full_width = true;
        } else if CssIdent::get_ident("full-size-kana") == *id && !got_full_size_kana {
            got_full_size_kana = true;
        } else if !got_action && get_matching_action_ident(id).is_some() {
            got_action = true;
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
