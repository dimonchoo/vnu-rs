//! Port of `org.w3c.css.properties.svg.CssMaskBorderWidth`.

use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "mask-border-width";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let mut nb_width = 0;
    if check && expression.get_count() > 4 {
        return Err(unrecognize());
    }
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_NUMBER | types::CSS_PERCENTAGE | types::CSS_LENGTH => {
                val.get_checkable_value()?.check_positiveness(ac, NAME)?;
                if nb_width >= 4 {
                    return Err(InvalidParam::new("unrecognize", &[&val.to_string(), NAME]));
                }
                nb_width += 1;
            }
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if CssIdent::is_css_wide(id) {
                    if expression.get_count() > 1 {
                        return Err(unrecognize());
                    }
                } else if *id == CssIdent::get_ident("auto") {
                    if nb_width >= 4 {
                        return Err(InvalidParam::new("unrecognize", &[&val.to_string(), NAME]));
                    }
                    nb_width += 1;
                } else {
                    return Err(value_error(&val, NAME));
                }
            }
            _ => return Err(value_error(&val, NAME)),
        }
        expression.next();
        if op != SPACE {
            return Err(operator_error(op));
        }
    }
    Ok(())
}
