//! Port of `org.w3c.css.properties.css3.CssFontFamily`.

use crate::properties::common::{current_value, empty_list_get, operator_error, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::{COMMA, SPACE};
use crate::values::{CssExpression, CssIdent, CssValue, types};

pub const NAME: &str = "font-family";

// helper ported early by batch ae

/// `_generic_complete` followed by `_generic_incomplete` (`genericNames`).
pub const GENERIC_NAMES: &[&str] = &[
    "serif",
    "sans-serif",
    "system-ui",
    "cursive",
    "fantasy",
    "math",
    "monospace",
    "ui-serif",
    "ui-sans-serif",
    "ui-monospace",
    "ui-rounded",
];

/// `getGenericFontName(ident)`.
pub fn get_generic_font_name(ident: &CssIdent) -> Option<&'static str> {
    crate::properties::common::find_ident(ident, GENERIC_NAMES)
}

/// `_generic_script_specific`.
pub const GENERIC_SCRIPT_SPECIFIC: &[&str] = &["fangsong", "kai", "khmer-mul", "nastaliq"];

/// `getGenericScriptSpecificName(ident)`.
pub fn get_generic_script_specific_name(ident: &CssIdent) -> Option<&'static str> {
    crate::properties::common::find_ident(ident, GENERIC_SCRIPT_SPECIFIC)
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    let mut count = 0;
    // `checkValues`: the first single CSS-wide identifier of the list.
    let mut first_wide: Option<CssValue> = None;
    while !expression.end() {
        let mut op = expression.get_operator();
        let mut val = current_value(expression)?;
        match val.get_type() {
            // A quoted generic name is only a warning.
            types::CSS_STRING => {}
            types::CSS_FUNCTION => {
                let f = val.get_function()?;
                // Java: "generic".equals(f.getName()), case-sensitive.
                if f.get_name() != "generic" {
                    return Err(value_error(&val, NAME));
                }
                let fexp = f.get_parameters();
                if fexp.get_count() != 1 {
                    return Err(value_error(&val, NAME));
                }
                let v = current_value(fexp)?;
                if v.get_type() != types::CSS_IDENT
                    || get_generic_script_specific_name(v.get_ident()?).is_none()
                {
                    return Err(value_error(&val, NAME));
                }
            }
            types::CSS_IDENT => {
                let first = val.clone();
                let mut words = 1;
                while op == SPACE && expression.get_remaining_count() > 1 {
                    expression.next();
                    op = expression.get_operator();
                    val = current_value(expression)?;
                    if val.get_type() != types::CSS_IDENT {
                        return Err(value_error(&val, NAME));
                    }
                    words += 1;
                }
                // Several words become a string ("with-space" warning).
                if words == 1 && first_wide.is_none() && CssIdent::is_css_wide(first.get_ident()?) {
                    first_wide = Some(first);
                }
            }
            _ => return Err(value_error(&val, NAME)),
        }
        count += 1;
        expression.next();
        if !expression.end() && op != COMMA {
            return Err(operator_error(op));
        }
    }
    if count > 1
        && let Some(val) = first_wide
    {
        return Err(value_error(&val, NAME));
    }
    if count == 0 {
        // `values.get(0)` on an empty list.
        return Err(empty_list_get());
    }
    Ok(())
}
