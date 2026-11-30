//! Port of `org.w3c.css.properties.css3.CssFontVariantLigatures`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "font-variant-ligatures";

/// `commonLigValues`.
pub const COMMON_LIG_VALUES: &[&str] = &["common-ligatures", "no-common-ligatures"];
/// `discretionaryLigValues`.
pub const DISCRETIONARY_LIG_VALUES: &[&str] =
    &["discretionary-ligatures", "no-discretionary-ligatures"];
/// `historicalLigValues`.
pub const HISTORICAL_LIG_VALUES: &[&str] = &["historical-ligatures", "no-historical-ligatures"];
/// `contextualAltValues`.
pub const CONTEXTUAL_ALT_VALUES: &[&str] = &["contextual", "no-contextual"];

/// `getCommonLigValues(ident)`.
pub fn get_common_lig_values(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, COMMON_LIG_VALUES)
}

/// `getDiscretionaryLigValues(ident)`.
pub fn get_discretionary_lig_values(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, DISCRETIONARY_LIG_VALUES)
}

/// `getHistoricalLigValues(ident)`.
pub fn get_historical_lig_values(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, HISTORICAL_LIG_VALUES)
}

/// `getContextualAltValues(ident)`.
pub fn get_contextual_alt_values(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, CONTEXTUAL_ALT_VALUES)
}

/// `getAllowedValue(ident)`.
pub fn get_allowed_value(ident: &CssIdent) -> Option<&'static str> {
    if CssIdent::get_ident("none") == *ident {
        return Some("none");
    }
    get_common_lig_values(ident)
        .or_else(|| get_discretionary_lig_values(ident))
        .or_else(|| get_historical_lig_values(ident))
        .or_else(|| get_contextual_alt_values(ident))
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 4 {
        return Err(unrecognize());
    }
    let (mut hist_value, mut common_value, mut disc_value, mut alt_value) =
        (false, false, false, false);
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(value_error(&val, NAME));
        }
        let ident = val.get_ident()?;
        if CssIdent::is_css_wide(ident)
            || CssIdent::get_ident("normal") == *ident
            || CssIdent::get_ident("none") == *ident
        {
            if expression.get_count() != 1 {
                return Err(value_error(&val, NAME));
            }
        } else {
            let mut matched = false;
            if !common_value {
                matched = get_common_lig_values(ident).is_some();
                common_value = matched;
            }
            if !matched && !hist_value {
                matched = get_historical_lig_values(ident).is_some();
                hist_value = matched;
            }
            if !matched && !disc_value {
                matched = get_discretionary_lig_values(ident).is_some();
                disc_value = matched;
            }
            if !matched && !alt_value {
                matched = get_contextual_alt_values(ident).is_some();
                alt_value = matched;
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
