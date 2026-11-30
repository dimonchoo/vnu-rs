//! Port of `org.w3c.css.properties.css3.CssFontSizeAdjust`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "font-size-adjust";

/// `_optionalIdentValues`.
pub const OPTIONAL_IDENT_VALUES: &[&str] = &[
    "ex-height",
    "cap-height",
    "ch-width",
    "ic-width",
    "ic-height",
];

/// `getOptionalIdent(ident)`.
pub fn get_optional_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, OPTIONAL_IDENT_VALUES)
}

/// `getAllowedIdent(ident)`: `from-font`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, &["from-font"])
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    let mut got_option = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if expression.get_count() == 1 {
                    if !CssIdent::is_css_wide(id)
                        && get_allowed_ident(id).is_none()
                        && CssIdent::get_ident("none") != *id
                    {
                        return Err(value_error(&val, NAME));
                    }
                } else if !got_option {
                    got_option = get_optional_ident(id).is_some();
                    if !got_option {
                        return Err(value_error(&val, NAME));
                    }
                } else if get_allowed_ident(id).is_none() {
                    return Err(value_error(&val, NAME));
                }
            }
            types::CSS_NUMBER => val.get_checkable_value()?.check_positiveness(ac, NAME)?,
            _ => return Err(value_error(&val, NAME)),
        }
        if op != SPACE {
            // `new InvalidParamException("operator", op, getPropertyName(), ac)`
            return Err(InvalidParam::new("operator", &[&op.to_string(), NAME]));
        }
        expression.next();
    }
    Ok(())
}
