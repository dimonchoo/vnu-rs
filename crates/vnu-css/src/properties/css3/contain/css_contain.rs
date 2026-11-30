//! Port of `org.w3c.css.properties.css3.CssContain`.

use crate::properties::common::find_ident;
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, ValueError, types};

pub const NAME: &str = "contain";

pub const ALLOWED_SINGLE_VALUES: &[&str] = &["none", "strict", "content"];
pub const ALLOWED_MULTIPLE_VALUES: &[&str] = &["size", "inline-size", "layout", "paint", "style"];

/// `getAllowedSingleIdent(ident)`.
pub fn get_allowed_single_ident(ident: &CssIdent) -> Option<CssIdent> {
    find_ident(ident, ALLOWED_SINGLE_VALUES).map(CssIdent::get_ident)
}

/// `getAllowedMultipleIdent(ident)`.
pub fn get_allowed_multiple_ident(ident: &CssIdent) -> Option<CssIdent> {
    find_ident(ident, ALLOWED_MULTIPLE_VALUES).map(CssIdent::get_ident)
}

/// `isExclusiveIdent(ident)`.
pub fn is_exclusive_ident(ident: &CssIdent) -> bool {
    CssIdent::get_ident("size") == *ident || CssIdent::get_ident("inline-size") == *ident
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    let mut got_exclusive = false;
    let mut idvalues: Vec<CssIdent> = Vec::new();
    let current = |e: &CssExpression| e.get_value().map_or("null".to_string(), |v| v.to_string());
    while !expression.end() {
        let val = expression
            .get_value()
            .cloned()
            .ok_or_else(|| ValueError::npe_get_type("val"))?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
        }
        let id = val.get_ident()?;
        if CssIdent::is_css_wide(id) || get_allowed_single_ident(id).is_some() {
            if expression.get_count() > 1 {
                return Err(InvalidParam::new("value", &[&current(expression), NAME]));
            }
            expression.next();
            continue;
        }
        let Some(ident) = get_allowed_multiple_ident(id) else {
            return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
        };
        if idvalues.contains(&ident) {
            return Err(InvalidParam::new("value", &[&current(expression), NAME]));
        }
        if is_exclusive_ident(&ident) {
            if got_exclusive {
                return Err(InvalidParam::new("value", &[&current(expression), NAME]));
            }
            got_exclusive = true;
        }
        idvalues.push(ident);
        if op != SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string(), NAME]));
        }
        expression.next();
    }
    Ok(())
}
