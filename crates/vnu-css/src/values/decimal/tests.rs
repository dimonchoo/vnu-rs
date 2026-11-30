use std::cmp::Ordering;

use super::*;

fn bd(s: &str) -> BigDecimal {
    BigDecimal::parse(s).unwrap()
}

#[test]
fn parse_and_plain() {
    assert_eq!(bd("1.50").to_plain_string(), "1.50");
    assert_eq!(bd("-0.0").to_plain_string(), "0.0");
    assert_eq!(bd("1e3").to_plain_string(), "1000");
    assert_eq!(bd("1.5e-3").to_plain_string(), "0.0015");
    assert_eq!(bd(".5").to_plain_string(), "0.5");
    assert_eq!(bd("+7.").to_plain_string(), "7");
    assert!(BigDecimal::parse("1e").is_err());
    assert!(BigDecimal::parse(".").is_err());
    assert!(BigDecimal::parse("1px").is_err());
    assert!(BigDecimal::parse("").is_err());
}

#[test]
fn sci_string() {
    assert_eq!(bd("1e3").to_sci_string(), "1E+3");
    assert_eq!(bd("0.0000001").to_sci_string(), "1E-7");
    assert_eq!(bd("0.000001").to_sci_string(), "0.000001");
    assert_eq!(bd("12.5").to_sci_string(), "12.5");
    assert_eq!(bd("1.25e10").to_sci_string(), "1.25E+10");
}

#[test]
fn equals_and_compare() {
    assert_ne!(bd("0"), bd("0.0"));
    assert_eq!(bd("0").compare_to(&bd("0.0")), Ordering::Equal);
    assert_eq!(bd("-2").compare_to(&bd("1")), Ordering::Less);
    assert_eq!(bd("-2").compare_to(&bd("-10")), Ordering::Greater);
}

#[test]
fn arithmetic() {
    assert_eq!(bd("1.5").add(&bd("-2")).to_plain_string(), "-0.5");
    assert_eq!(bd("1.5").multiply(&bd("2.0")).to_plain_string(), "3.00");
    assert_eq!(bd("400").remainder(&bd("360")).to_plain_string(), "40");
    assert_eq!(bd("-400").remainder(&bd("360")).to_plain_string(), "-40");
    assert_eq!(
        bd("1")
            .divide_scale(&bd("3"), 9, RoundingMode::HalfDown)
            .to_plain_string(),
        "0.333333333"
    );
    assert_eq!(
        bd("2.5")
            .divide_scale(&bd("1"), 0, RoundingMode::HalfDown)
            .to_plain_string(),
        "2"
    );
    assert_eq!(
        bd("2.5")
            .divide_scale(&bd("1"), 0, RoundingMode::HalfUp)
            .to_plain_string(),
        "3"
    );
    assert_eq!(
        bd("16")
            .divide_mode(&bd("9"), RoundingMode::Ceiling)
            .to_plain_string(),
        "2"
    );
    assert_eq!(
        bd("1.2300").strip_trailing_zeros().to_plain_string(),
        "1.23"
    );
    assert_eq!(bd("100").strip_trailing_zeros().to_sci_string(), "1E+2");
    assert_eq!(bd("0.000").strip_trailing_zeros(), BigDecimal::zero());
}

#[test]
fn doubles() {
    assert_eq!(
        BigDecimal::from_f32_exact(0.1).to_plain_string(),
        "0.100000001490116119384765625"
    );
    assert_eq!(BigDecimal::from_f64_exact(100.0).to_plain_string(), "100");
    assert_eq!(BigDecimal::value_of_f64(0.9).to_plain_string(), "0.9");
    assert_eq!(BigDecimal::value_of_f64(100.0).to_plain_string(), "100.0");
    assert_eq!(
        BigDecimal::value_of_f64(std::f64::consts::PI).to_plain_string(),
        "3.141592653589793"
    );
    assert_eq!(java_double_to_string(1.0e7), "1.0E7");
    assert_eq!(java_double_to_string(0.001), "0.001");
    assert_eq!(java_double_to_string(1.0e-4), "1.0E-4");
    assert_eq!(bd("2.5").float_value(), 2.5f32);
    assert_eq!(bd("3.7").int_value(), 3);
    assert_eq!(
        bd("3.7").int_value_exact(),
        Err(ArithmeticError("Rounding necessary"))
    );
}

#[test]
fn exponent_limit() {
    assert_eq!(bd("1e10000").to_sci_string(), "1E+10000");
    assert_eq!(bd("1e-10000").scale(), 10000);
    assert_eq!(
        BigDecimal::parse("1e10001"),
        Err(NumberFormatError::TooLarge)
    );
    assert_eq!(
        BigDecimal::parse("1e-2000000000"),
        Err(NumberFormatError::TooLarge)
    );
    // Java: the scale overflows `int` first (`NumberFormatException`).
    assert_eq!(
        BigDecimal::parse("1e-2147483648"),
        Err(NumberFormatError::Syntax)
    );
    let e = NumberFormatError::TooLarge.or_invalid(|| unreachable!());
    assert_eq!(e.error_type, "java.lang.OutOfMemoryError");
}

#[test]
fn huge_length_is_a_runtime_error() {
    use crate::util::ApplContext;
    use crate::values::CssLength;
    let mut l = CssLength::new();
    let e = l
        .set("1e2000000000px", &ApplContext::default())
        .unwrap_err();
    assert!(e.error_type.starts_with("java."));
    let e = l
        .set("1e-2147483648px", &ApplContext::default())
        .unwrap_err();
    assert_eq!(e.error_type, "invalid-number");
}
