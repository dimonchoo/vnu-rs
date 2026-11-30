//! Port of `org.w3c.css.properties.css3.CssTextCombineUpright`.

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, operator, types};

pub const NAME: &str = "text-combine-upright";

pub const ALLOWED_VALUES: &[&str] = &["all", "none", "digits"];

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let val = current_value(expression)?;
    if val.get_type() != types::CSS_IDENT {
        return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
    }
    if !CssIdent::is_css_wide(val.get_ident()?) {
        let Some(value) = find_ident(val.get_ident()?, ALLOWED_VALUES) else {
            return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
        };
        if value != "digits" && expression.get_count() > 1 {
            return Err(InvalidParam::new("unrecognize", &[]));
        }
        if value == "digits" && expression.get_count() > 1 {
            let op = expression.get_operator();
            if op != operator::SPACE {
                return Err(InvalidParam::new("operator", &[&op.to_string()]));
            }
            expression.next();
            let val = current_value(expression)?;
            if val.get_type() != types::CSS_NUMBER {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
            val.get_checkable_value()?.check_integer(ac, NAME)?;
            val.get_checkable_value()?
                .check_strict_positiveness(ac, NAME)?;
        }
    }
    expression.next();
    Ok(())
}
