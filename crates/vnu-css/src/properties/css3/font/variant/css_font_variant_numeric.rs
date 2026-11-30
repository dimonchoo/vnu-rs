//! Port of `org.w3c.css.properties.css3.CssFontVariantNumeric`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "font-variant-numeric";

/// `numericFigValues`.
pub const NUMERIC_FIG_VALUES: &[&str] = &["lining-nums", "oldstyle-nums"];
/// `numericSpaValues`.
pub const NUMERIC_SPA_VALUES: &[&str] = &["proportional-nums", "tabular-nums"];
/// `numericFraValues`.
pub const NUMERIC_FRA_VALUES: &[&str] = &["diagonal-fractions", "stacked-fractions"];

/// `getNumericFigValues(ident)`.
pub fn get_numeric_fig_values(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, NUMERIC_FIG_VALUES)
}

/// `getNumericSpaValues(ident)`.
pub fn get_numeric_spa_values(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, NUMERIC_SPA_VALUES)
}

/// `getNumericFraValues(ident)`.
pub fn get_numeric_fra_values(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, NUMERIC_FRA_VALUES)
}

/// `getAllowedValue(ident)`.
pub fn get_allowed_value(ident: &CssIdent) -> Option<&'static str> {
    if CssIdent::get_ident("slashed-zero") == *ident {
        return Some("slashed-zero");
    }
    if CssIdent::get_ident("ordinal") == *ident {
        return Some("ordinal");
    }
    get_numeric_fig_values(ident)
        .or_else(|| get_numeric_fra_values(ident))
        .or_else(|| get_numeric_spa_values(ident))
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 5 {
        return Err(unrecognize());
    }
    let (mut fra_value, mut fig_value, mut spa_value, mut zer_value, mut ord_value) =
        (false, false, false, false, false);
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
            if !fig_value {
                matched = get_numeric_fig_values(ident).is_some();
                fig_value = matched;
            }
            if !matched && !fra_value {
                matched = get_numeric_fra_values(ident).is_some();
                fra_value = matched;
            }
            if !matched && !spa_value {
                matched = get_numeric_spa_values(ident).is_some();
                spa_value = matched;
            }
            if !matched && !zer_value {
                matched = CssIdent::get_ident("slashed-zero") == *ident;
                zer_value = matched;
            }
            if !matched && !ord_value {
                matched = CssIdent::get_ident("ordinal") == *ident;
                ord_value = matched;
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
