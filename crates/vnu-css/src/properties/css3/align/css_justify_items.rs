//! Port of `org.w3c.css.properties.css3.CssJustifyItems`.

use super::{css_align_content, css_align_self};
use crate::properties::common::{current_value, find_ident, try_is_ident};
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, CssValue, CssValueList, types};

pub const NAME: &str = "justify-items";

pub const LEGACY: &str = "legacy";
pub const SINGLE_JUSTIFY_ITEMS_VALUES: &[&str] = &["normal", "stretch"];
pub const SELF_POSITION_EXTRAS: &[&str] = &["left", "right"];
pub const LEGACY_QUALIFIER: &[&str] = &["left", "right", "center"];

/// `getSelfPositionAddExtras(ident)`.
pub fn get_self_position_add_extras(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, SELF_POSITION_EXTRAS).or_else(|| css_align_self::get_self_position(ident))
}

/// `getLegacyQualifier(ident)`.
pub fn get_legacy_qualifier(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, LEGACY_QUALIFIER)
}

/// `getSingleJustifyItemsValue(ident)`.
pub fn get_single_justify_items_value(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, SINGLE_JUSTIFY_ITEMS_VALUES)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    parse_justify_items(ac, expression, NAME)?;
    if !expression.end() {
        return Err(unrecognize());
    }
    Ok(())
}

/// `parseJustifyItems(ac, expression, caller)`.
pub fn parse_justify_items(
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
        if get_single_justify_items_value(&ident).is_some() {
            expression.next();
            return Ok(val);
        }
        if CssIdent::get_ident(css_align_content::BASELINE) == ident {
            expression.next();
            return Ok(CssIdent::get_ident(css_align_content::BASELINE).into());
        }
        if get_legacy_qualifier(&ident).is_some() {
            expression.next();
            if expression.end() {
                return Ok(val);
            }
            values.push(val);
            val = current_value(expression)?;
            if !try_is_ident(&val, LEGACY)? {
                // Not consumed: the caller reports the leftover value.
                return Ok(val);
            }
            if op != SPACE {
                return Err(operator_error(op));
            }
            values.push(val);
            expression.next();
            return Ok(CssValueList::with_values(values).into());
        }
        if get_self_position_add_extras(&ident).is_some() {
            expression.next();
            return Ok(val);
        }
        if css_align_content::get_baseline_qualifier(&ident).is_some() {
            values.push(val);
            if op != SPACE {
                return Err(operator_error(op));
            }
            expression.next();
            if expression.end() {
                return Err(unrecognize());
            }
            val = current_value(expression)?;
            if !try_is_ident(&val, css_align_content::BASELINE)? {
                return Err(value_error(&val, caller));
            }
            values.push(val);
            expression.next();
            return Ok(CssValueList::with_values(values).into());
        }
        if css_align_content::get_overflow_position(&ident).is_some() {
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
            if get_self_position_add_extras(val.get_ident()?).is_none() {
                return Err(value_error(&val, caller));
            }
            values.push(val);
            expression.next();
            return Ok(CssValueList::with_values(values).into());
        }
        if CssIdent::get_ident(LEGACY) == ident {
            let legacy: CssValue = CssIdent::get_ident(LEGACY).into();
            expression.next();
            if expression.end() {
                return Ok(val);
            }
            val = current_value(expression)?;
            if val.get_type() != types::CSS_IDENT {
                return Ok(legacy);
            }
            if get_legacy_qualifier(val.get_ident()?).is_none() {
                return Ok(legacy);
            }
            if op != SPACE {
                return Err(operator_error(op));
            }
            values.push(legacy);
            values.push(val);
            expression.next();
            return Ok(CssValueList::with_values(values).into());
        }
    }
    Err(value_error(&val, caller))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expr(idents: &[&str]) -> CssExpression {
        let mut e = CssExpression::new();
        for s in idents {
            e.add_value(CssIdent::get_ident(s));
        }
        e.starts();
        e
    }

    #[test]
    fn legacy_forms() {
        let mut ac = ApplContext::default();
        for v in [
            &["legacy"][..],
            &["legacy", "left"],
            &["center", "legacy"],
            &["first", "baseline"],
            &["unsafe", "self-end"],
            &["right"],
        ] {
            assert!(parse(&mut ac, &mut expr(v), true).is_ok(), "{v:?}");
        }
    }

    #[test]
    fn leftover_is_unrecognized() {
        let mut ac = ApplContext::default();
        let e = parse(&mut ac, &mut expr(&["legacy", "top"]), true).unwrap_err();
        assert_eq!(e.error_type, "unrecognize");
        let e = parse(&mut ac, &mut expr(&["left", "right"]), true).unwrap_err();
        assert_eq!(e.error_type, "unrecognize");
        let e = parse(&mut ac, &mut expr(&["first", "left"]), true).unwrap_err();
        assert_eq!(e.error_type, "value");
    }
}
