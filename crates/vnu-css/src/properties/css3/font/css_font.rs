//! Port of `org.w3c.css.properties.css3.CssFont`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, operator_error, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

use crate::properties::css3::{
    css_font_family, css_font_size, css_font_style, css_font_weight, css_font_width,
    css_line_height,
};

pub const NAME: &str = "font";

/// `_systemFonts`.
pub const SYSTEM_FONTS: &[&str] = &[
    "caption",
    "icon",
    "menu",
    "message-box",
    "small-caption",
    "status-bar",
];

/// `getSystemFont(ident)` (Java: `Arrays.binarySearch` on the sorted table,
/// which is a membership test).
pub fn get_system_font(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, SYSTEM_FONTS)
}

/// `css21.CssFontVariant.getAllowedFontVariant(ident)`.
fn get_allowed_font_variant(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, &["small-caps", "normal"])
}

fn one_value(val: &crate::values::CssValue) -> CssExpression {
    let mut e = CssExpression::new();
    e.add_value(val.clone());
    e
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let mut got_style = false;
    let mut got_variant = false;
    let mut got_weight = false;
    let mut got_width = false;
    let mut got_size = false;
    let mut got_line_height = false;
    let mut state = 0;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        let mut ty = val.get_type();
        if ty == types::CSS_NUMBER && !val.get_checkable_value()?.is_zero() {
            if state == 0 && !got_weight {
                css_font_weight::parse(ac, &mut one_value(&val), false)?;
                got_weight = true;
            } else {
                return Err(value_error(&val, NAME));
            }
        } else {
            if ty == types::CSS_NUMBER {
                // Zero falls through to the length case.
                ty = types::CSS_LENGTH;
            }
            match ty {
                types::CSS_IDENT => {
                    let id = val.get_ident()?.clone();
                    if CssIdent::is_css_wide(&id) {
                        if expression.get_count() != 1 {
                            return Err(value_error(&val, NAME));
                        }
                    } else if get_system_font(&id).is_some() {
                        if expression.get_count() != 1 {
                            let s = val.to_string();
                            return Err(InvalidParam::new(
                                "system-font-keyword-not-sole-value",
                                &[&s, &s],
                            ));
                        }
                    } else if state == 0 && CssIdent::get_ident("normal") == id {
                        // gotNormal: only fills the longhands.
                    } else if state == 0 && css_font_style::get_matching_ident(&id).is_some() {
                        if got_style {
                            return Err(value_error(&val, NAME));
                        }
                        let next_val = expression.get_next_value().cloned();
                        if let Some(next_val) = next_val
                            && next_val.get_type() == types::CSS_ANGLE
                        {
                            let mut nex = one_value(&val);
                            expression.next();
                            nex.add_value(next_val);
                            // Java catches any exception here.
                            if css_font_style::parse(ac, &mut nex, false).is_err() {
                                return Err(value_error(&val, NAME));
                            }
                        }
                        got_style = true;
                    } else if state == 0 && get_allowed_font_variant(&id).is_some() {
                        if got_variant {
                            return Err(value_error(&val, NAME));
                        }
                        got_variant = true;
                    } else if state == 0 && css_font_weight::get_allowed_value(&id).is_some() {
                        if got_weight {
                            return Err(value_error(&val, NAME));
                        }
                        got_weight = true;
                    } else if state == 0 && css_font_width::get_allowed_value(&id).is_some() {
                        if got_width {
                            return Err(value_error(&val, NAME));
                        }
                        got_width = true;
                    } else if state == 0 && css_font_size::get_allowed_value(&id).is_some() {
                        state = 1;
                        if got_size {
                            return Err(value_error(&val, NAME));
                        }
                        got_size = true;
                    } else if state == 1 {
                        css_font_family::parse(ac, expression, check)?;
                        state = 2;
                        continue;
                    } else {
                        return Err(value_error(&val, NAME));
                    }
                }
                types::CSS_SWITCH => {
                    if !got_size || state != 1 || got_line_height {
                        return Err(value_error(&val, NAME));
                    }
                    expression.next();
                    if expression.end() {
                        return Err(value_error(&*expression, NAME));
                    }
                    let mut nex = one_value(&current_value(expression)?);
                    css_line_height::parse(ac, &mut nex, false)?;
                    got_line_height = true;
                    state = 1;
                }
                types::CSS_PERCENTAGE | types::CSS_LENGTH => {
                    if state == 0 && !got_size {
                        css_font_size::parse(ac, &mut one_value(&val), false)?;
                        state = 1;
                        got_size = true;
                    } else {
                        return Err(value_error(&val, NAME));
                    }
                }
                types::CSS_STRING if state == 1 => {
                    css_font_family::parse(ac, expression, check)?;
                    state = 2;
                    continue;
                }
                _ => return Err(value_error(&val, NAME)),
            }
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    Ok(())
}
