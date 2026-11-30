//! Port of `org.w3c.css.properties.css3.CssFontVariantEastAsian`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "font-variant-east-asian";

/// `eastAsianVariantValues`.
pub const EAST_ASIAN_VARIANT_VALUES: &[&str] = &[
    "jis78",
    "jis83",
    "jis90",
    "jis04",
    "simplified",
    "traditional",
];

/// `eastAsianWidthValues`.
pub const EAST_ASIAN_WIDTH_VALUES: &[&str] = &["full-width", "proportional-width"];

/// `getEastAsianVariantValue(ident)`.
pub fn get_east_asian_variant_value(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, EAST_ASIAN_VARIANT_VALUES)
}

/// `getEastAsianWidthValue(ident)`.
pub fn get_east_asian_width_value(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, EAST_ASIAN_WIDTH_VALUES)
}

/// `getAllowedValue(ident)`.
pub fn get_allowed_value(ident: &CssIdent) -> Option<&'static str> {
    if CssIdent::get_ident("ruby") == *ident {
        return Some("ruby");
    }
    get_east_asian_width_value(ident).or_else(|| get_east_asian_variant_value(ident))
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 3 {
        return Err(unrecognize());
    }
    let (mut var_value, mut wid_value, mut rub_value) = (false, false, false);
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(value_error(&val, NAME));
        }
        let ident = val.get_ident()?;
        if CssIdent::is_css_wide(ident) || CssIdent::get_ident("normal") == *ident {
            if expression.get_count() != 1 {
                return Err(value_error(&val, NAME));
            }
        } else {
            let mut matched = false;
            if !var_value {
                matched = get_east_asian_variant_value(ident).is_some();
                var_value = matched;
            }
            if !matched && !wid_value {
                matched = get_east_asian_width_value(ident).is_some();
                wid_value = matched;
            }
            if !matched && !rub_value {
                matched = CssIdent::get_ident("ruby") == *ident;
                rub_value = matched;
            }
            if !matched {
                return Err(value_error(&val, NAME));
            }
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    Ok(())
}
