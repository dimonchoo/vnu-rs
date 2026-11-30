//! Port of `org.w3c.css.properties.css3.CssGlyphOrientationVertical`.

use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{BigDecimal, CssExpression, CssIdent, CssValue, types};

pub const NAME: &str = "glyph-orientation-vertical";

/// `getAllowedNumberValue(v)`: a raw number equal (scale-aware) to 0 or 90.
pub fn get_allowed_number_value(v: &CssValue) -> Result<bool, InvalidParam> {
    if v.get_raw_type() != types::CSS_NUMBER {
        return Ok(false);
    }
    let n = v.get_number()?;
    let d = n.get_big_decimal_value();
    Ok(*d == BigDecimal::from_i64(0) || *d == BigDecimal::from_i64(90))
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    match val.get_type() {
        // Java checks angles with `getAllowedNumberValue` too, so a raw
        // angle is always rejected.
        types::CSS_NUMBER | types::CSS_ANGLE => {
            if val.get_raw_type() == val.get_type() && !get_allowed_number_value(&val)? {
                return Err(value_error(&val, NAME));
            }
        }
        types::CSS_IDENT => {
            let id = val.get_ident()?;
            if !CssIdent::is_css_wide(id) && CssIdent::get_ident("auto") != *id {
                return Err(value_error(&val, NAME));
            }
        }
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}
