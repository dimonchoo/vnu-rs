//! Port of `org.w3c.css.properties.css3.CssRubyPosition`.

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, operator, types};

pub const NAME: &str = "ruby-position";

/// `CssRubyPosition.allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["over", "under"];

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut got_alt = false;
    let mut got_line = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
        }
        let id = val.get_ident()?;
        if CssIdent::is_css_wide(id) || CssIdent::get_ident("inter-character") == *id {
            if expression.get_count() != 1 {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
        } else if !got_alt && CssIdent::get_ident("alternate") == *id {
            got_alt = true;
        } else if !got_line && find_ident(id, ALLOWED_VALUES).is_some() {
            got_line = true;
        } else {
            return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
        }
        expression.next();
        if !expression.end() && op != operator::SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
    }
    Ok(())
}
