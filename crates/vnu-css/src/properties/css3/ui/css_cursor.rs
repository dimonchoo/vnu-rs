//! Port of `org.w3c.css.properties.css3.CssCursor`.

use crate::properties::common::find_ident;
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::{COMMA, SPACE};
use crate::values::{CssExpression, CssIdent, ValueError, types};

pub const NAME: &str = "cursor";

pub const ALLOWED_VALUES: &[&str] = &[
    "auto",
    "default",
    "none",
    "context-menu",
    "help",
    "pointer",
    "progress",
    "wait",
    "cell",
    "crosshair",
    "text",
    "vertical-text",
    "alias",
    "copy",
    "move",
    "no-drop",
    "not-allowed",
    "grab",
    "grabbing",
    "e-resize",
    "n-resize",
    "ne-resize",
    "nw-resize",
    "s-resize",
    "se-resize",
    "sw-resize",
    "w-resize",
    "ew-resize",
    "ns-resize",
    "nesw-resize",
    "nwse-resize",
    "col-resize",
    "row-resize",
    "all-scroll",
    "zoom-in",
    "zoom-out",
];

/// `getMatchingIdent(ident)`.
pub fn get_matching_ident(ident: &CssIdent) -> Option<CssIdent> {
    find_ident(ident, ALLOWED_VALUES).map(CssIdent::get_ident)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    let mut last_ident: Option<CssIdent> = None;
    // Java tests `value != inherit`; a CSS-wide keyword is the only way to
    // set `value` before the end of the loop.
    let mut got_wide = false;
    while !expression.end() {
        let val = expression
            .get_value()
            .cloned()
            .ok_or_else(|| ValueError::npe_get_type("val"))?;
        let mut op = expression.get_operator();
        match val.get_type() {
            types::CSS_URL | types::CSS_IMAGE => {
                if last_ident.is_some() {
                    return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
                }
                if op == SPACE {
                    let mut exp = CssExpression::new();
                    exp.add_value(val.clone());
                    while expression.get_remaining_count() > 1 && op == SPACE {
                        expression.next();
                        let v = expression
                            .get_value()
                            .cloned()
                            .ok_or_else(|| ValueError::npe_get_type("val"))?;
                        exp.add_value(v);
                        op = expression.get_operator();
                    }
                    parse_cursor_uri(ac, &mut exp, NAME)?;
                }
            }
            types::CSS_IDENT if CssIdent::is_css_wide(val.get_ident()?) => {
                if expression.get_count() > 1 {
                    return Err(InvalidParam::new("value", &["inherit", NAME]));
                }
                got_wide = true;
            }
            types::CSS_IDENT if last_ident.is_none() => {
                last_ident = get_matching_ident(val.get_ident()?);
                if last_ident.is_none() {
                    return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
                }
            }
            _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
        }
        expression.next();
        if !expression.end() && op != COMMA {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
    }
    if !got_wide && last_ident.is_none() {
        return Err(InvalidParam::new(
            "value",
            &[&expression.to_string_from_start(), NAME],
        ));
    }
    Ok(())
}

/// `parseCursorURI(ac, expression, caller)`: `<url> <x> <y>`.
fn parse_cursor_uri(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    if expression.get_count() != 3 {
        return Err(InvalidParam::new(
            "value",
            &[&expression.to_string_from_start(), caller],
        ));
    }
    let val = expression
        .get_value()
        .cloned()
        .ok_or_else(|| ValueError::npe_get_type("val"))?;
    if val.get_type() != types::CSS_URL && val.get_type() != types::CSS_IMAGE {
        return Err(InvalidParam::new("value", &[&val.to_string(), caller]));
    }
    expression.next();
    for _ in 0..2 {
        let val = expression
            .get_value()
            .cloned()
            .ok_or_else(|| ValueError::npe_get_type("val"))?;
        if val.get_type() != types::CSS_NUMBER {
            return Err(InvalidParam::new("value", &[&val.to_string(), caller]));
        }
        expression.next();
    }
    Ok(())
}
