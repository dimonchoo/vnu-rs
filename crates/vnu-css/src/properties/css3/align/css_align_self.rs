//! Port of `org.w3c.css.properties.css3.CssAlignSelf`.

use super::css_align_content::{BASELINE, get_baseline_qualifier, get_overflow_position};
use crate::properties::common::{current_value, find_ident};
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, CssValue, CssValueList, types};

pub const NAME: &str = "align-self";

pub const SINGLE_ALIGN_SELF_VALUES: &[&str] = &["auto", "stretch"];
pub const SELF_POSITION: &[&str] = &[
    "center",
    "start",
    "end",
    "self-start",
    "self-end",
    "flex-start",
    "flex-end",
    "normal",
];
pub const ANCHOR_CENTER: &str = "anchor-center";

pub fn get_single_align_self_value(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, SINGLE_ALIGN_SELF_VALUES)
}

pub fn get_self_position(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, SELF_POSITION)
}

pub fn get_self_position_or_anchor_center(ident: &CssIdent) -> Option<&'static str> {
    if CssIdent::get_ident(ANCHOR_CENTER) == *ident {
        return Some(ANCHOR_CENTER);
    }
    get_self_position(ident)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    parse_align_self(ac, expression, NAME)?;
    if !expression.end() {
        return Err(unrecognize());
    }
    Ok(())
}

/// `parseAlignSelf(ac, expression, caller)`.
pub fn parse_align_self(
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
        if get_single_align_self_value(&ident).is_some() {
            expression.next();
            return Ok(val);
        }
        if CssIdent::get_ident(BASELINE) == ident {
            expression.next();
            return Ok(CssIdent::get_ident(BASELINE).into());
        }
        if get_self_position_or_anchor_center(&ident).is_some() {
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
            if get_self_position_or_anchor_center(val.get_ident()?).is_none() {
                return Err(value_error(&val, caller));
            }
            values.push(val);
            expression.next();
            return Ok(CssValueList::with_values(values).into());
        }
    }
    Err(value_error(&val, caller))
}
