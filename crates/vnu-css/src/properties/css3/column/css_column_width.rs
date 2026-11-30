//! Port of `org.w3c.css.properties.css3.CssColumnWidth`.

use crate::properties::common::find_ident;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, CssValue, ValueError, types};

pub const NAME: &str = "column-width";

pub const ALLOWED_VALUES: &[&str] = &["auto", "max-content", "min-content"];

/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<CssIdent> {
    find_ident(ident, ALLOWED_VALUES).map(CssIdent::get_ident)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let val = expression
        .get_value()
        .cloned()
        .ok_or_else(|| ValueError::npe_get_type("val"))?;
    if check && expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    match val.get_type() {
        types::CSS_NUMBER | types::CSS_LENGTH => {
            if val.get_type() == types::CSS_NUMBER {
                val.get_checkable_value()?.check_equals_zero(ac, NAME)?;
            }
            val.get_checkable_value()?.check_positiveness(ac, NAME)?;
        }
        types::CSS_FUNCTION => parse_fit_content_function(ac, &val, NAME)?,
        types::CSS_IDENT => {
            let ident = val.get_ident()?;
            if !CssIdent::is_css_wide(ident) && get_allowed_ident(ident).is_none() {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
        }
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
    }
    expression.next();
    Ok(())
}

/// `parseFitContentFunction(ac, value, caller)`.
pub fn parse_fit_content_function(
    ac: &mut ApplContext,
    value: &CssValue,
    caller: &str,
) -> Result<(), InvalidParam> {
    let function = value.get_function()?;
    let exp = function.get_parameters();
    if function.get_name() != "fit-content" || exp.get_count() > 1 {
        return Err(InvalidParam::new("function", &[]));
    }
    let val = exp
        .get_value()
        .ok_or_else(|| ValueError::npe_get_type("val"))?;
    match val.get_type() {
        types::CSS_NUMBER => val.get_checkable_value()?.check_equals_zero(ac, caller)?,
        types::CSS_PERCENTAGE | types::CSS_LENGTH => {}
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), caller])),
    }
    Ok(())
}
