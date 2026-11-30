//! Port of `org.w3c.css.properties.css3.CssTextIndent`.

use crate::properties::common::current_value;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "text-indent";

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 3 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut got_wide = false;
    let mut got_size = false;
    let mut got_hang = false;
    let mut got_each = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let mut size = false;
        match val.get_type() {
            types::CSS_NUMBER => {
                val.get_length()?;
                size = true;
            }
            types::CSS_LENGTH | types::CSS_PERCENTAGE => size = true,
            types::CSS_IDENT => {
                let ident = val.get_ident()?;
                if CssIdent::is_css_wide(ident) {
                    got_wide = true;
                    if check && expression.get_count() > 1 {
                        return Err(InvalidParam::new("unrecognize", &[]));
                    }
                } else if !got_hang && CssIdent::get_ident("hanging") == *ident {
                    got_hang = true;
                } else if !got_each && CssIdent::get_ident("each-line") == *ident {
                    got_each = true;
                } else {
                    return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
                }
            }
            _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
        }
        if size {
            if got_size {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
            got_size = true;
            if (got_hang || got_each) && expression.get_remaining_count() > 1 {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
        }
        expression.next();
    }
    if !got_wide && !got_size {
        return Err(InvalidParam::new("value", &[&expression.to_string(), NAME]));
    }
    Ok(())
}
