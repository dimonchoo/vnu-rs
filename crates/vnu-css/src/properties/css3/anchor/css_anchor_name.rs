//! Port of `org.w3c.css.properties.css3.CssAnchorName`.

use crate::properties::common::current_value;
use crate::properties::common::{operator_error, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::COMMA;
use crate::values::{CssExpression, CssIdent, CssLayerList, CssValue, types};

pub const NAME: &str = "anchor-name";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    parse_anchor_names(ac, expression, &["none"], NAME)?;
    Ok(())
}

/// `parseAnchorNames(ac, expression, keywords, propertyName)`.
pub fn parse_anchor_names(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    keywords: &[&str],
    property_name: &str,
) -> Result<CssValue, InvalidParam> {
    let val = current_value(expression)?;
    if val.get_type() == types::CSS_IDENT {
        let id = val.get_ident()?;
        if expression.get_count() > 1
            || !(CssIdent::is_css_wide(id)
                || keywords.iter().any(|k| CssIdent::get_ident(k) == *id))
        {
            return Err(value_error(&val, property_name));
        }
        expression.next();
        return Ok(val);
    }
    let mut values = Vec::new();
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_DASHED_IDENT {
            return Err(value_error(&val, property_name));
        }
        values.push(val);
        expression.next();
        if !expression.end() && op != COMMA {
            return Err(operator_error(op));
        }
    }
    if values.len() == 1 {
        return Ok(values.remove(0));
    }
    Ok(CssLayerList::with_values(values).into())
}
