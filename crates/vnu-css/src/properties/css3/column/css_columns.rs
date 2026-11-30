//! Port of `org.w3c.css.properties.css3.CssColumns`.

use super::{css_column_count, css_column_width};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, ValueError, types};

pub const NAME: &str = "columns";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let nb_val = expression.get_count();
    if check && nb_val > 2 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut width = false;
    let mut count = false;
    while !expression.end() {
        let val = expression
            .get_value()
            .cloned()
            .ok_or_else(|| ValueError::npe_get_type("val"))?;
        let op = expression.get_operator();
        if op != SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
        match val.get_type() {
            types::CSS_NUMBER => {
                if count {
                    return Err(InvalidParam::new("unrecognize", &[]));
                }
                css_column_count::parse(ac, expression, false)?;
                count = true;
            }
            types::CSS_FUNCTION | types::CSS_LENGTH => {
                if width {
                    return Err(InvalidParam::new("unrecognize", &[]));
                }
                css_column_width::parse(ac, expression, false)?;
                width = true;
            }
            types::CSS_IDENT => {
                let ident = val.get_ident()?;
                if CssIdent::is_css_wide(ident) {
                    if nb_val > 1 {
                        return Err(InvalidParam::new("unrecognize", &[]));
                    }
                    expression.next();
                } else if CssIdent::get_ident("auto") == *ident {
                    expression.next();
                } else {
                    if width {
                        return Err(InvalidParam::new("unrecognize", &[]));
                    }
                    css_column_width::parse(ac, expression, false)?;
                    width = true;
                }
            }
            _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
        }
    }
    Ok(())
}
