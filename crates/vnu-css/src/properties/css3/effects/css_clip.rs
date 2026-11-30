//! Port of `org.w3c.css.properties.css3.CssClip`.

use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::{COMMA, SPACE};
use crate::values::{CssExpression, CssIdent, ValueError, types};

pub const NAME: &str = "clip";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let val = expression
        .get_value()
        .cloned()
        .ok_or_else(|| ValueError::npe_get_type("val"))?;
    match val.get_type() {
        types::CSS_FUNCTION => {
            let mut func = val.get_function()?;
            if !func.get_name().to_lowercase().eq("rect") {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
            check_shape(ac, func.get_parameters_mut(), NAME)?;
        }
        types::CSS_IDENT => {
            let ident = val.get_ident()?;
            if !CssIdent::is_css_wide(ident) && CssIdent::get_ident("auto") != *ident {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
        }
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
    }
    Ok(())
}

/// `checkShape(ac, expression, caller)`: the four `rect()` offsets.
pub fn check_shape(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    if expression.get_count() < 4 {
        return Err(InvalidParam::new("few-value", &[caller]));
    }
    if expression.get_count() > 4 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let firstop = expression.get_operator();
    for _ in 0..4 {
        let val = expression
            .get_value()
            .cloned()
            .ok_or_else(|| ValueError::npe_get_type("val"))?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_NUMBER => val.get_checkable_value()?.check_equals_zero(ac, caller)?,
            types::CSS_LENGTH => {}
            types::CSS_IDENT if CssIdent::get_ident("auto") == *val.get_ident()? => {}
            _ => return Err(InvalidParam::new("value", &[&val.to_string(), caller])),
        }
        expression.next();
        // Comma or space, but no mix of the two.
        if (op != firstop || (op != COMMA && op != SPACE)) && !expression.end() {
            return Err(InvalidParam::new("shape-separator", &[&op.to_string()]));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::{CssFunction, CssLength, CssValue};

    fn length(s: &str) -> CssValue {
        let mut l = CssLength::new();
        l.set(s, &ApplContext::default()).unwrap();
        l.into()
    }

    #[test]
    fn rect_needs_four_values() {
        let mut params = CssExpression::new();
        for s in ["1px", "2px", "3px"] {
            params.add_value(length(s));
        }
        let mut e = CssExpression::new();
        e.add_value(CssFunction::with_name("rect", params));
        let err = parse(&mut ApplContext::default(), &mut e, true).unwrap_err();
        assert_eq!(
            err.message,
            "too few values for the property \u{201c}clip\u{201d}"
        );
    }
}
