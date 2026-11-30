//! Port of `org.w3c.css.properties.css3.CssOverflowClipMargin`.

use crate::properties::common::{current_value, find_ident};
use crate::properties::common::{unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "overflow-clip-margin";

pub const VISUAL_BOX_VALUES: &[&str] = &["content-box", "padding-box", "border-box"];

/// `getVisualBoxIdent(ident)`.
pub fn get_visual_box_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, VISUAL_BOX_VALUES)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let (mut got_length, mut got_visualbox) = (false, false);
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_NUMBER | types::CSS_LENGTH => {
                if val.get_type() == types::CSS_NUMBER {
                    val.get_checkable_value()?.check_equals_zero(ac, NAME)?;
                }
                val.get_checkable_value()?.check_positiveness(ac, NAME)?;
                if got_length {
                    return Err(value_error(&val, NAME));
                }
                got_length = true;
            }
            types::CSS_IDENT if CssIdent::is_css_wide(val.get_ident()?) => {
                if expression.get_count() > 1 {
                    return Err(value_error(&val, NAME));
                }
            }
            types::CSS_IDENT if get_visual_box_ident(val.get_ident()?).is_some() => {
                if got_visualbox {
                    return Err(value_error(&val, NAME));
                }
                got_visualbox = true;
            }
            _ => return Err(value_error(&val, NAME)),
        }
        if op != SPACE {
            return Err(InvalidParam::new("operator", &[&val.to_string(), NAME]));
        }
        expression.next();
    }
    Ok(())
}
