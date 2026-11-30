//! Port of `org.w3c.css.properties.css3.fontface.CssFontStyle`.

use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::properties::css3::font::css_font_style::get_matching_ident;
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "font-style";

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 3 {
        return Err(unrecognize());
    }
    let mut val = current_value(expression)?;
    let mut op = expression.get_operator();
    if val.get_type() != types::CSS_IDENT {
        return Err(value_error(&val, NAME));
    }
    let id = val.get_ident()?.clone();
    if id == CssIdent::get_ident("auto") {
        if expression.get_count() > 1 {
            return Err(unrecognize());
        }
        expression.next();
        return Ok(());
    }
    if get_matching_ident(&id).is_none() {
        return Err(value_error(&val, NAME));
    }
    if id == CssIdent::get_ident("oblique") {
        let mut values = vec![val];
        expression.next();
        while !expression.end() {
            if op != SPACE {
                return Err(operator_error(op));
            }
            val = current_value(expression)?;
            op = expression.get_operator();
            if val.get_type() != types::CSS_ANGLE {
                return Err(value_error(&val, NAME));
            }
            values.push(val);
            expression.next();
        }
        if values.len() > 3 {
            return Err(value_error(&values[values.len() - 1], NAME));
        }
    } else {
        if expression.get_count() > 1 {
            return Err(value_error(&val, NAME));
        }
        expression.next();
    }
    Ok(())
}
