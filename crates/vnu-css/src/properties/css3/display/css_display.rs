//! Port of `org.w3c.css.properties.css3.CssDisplay`.

use crate::properties::common::find_ident;
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, ValueError, types};

pub const NAME: &str = "display";

pub const DISPLAY_OUTSIDE: &[&str] = &["block", "inline", "run-in"];
pub const DISPLAY_INSIDE: &[&str] = &[
    "flow",
    "flow-root",
    "table",
    "flex",
    "grid",
    "ruby",
    "subgrid",
];
pub const DISPLAY_LISTITEM: &[&str] = &["list-item"];
pub const DISPLAY_INTERNAL: &[&str] = &[
    "table-row-group",
    "table-header-group",
    "table-footer-group",
    "table-row",
    "table-cell",
    "table-column-group",
    "table-column",
    "table-caption",
    "ruby-base",
    "ruby-text",
    "ruby-base-container",
    "ruby-text-container",
];
pub const DISPLAY_BOX: &[&str] = &["contents", "none"];
pub const DISPLAY_LEGACY: &[&str] = &[
    "inline-block",
    "inline-list-item",
    "inline-table",
    "inline-flex",
    "inline-grid",
];
pub const DISPLAY_FLOW: &[&str] = &["flow", "flow-root"];

/// `getMatchingIdentInArray(ident, identArray)`.
pub fn get_matching_ident_in_array(ident: &CssIdent, ident_array: &[&str]) -> Option<CssIdent> {
    find_ident(ident, ident_array).map(CssIdent::get_ident)
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let count = expression.get_count();
    if check && count > 3 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut inside = false;
    let mut outside = false;
    let mut listitem = false;
    let mut flow = false;
    while !expression.end() {
        let val = expression
            .get_value()
            .cloned()
            .ok_or_else(|| ValueError::npe_get_type("val"))?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
        }
        let id_val = val.get_ident()?;
        let value_err = || InvalidParam::new("value", &[&id_val.to_string(), NAME]);
        // Only `inherit` here: the other CSS-wide keywords fall through.
        let single = count == 1
            && (CssIdent::get_ident("inherit") == *id_val
                || get_matching_ident_in_array(id_val, DISPLAY_BOX).is_some()
                || get_matching_ident_in_array(id_val, DISPLAY_INTERNAL).is_some()
                || get_matching_ident_in_array(id_val, DISPLAY_LEGACY).is_some());
        if !single {
            if get_matching_ident_in_array(id_val, DISPLAY_OUTSIDE).is_some() {
                if outside {
                    return Err(value_err());
                }
                outside = true;
            } else if get_matching_ident_in_array(id_val, DISPLAY_LISTITEM).is_some() {
                if listitem || (inside && !flow) {
                    return Err(value_err());
                }
                listitem = true;
            } else {
                if inside || get_matching_ident_in_array(id_val, DISPLAY_INSIDE).is_none() {
                    return Err(value_err());
                }
                inside = true;
                flow = get_matching_ident_in_array(id_val, DISPLAY_FLOW).is_some();
            }
        }
        if op != SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
        expression.next();
    }
    Ok(())
}
