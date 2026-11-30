//! Port of `org.w3c.css.properties.css3.CssColor`.

use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssColor, CssExpression, CssIdent, ValueError, types};

pub const NAME: &str = "color";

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
        types::CSS_HASH_IDENT => {
            short_rgb_color(ac, &val.get_hash_ident()?.to_string())?;
        }
        types::CSS_IDENT => {
            let ident = val.get_ident()?;
            if !CssIdent::is_css_wide(ident) {
                ident_color(ac, &ident.to_string())?;
            }
        }
        types::CSS_COLOR => {}
        types::CSS_FUNCTION => {
            let mut attr = val.get_function()?;
            let fname = attr.get_name().to_string();
            let params = attr.get_parameters_mut();
            let current =
                |p: &CssExpression| p.get_value().map_or("null".to_string(), |v| v.to_string());
            if fname != "attr" {
                return Err(InvalidParam::new("value", &[&current(params), NAME]));
            }
            let v1_type = params
                .get_value()
                .ok_or_else(|| ValueError::npe_get_type("v1"))
                .map(|v| v.get_type());
            params.next();
            let v2 = params.get_value().cloned();
            if params.get_count() != 2 {
                return Err(InvalidParam::new("value", &[&current(params), NAME]));
            }
            if v1_type? != types::CSS_IDENT {
                return Err(InvalidParam::new("value", &[&current(params), NAME]));
            }
            let v2 = v2.ok_or_else(|| {
                ValueError::Java(
                    "Cannot invoke \"org.w3c.css.values.CssValue.toString()\" because \"v2\" is null"
                        .to_string(),
                )
            })?;
            if v2.to_string() != "color" {
                return Err(InvalidParam::new("value", &[&current(params), NAME]));
            }
        }
        _ => {
            if !expression.has_css_variable() {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
        }
    }
    expression.next();
    Ok(())
}

/// `new org.w3c.css.values.CssColor(ac, s)`: throws for an unknown color
/// name.
fn ident_color(ac: &ApplContext, s: &str) -> Result<(), InvalidParam> {
    CssColor::with_ident(s, ac).map(|_| ())
}

/// `new org.w3c.css.values.CssColor().setShortRGBColor(ac, s)`.
fn short_rgb_color(ac: &ApplContext, s: &str) -> Result<(), InvalidParam> {
    CssColor::new().set_short_rgb_color(s, ac)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::{CssHashIdent, CssNumber, CssValue, operator::COMMA};

    fn run(v: CssValue) -> Result<(), InvalidParam> {
        let mut e = CssExpression::new();
        e.add_value(v);
        parse(&mut ApplContext::default(), &mut e, true)
    }

    #[test]
    fn unknown_name() {
        let err = run(CssIdent::get_ident("foo").into()).unwrap_err();
        assert_eq!(
            err.message,
            "\u{201c}foo\u{201d} is not a \u{201c}color\u{201d} value"
        );
    }

    #[test]
    fn known_names() {
        for s in [
            "Red",
            "buttonface",
            "currentColor",
            "transparent",
            "inherit",
        ] {
            assert!(run(CssIdent::get_ident(s).into()).is_ok(), "{s}");
        }
    }

    #[test]
    fn short_rgb() {
        assert!(run(CssHashIdent::with_value("#123").into()).is_ok());
        let err = run(CssHashIdent::with_value("#12").into()).unwrap_err();
        assert_eq!(
            err.message,
            "\u{201c}#12\u{201d} is not a valid color 3 or 6 hexadecimals numbers"
        );
    }

    #[test]
    fn rgb_two_args() {
        let mut params = CssExpression::new();
        for n in [1, 2] {
            let mut num = CssNumber::new();
            num.set(&n.to_string(), &ApplContext::default()).unwrap();
            params.add_value(num);
            params.set_operator(COMMA);
        }
        let err = CssColor::new()
            .set_rgb_color(&ApplContext::default(), &mut params)
            .unwrap_err();
        assert_eq!(err.message, "Invalid RGB function");
    }
}
