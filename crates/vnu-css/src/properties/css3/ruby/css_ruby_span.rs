//! Port of `org.w3c.css.properties.css3.CssRubySpan` (deprecated).

use crate::properties::common::current_value;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, CssValue};

pub const NAME: &str = "ruby-span";

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    let val = current_value(expression)?;
    match &val {
        CssValue::Ident(id)
            if CssIdent::get_ident("none") == *id || CssIdent::get_ident("inherit") == *id => {}
        CssValue::Function(attr) => {
            let params = attr.get_parameters();
            if attr.get_name() == "attr" {
                if params.get_count() != 1
                    || !matches!(params.get_value(), Some(CssValue::Ident(_)))
                {
                    let p = params
                        .get_value()
                        .map_or("null".to_string(), |v| v.to_string());
                    return Err(InvalidParam::new("attr", &[&p, NAME]));
                }
            } else {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
        }
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
    }
    expression.next();
    Ok(())
}
