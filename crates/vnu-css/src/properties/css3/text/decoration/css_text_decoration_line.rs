//! Port of `org.w3c.css.properties.css3.CssTextDecorationLine`.

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, operator, types};

pub const NAME: &str = "text-decoration-line";

pub const SINGLE_ALLOWED_VALUES: &[&str] = &["none", "spelling-error", "grammar-error"];
pub const MULTIPLE_ALLOWED_VALUES: &[&str] = &["underline", "overline", "line-through", "blink"];

/// `CssTextDecorationLine.getAllowedValue(ident)`.
pub fn get_allowed_value(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, SINGLE_ALLOWED_VALUES).or_else(|| find_ident(ident, MULTIPLE_ALLOWED_VALUES))
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > MULTIPLE_ALLOWED_VALUES.len() {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut values = Vec::new();
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
        }
        let id = val.get_ident()?;
        if CssIdent::is_css_wide(id) || find_ident(id, SINGLE_ALLOWED_VALUES).is_some() {
            if expression.get_count() != 1 {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
            values.push(val);
            break;
        }
        if find_ident(id, MULTIPLE_ALLOWED_VALUES).is_none() {
            return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
        }
        values.push(val);
        expression.next();
        if !expression.end() && op != operator::SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
    }
    // `values.lastIndexOf(values.get(i)) != i`: the first repeated value.
    for (i, v) in values.iter().enumerate() {
        if values.iter().rposition(|w| w == v) != Some(i) {
            return Err(InvalidParam::new("value", &[&v.to_string(), NAME]));
        }
    }
    Ok(())
}
