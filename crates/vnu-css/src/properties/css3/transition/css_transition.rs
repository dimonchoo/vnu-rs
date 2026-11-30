//! Port of `org.w3c.css.properties.css3.CssTransition`.

use super::{css_transition_property, css_transition_timing_function};
use crate::properties::common::current_value;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{
    CssExpression, CssIdent,
    operator::{COMMA, SPACE},
    types,
};

pub const NAME: &str = "transition";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    // Whether each layer's transition-property is `none`.
    let mut layers_none: Vec<bool> = Vec::new();
    let mut single_layer: Option<CssExpression> = None;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() == types::CSS_IDENT && CssIdent::is_css_wide(val.get_ident()?) {
            if expression.get_count() > 1 {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
            expression.next();
            return Ok(());
        }
        let layer = single_layer.get_or_insert_with(CssExpression::new);
        layer.add_value(val);
        layer.set_operator(op);
        expression.next();
        if !expression.end() {
            if op == COMMA {
                if let Some(mut layer) = single_layer.take() {
                    layer.set_operator(SPACE);
                    layers_none.push(check_layer(ac, &mut layer)?);
                }
            } else if op != SPACE {
                return Err(InvalidParam::new("operator", &[&op.to_string()]));
            }
        }
    }
    if let Some(mut layer) = single_layer {
        layers_none.push(check_layer(ac, &mut layer)?);
    }
    if layers_none.len() > 1 && layers_none.iter().any(|&none| none) {
        return Err(InvalidParam::new("value", &["none", NAME]));
    }
    Ok(())
}

/// `checkLayer`: returns whether the layer's property is `none`.
fn check_layer(ac: &mut ApplContext, expression: &mut CssExpression) -> Result<bool, InvalidParam> {
    if expression.get_count() > 4 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut got_duration = false;
    let mut got_delay = false;
    let mut got_timing = false;
    // `None`: no property yet; `Some(is_none)` once one was seen.
    let mut property: Option<bool> = None;
    while !expression.end() {
        let val = current_value(expression)?;
        match val.get_type() {
            // `warnPositiveness` only warns.
            types::CSS_TIME if !got_duration => got_duration = true,
            types::CSS_TIME if !got_delay => got_delay = true,
            types::CSS_FUNCTION if !got_timing => {
                css_transition_timing_function::parse_function_values(ac, &val, NAME)?;
                got_timing = true;
            }
            types::CSS_IDENT => {
                let ident = val.get_ident()?;
                if CssIdent::is_css_wide(ident) {
                    if expression.get_count() != 1 {
                        return Err(InvalidParam::new("unrecognize", &[]));
                    }
                    property = Some(false);
                } else if !got_timing
                    && css_transition_timing_function::get_allowed_ident(ident).is_some()
                {
                    got_timing = true;
                } else if property.is_none() {
                    property = Some(css_transition_property::is_none(
                        &css_transition_property::get_allowed_ident(ident),
                    ));
                } else {
                    return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
                }
            }
            _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
        }
        expression.next();
    }
    Ok(property == Some(true))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::{CssTime, CssValue};

    fn ident(s: &str) -> CssValue {
        CssIdent::get_ident(s).into()
    }

    #[test]
    fn checks_layers() {
        let mut ac = ApplContext::default();
        let mut e = CssExpression::new();
        e.add_value(ident("opacity"));
        e.add_value(ident("ease"));
        assert!(parse(&mut ac, &mut e, true).is_ok());

        let mut e = CssExpression::new();
        e.add_value(ident("opacity"));
        e.add_value(ident("color"));
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "value"
        );

        let mut e = CssExpression::new();
        e.add_value(ident("none"));
        e.set_operator(COMMA);
        e.add_value(ident("color"));
        let err = parse(&mut ac, &mut e, true).unwrap_err();
        assert!(err.message.contains("none"), "{}", err.message);

        let mut e = CssExpression::new();
        for _ in 0..3 {
            e.add_value(CssValue::from(CssTime::new()));
        }
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "value"
        );
    }
}
