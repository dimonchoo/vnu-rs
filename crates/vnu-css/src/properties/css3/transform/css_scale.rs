//! Port of `org.w3c.css.properties.css3.CssScale`.

use crate::properties::common::current_value;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, operator, types};

pub const NAME: &str = "scale";

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 3 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_NUMBER | types::CSS_PERCENTAGE => {}
            types::CSS_IDENT
                if {
                    let id = val.get_ident()?;
                    CssIdent::get_ident("none") == *id || CssIdent::is_css_wide(id)
                } =>
            {
                if expression.get_count() > 1 {
                    return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
                }
            }
            _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
        }
        if op != operator::SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
        expression.next();
    }
    Ok(())
}
