//! Port of `org.w3c.css.properties.css3.CssBorderWidth`.

use crate::properties::common::find_ident;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, CssValue, ValueError, types};

// helper ported early by batch ab
pub const ALLOWED_VALUES: &[&str] = &["thin", "medium", "thick"];

// helper ported early by batch ab
/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<CssIdent> {
    find_ident(ident, ALLOWED_VALUES).map(CssIdent::get_ident)
}

// helper ported early by batch ab
/// `parseBorderSideWidth(ac, expression, check, caller)`.
pub fn parse_border_side_width(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
    caller: &str,
) -> Result<CssValue, InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let val = expression
        .get_value()
        .cloned()
        .ok_or_else(|| ValueError::npe_get_type("val"))?;
    match val.get_type() {
        types::CSS_NUMBER => val.get_checkable_value()?.check_equals_zero(ac, caller)?,
        types::CSS_LENGTH => val.get_checkable_value()?.check_positiveness(ac, caller)?,
        types::CSS_IDENT
            if {
                let id = val.get_ident()?;
                CssIdent::is_css_wide(id) || get_allowed_ident(id).is_some()
            } => {}
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), caller])),
    }
    expression.next();
    Ok(val)
}

pub const NAME: &str = "border-width";

/// `new CssBorderWidth(ac, expression, check)`: one to four widths.
pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
    if check && expression.get_count() > 4 {
        return Err(unrecognize());
    }
    let mut res = 0;
    let mut css_wide: Option<CssValue> = None;
    while res < 4 && !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_NUMBER => val.get_checkable_value()?.check_equals_zero(ac, NAME)?,
            types::CSS_LENGTH => val.get_checkable_value()?.check_positiveness(ac, NAME)?,
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if CssIdent::is_css_wide(id) {
                    css_wide = Some(val.clone());
                } else if get_allowed_ident(id).is_none() {
                    return Err(value_error(&val, NAME));
                }
            }
            _ => return Err(value_error(&val, NAME)),
        }
        res += 1;
        expression.next();
        if op != crate::values::operator::SPACE {
            return Err(operator_error(op));
        }
    }
    if res > 1
        && let Some(wide) = &css_wide
    {
        return Err(value_error(wide, NAME));
    }
    if res == 0 {
        return Err(unrecognize());
    }
    Ok(())
}
