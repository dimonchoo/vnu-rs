//! Port of `org.w3c.css.properties.css3.CssPositionVisibility`.

use crate::properties::common::{current_value, find_ident};
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "position-visibility";

/// `conditions`.
pub const CONDITIONS: &[&str] = &["anchor-valid", "anchor-visible", "no-overflow"];

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let val = current_value(expression)?;
    if check && expression.get_count() > CONDITIONS.len() {
        return Err(unrecognize());
    }
    if val.get_type() == types::CSS_IDENT {
        let id = val.get_ident()?;
        if CssIdent::is_css_wide(id) || CssIdent::get_ident("always") == *id {
            if expression.get_count() > 1 {
                return Err(value_error(&val, NAME));
            }
            expression.next();
            return Ok(());
        }
    }
    let mut seen: Vec<CssIdent> = Vec::new();
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(value_error(&val, NAME));
        }
        let id = val.get_ident()?;
        if find_ident(id, CONDITIONS).is_none() || seen.contains(id) {
            return Err(value_error(&val, NAME));
        }
        seen.push(id.clone());
        expression.next();
        if !expression.end() && op != SPACE {
            return Err(operator_error(op));
        }
    }
    Ok(())
}
