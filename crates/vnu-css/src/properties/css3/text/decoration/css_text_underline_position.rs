//! Port of `org.w3c.css.properties.css3.CssTextUnderlinePosition`.

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, operator::SPACE, types};

pub const NAME: &str = "text-underline-position";

pub const HORIZONTAL_VALUES: &[&str] = &["left", "right"];
pub const VERTICAL_VALUES: &[&str] = &["under", "from-font"];

/// `CssTextUnderlinePosition.getHorizontalValue(ident)`.
pub fn get_horizontal_value(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, HORIZONTAL_VALUES)
}

/// `CssTextUnderlinePosition.getVerticalValue(ident)`.
pub fn get_vertical_value(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, VERTICAL_VALUES)
}

/// `CssTextUnderlinePosition.getAllowedValue(ident)`.
pub fn get_allowed_value(ident: &CssIdent) -> Option<&'static str> {
    if CssIdent::get_ident("auto") == *ident {
        return Some("auto");
    }
    get_horizontal_value(ident).or_else(|| get_vertical_value(ident))
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 4 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut val = current_value(expression)?;
    let mut op = expression.get_operator();
    if val.get_type() != types::CSS_IDENT {
        return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
    }
    let mut ident = val.get_ident()?.clone();
    if CssIdent::is_css_wide(&ident) || CssIdent::get_ident("auto") == ident {
        if check && expression.get_count() != 1 {
            return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
        }
    } else {
        let mut got_ver = false;
        let mut got_hor = false;
        let mut nbgot = 0;
        loop {
            let mut matched = false;
            if !got_ver {
                matched = get_vertical_value(&ident).is_some();
                got_ver = matched;
            }
            if !matched && !got_hor {
                matched = get_horizontal_value(&ident).is_some();
                got_hor = matched;
            }
            if !matched {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
            nbgot += 1;
            if expression.get_remaining_count() == 1 || (!check && nbgot == 2) {
                break;
            }
            if op != SPACE {
                return Err(InvalidParam::new("operator", &[&op.to_string()]));
            }
            expression.next();
            val = current_value(expression)?;
            op = expression.get_operator();
            if val.get_type() != types::CSS_IDENT {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
            ident = val.get_ident()?.clone();
            if expression.end() {
                break;
            }
        }
    }
    expression.next();
    Ok(())
}
