//! Port of `org.w3c.css.properties.css3.CssTouchAction`.

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, operator::SPACE, types};

pub const NAME: &str = "touch-action";

/// `allowed_vertical_values` (Java's naming: these are the `pan-x` ones).
pub const ALLOWED_VERTICAL_VALUES: &[&str] = &["pan-x", "pan-left", "pan-right"];
/// `allowed_horizontal_values` (the `pan-y` ones).
pub const ALLOWED_HORIZONTAL_VALUES: &[&str] = &["pan-y", "pan-up", "pan-down"];
pub const ALLOWED_VALUES: &[&str] = &["auto", "none", "manipulation"];

/// `CssTouchAction.getAllowedHorizontalIdent(ident)`.
pub fn get_allowed_horizontal_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_HORIZONTAL_VALUES)
}

/// `CssTouchAction.getAllowedVerticalIdent(ident)`.
pub fn get_allowed_vertical_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VERTICAL_VALUES)
}

/// `CssTouchAction.getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 3 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut got_vertical = false;
    let mut got_horizontal = false;
    let mut got_pinch_zoom = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if op != SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string(), NAME]));
        }
        if val.get_type() != types::CSS_IDENT {
            return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
        }
        let id = val.get_ident()?;
        let repeated = if CssIdent::is_css_wide(id) || get_allowed_ident(id).is_some() {
            expression.get_count() > 1
        } else if get_allowed_horizontal_ident(id).is_some() {
            std::mem::replace(&mut got_horizontal, true)
        } else if get_allowed_vertical_ident(id).is_some() {
            std::mem::replace(&mut got_vertical, true)
        } else if CssIdent::get_ident("pinch-zoom") == *id {
            std::mem::replace(&mut got_pinch_zoom, true)
        } else {
            true
        };
        if repeated {
            return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
        }
        expression.next();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::CssValue;

    fn run(values: &[&str]) -> Result<(), InvalidParam> {
        let mut e = CssExpression::new();
        for v in values {
            e.add_value(CssValue::from(CssIdent::get_ident(v)));
        }
        parse(&mut ApplContext::default(), &mut e, true)
    }

    #[test]
    fn pan_combinations() {
        assert!(run(&["pan-x", "pan-y", "pinch-zoom"]).is_ok());
        assert!(run(&["manipulation"]).is_ok());
        assert!(run(&["pan-x", "pan-left"]).is_err());
        assert!(run(&["auto", "pan-x"]).is_err());
        assert!(run(&["pan-z"]).is_err());
    }
}
