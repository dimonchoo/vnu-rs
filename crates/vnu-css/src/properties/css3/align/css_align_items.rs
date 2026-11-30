//! Port of `org.w3c.css.properties.css3.CssAlignItems`.

use super::css_align_content::{BASELINE, get_baseline_qualifier, get_overflow_position};
use super::css_align_self::get_self_position;
use crate::properties::common::{current_value, find_ident};
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, CssValue, CssValueList, types};

pub const NAME: &str = "align-items";

pub const SINGLE_ALIGN_ITEMS_VALUES: &[&str] = &["normal", "stretch"];

pub fn get_single_align_items_value(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, SINGLE_ALIGN_ITEMS_VALUES)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    parse_align_items(ac, expression, NAME)?;
    if !expression.end() {
        return Err(unrecognize());
    }
    Ok(())
}

/// `parseAlignItems(ac, expression, caller)`.
pub fn parse_align_items(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<CssValue, InvalidParam> {
    let mut val = current_value(expression)?;
    let op = expression.get_operator();
    let mut values = Vec::new();
    if val.get_type() == types::CSS_IDENT {
        let ident = val.get_ident()?.clone();
        if CssIdent::is_css_wide(&ident) {
            if expression.get_count() > 1 {
                return Err(value_error(&val, caller));
            }
            expression.next();
            return Ok(val);
        }
        if get_single_align_items_value(&ident).is_some()
            || CssIdent::get_ident(BASELINE) == ident
            || get_self_position(&ident).is_some()
        {
            expression.next();
            return Ok(val);
        }
        if get_baseline_qualifier(&ident).is_some() {
            values.push(val);
            if op != SPACE {
                return Err(operator_error(op));
            }
            expression.next();
            if expression.end() {
                return Err(unrecognize());
            }
            val = current_value(expression)?;
            if val.get_type() != types::CSS_IDENT
                || CssIdent::get_ident(BASELINE) != *val.get_ident()?
            {
                return Err(value_error(&val, caller));
            }
            values.push(val);
            expression.next();
            return Ok(CssValueList::with_values(values).into());
        }
        if get_overflow_position(&ident).is_some() {
            values.push(val);
            if op != SPACE {
                return Err(operator_error(op));
            }
            expression.next();
            if expression.end() {
                return Err(unrecognize());
            }
            val = current_value(expression)?;
            if val.get_type() != types::CSS_IDENT {
                return Err(value_error(&val, caller));
            }
            if get_self_position(val.get_ident()?).is_none() {
                return Err(value_error(&val, caller));
            }
            values.push(val);
            expression.next();
            return Ok(CssValueList::with_values(values).into());
        }
    }
    Err(value_error(&val, caller))
}
