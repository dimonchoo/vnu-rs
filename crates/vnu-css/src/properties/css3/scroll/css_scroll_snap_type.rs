//! Port of `org.w3c.css.properties.css3.CssScrollSnapType`.

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, operator, types};

pub const NAME: &str = "scroll-snap-type";

pub const ALLOWED_AXIS_VALUES: &[&str] = &["x", "y", "block", "inline", "both"];
pub const ALLOWED_STRICTNESS_VALUES: &[&str] = &["mandatory", "proximity"];

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let val = current_value(expression)?;
    let op = expression.get_operator();
    match val.get_type() {
        types::CSS_IDENT
            if CssIdent::is_css_wide(val.get_ident()?)
                || CssIdent::get_ident("none") == *val.get_ident()? =>
        {
            if expression.get_count() > 1 {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
        }
        types::CSS_IDENT if find_ident(val.get_ident()?, ALLOWED_AXIS_VALUES).is_some() => {}
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
    }
    expression.next();
    if !expression.end() {
        if op != operator::SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string(), NAME]));
        }
        let val = current_value(expression)?;
        match val.get_type() {
            types::CSS_IDENT
                if find_ident(val.get_ident()?, ALLOWED_STRICTNESS_VALUES).is_some() => {}
            _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
        }
        expression.next();
    }
    Ok(())
}
