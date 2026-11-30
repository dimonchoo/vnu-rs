//! Port of `org.w3c.css.properties.css3.CssScrollbarColor`.

use crate::properties::common::{current_value, find_ident, parse_color};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, operator, types};

pub const NAME: &str = "scrollbar-color";

pub const ALLOWED_VALUES: &[&str] = &["auto"];

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let val = current_value(expression)?;
    let op = expression.get_operator();
    // Number of colors kept in Java's `values` list.
    let mut values = 0;
    match val.get_type() {
        types::CSS_IDENT
            if CssIdent::is_css_wide(val.get_ident()?)
                || find_ident(val.get_ident()?, ALLOWED_VALUES).is_some() =>
        {
            if expression.get_count() != 1 {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
        }
        // TODO: `new org.w3c.css.values.CssColor(ac, ident)` rejects unknown
        // names; values/css_color.rs is still a stub, so every name passes.
        types::CSS_IDENT | types::CSS_HASH_IDENT | types::CSS_COLOR => values += 1,
        types::CSS_FUNCTION => parse_color(ac, expression, check, NAME)?,
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
    }
    expression.next();
    if !expression.end() {
        if op != operator::SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
        let val = current_value(expression)?;
        match val.get_type() {
            types::CSS_IDENT
                if CssIdent::is_css_wide(val.get_ident()?)
                    || find_ident(val.get_ident()?, ALLOWED_VALUES).is_some() =>
            {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
            types::CSS_IDENT | types::CSS_HASH_IDENT | types::CSS_COLOR => {}
            types::CSS_FUNCTION => parse_color(ac, expression, check, NAME)?,
            _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
        }
        expression.next();
    } else if values != 0 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    Ok(())
}
