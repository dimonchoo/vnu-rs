use super::*;

fn num(s: &str) -> CssValue {
    let mut n = CssNumber::new();
    n.set(s, &ApplContext::default()).unwrap();
    n.into()
}

fn len(s: &str) -> CssValue {
    let mut n = CssLength::new();
    n.set(s, &ApplContext::default()).unwrap();
    n.into()
}

fn pct(s: &str) -> CssValue {
    let mut n = CssPercentage::new();
    n.set(s, &ApplContext::default()).unwrap();
    n.into()
}

#[test]
fn min_max_clamp() {
    let mut f = CssMathFunction::with_value("MIN(", len("10px"));
    f.add_value(pct("50%")).unwrap();
    f.validate().unwrap();
    assert_eq!(f.get_type(), types::CSS_LENGTH);
    assert_eq!(f.to_string(), "min(10px, 50%)");
    assert_eq!(f.get_length().unwrap().to_string(), "10px");

    let mut f = CssMathFunction::with_value("max(", len("10px"));
    let e = f.add_value(num("2")).unwrap_err();
    assert_eq!(e.invalid().unwrap().error_type, "incompatibletypes");
    assert_eq!(
        e.invalid().unwrap().message,
        InvalidParam::new("incompatibletypes", &["10px, 2"]).message
    );
}

#[test]
fn functions() {
    let mut f = CssMathFunction::with_value("sin(", num("1"));
    f.validate().unwrap();
    assert_eq!(f.get_type(), types::CSS_NUMBER);
    let mut f = CssMathFunction::with_value("atan(", num("1"));
    f.validate().unwrap();
    assert_eq!(f.get_type(), types::CSS_ANGLE);

    let mut f = CssMathFunction::with_value("round(", CssIdent::with_value("up"));
    f.add_value(len("1px")).unwrap();
    f.add_value(len("2px")).unwrap();
    f.validate().unwrap();
    assert_eq!(f.to_string(), "round(up, 1px, 2px)");
    assert_eq!(f.get_type(), types::CSS_LENGTH);

    let mut f = CssMathFunction::with_value("pow(", num("2"));
    f.add_value(len("1px")).unwrap();
    let e = f.validate().unwrap_err();
    assert_eq!(e.invalid().unwrap().error_type, "incompatibletypes");

    let mut f = CssMathFunction::with_value("foo(", num("2"));
    assert_eq!(
        f.validate().unwrap_err().invalid().unwrap().error_type,
        "unrecognize"
    );

    let mut f = CssMathFunction::with_value("abs(", num("2"));
    assert_eq!(
        f.add_value(num("3"))
            .unwrap_err()
            .invalid()
            .unwrap()
            .error_type,
        "unrecognize"
    );
}
