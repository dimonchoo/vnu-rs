//! Port of `org.w3c.css.properties.css3.CssTranslate`.

use crate::properties::common::current_value;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, operator::SPACE, types};

pub const NAME: &str = "translate";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 3 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut nb_values = 0;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_NUMBER => val.get_checkable_value()?.check_equals_zero(ac, NAME)?,
            // The z component is a length only.
            types::CSS_PERCENTAGE if nb_values == 2 => {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
            types::CSS_PERCENTAGE | types::CSS_LENGTH => {}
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
        nb_values += 1;
        if op != SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
        expression.next();
    }
    Ok(())
}
