//! Port of `org.w3c.css.properties.css3.CssFontFeatureSettings`.

// helper ported early by batch ae

use crate::properties::common::{current_value, operator_error, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::{COMMA, SPACE};
use crate::values::{CssExpression, CssIdent, CssLayerList, CssValue, CssValueList, types};

pub const NAME: &str = "font-feature-settings";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    parse_font_feature_settings(ac, expression, NAME)?;
    Ok(())
}

/// `getAllowedValue(ident)`: `on` or `off`.
pub fn get_allowed_value(ident: &CssIdent) -> Option<&'static str> {
    crate::properties::common::find_ident(ident, &["on", "off"])
}

/// `parseFontFeatureSettings(ac, expression, caller)`; `None` is Java's
/// `null` (empty expression).
pub fn parse_font_feature_settings(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<Option<CssValue>, InvalidParam> {
    let mut values: Vec<CssValue> = Vec::new();
    let mut layervalues: Vec<CssValue> = Vec::new();
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if CssIdent::is_css_wide(id) || *id == CssIdent::get_ident("normal") {
                    if expression.get_count() != 1 {
                        return Err(value_error(&val, caller));
                    }
                    return Ok(Some(val));
                }
                if layervalues.len() == 1 && get_allowed_value(id).is_some() {
                    layervalues.push(val.clone());
                } else {
                    return Err(value_error(&val, caller));
                }
            }
            types::CSS_NUMBER => {
                if layervalues.len() != 1 {
                    return Err(value_error(&val, caller));
                }
                layervalues.push(val.clone());
            }
            types::CSS_STRING => {
                // Java: `s.toString().length()` counts the quotes, in UTF-16 units.
                if val.get_string()?.to_string().encode_utf16().count() != 6 {
                    return Err(value_error(&val, caller));
                }
                layervalues.push(val.clone());
            }
            _ => return Err(value_error(&val, caller)),
        }
        expression.next();
        if !layervalues.is_empty() {
            if layervalues.len() == 2 || (layervalues.len() == 1 && op == COMMA) {
                if layervalues.len() == 1 {
                    values.push(val);
                    layervalues.clear();
                } else {
                    values.push(CssValueList::with_values(std::mem::take(&mut layervalues)).into());
                }
                if !expression.end() && op != COMMA {
                    return Err(operator_error(op));
                }
            } else if op != SPACE {
                return Err(operator_error(op));
            }
        }
    }
    if layervalues.len() == 1 {
        values.push(layervalues.remove(0));
    }
    if !values.is_empty() {
        return Ok(Some(if values.len() == 1 {
            values.remove(0)
        } else {
            CssLayerList::with_values(values).into()
        }));
    }
    Ok(None)
}
