use super::*;
use crate::values::operator::SPACE;
use crate::values::{CssIdent, CssNumber, CssPercentage, CssSwitch};

fn num(n: i32) -> CssValue {
    let mut v = CssNumber::new();
    v.set_int_value(n);
    v.into()
}

fn pct(n: i32) -> CssValue {
    CssPercentage::with_int(n).into()
}

fn ident(s: &str) -> CssValue {
    CssIdent::with_value(s).into()
}

fn exp(items: Vec<(CssValue, char)>) -> CssExpression {
    let mut e = CssExpression::new();
    for (v, op) in items {
        e.add_value(v);
        e.set_operator(op);
    }
    e
}

#[test]
fn keywords() {
    let ac = ApplContext::default();
    let c = CssColor::with_ident("Red", &ac).unwrap();
    assert_eq!(c.to_string(), "red");
    assert_eq!(c, CssColor::with_ident("red", &ac).unwrap());
    assert_eq!(
        CssColor::with_ident("currentcolor", &ac)
            .unwrap()
            .to_string(),
        "currentColor"
    );
    assert!(CssColor::with_ident("reddish", &ac).is_err());
    assert_eq!(CssColor::new().to_string(), "*invalid*");
}

#[test]
fn hex() {
    let ac = ApplContext::default();
    let mut c = CssColor::new();
    c.set("#ABC", &ac).unwrap();
    assert_eq!(c.to_string(), "#abc");
}

#[test]
fn modern_rgb() {
    let ac = ApplContext::default();
    let mut e = exp(vec![
        (num(1), SPACE),
        (num(2), SPACE),
        (num(3), SPACE),
        (CssSwitch::new().into(), SPACE),
        (num(1), SPACE),
    ]);
    let mut c = CssColor::new();
    c.set_rgb_color(&ac, &mut e).unwrap();
    assert_eq!(c.to_string(), "rgb(1 2 3 / 1)");
}

#[test]
fn legacy_rgba() {
    let ac = ApplContext::default();
    let mut e = exp(vec![
        (num(1), COMMA),
        (num(2), COMMA),
        (num(3), COMMA),
        (num(1), SPACE),
    ]);
    let mut c = CssColor::new();
    c.set_rgba_color(&ac, &mut e).unwrap();
    assert_eq!(c.to_string(), "rgba(1, 2, 3, 1)");
}

#[test]
fn hsl_and_lab() {
    let ac = ApplContext::default();
    let mut e = exp(vec![(num(120), SPACE), (pct(50), SPACE), (pct(25), SPACE)]);
    let mut c = CssColor::new();
    c.set_hsl_color(&ac, &mut e).unwrap();
    assert_eq!(c.to_string(), "hsl(120 50% 25%)");
    let mut e = exp(vec![(pct(50), SPACE), (num(10), SPACE), (num(-20), SPACE)]);
    let mut c = CssColor::new();
    c.set_oklab_color(&ac, &mut e).unwrap();
    assert_eq!(c.to_string(), "oklab(50% 10 -20)");
}

#[test]
fn hwb_normalizes() {
    let ac = ApplContext::default();
    let mut e = exp(vec![(num(0), SPACE), (pct(80), SPACE), (pct(40), SPACE)]);
    let mut c = CssColor::new();
    c.set_hwb_color(&ac, &mut e).unwrap();
    assert_eq!(c.to_string(), "hwb(0 66.667% 33.333%)");
}

#[test]
fn device_cmyk() {
    let ac = ApplContext::default();
    let mut e = exp(vec![
        (num(0), COMMA),
        (num(1), COMMA),
        (num(0), COMMA),
        (num(0), SPACE),
    ]);
    let mut c = CssColor::new();
    c.set_device_cmyk_color(&ac, &mut e).unwrap();
    assert_eq!(c.to_string(), "device-cmyk(0, 1, 0, 0)");
}

#[test]
fn light_dark() {
    let ac = ApplContext::default();
    let mut e = exp(vec![(ident("white"), COMMA), (ident("black"), SPACE)]);
    let mut c = CssColor::new();
    c.set_light_dark(&ac, &mut e).unwrap();
    assert_eq!(c.to_string(), "light-dark(white, black)");
    let mut e = exp(vec![(ident("white"), SPACE), (ident("black"), SPACE)]);
    assert!(CssColor::new().set_light_dark(&ac, &mut e).is_err());
}

#[test]
fn color_mix() {
    let ac = ApplContext::default();
    let mut e = exp(vec![
        (ident("in"), SPACE),
        (ident("srgb"), COMMA),
        (ident("red"), SPACE),
        (pct(40), COMMA),
        (ident("blue"), SPACE),
    ]);
    let mut c = CssColor::new();
    c.set_color_mix(&ac, &mut e).unwrap();
    assert_eq!(c.to_string(), "color-mix(in srgb, red 40%, blue)");
    let mut e = exp(vec![(ident("red"), SPACE), (pct(140), SPACE)]);
    assert!(CssColor::new().set_color_mix(&ac, &mut e).is_err());
}
