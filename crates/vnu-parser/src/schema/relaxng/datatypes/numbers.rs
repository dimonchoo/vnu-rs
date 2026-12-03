//! `AbstractInt` and its types (`Int`, `IntNonNegative`, `IntPositive`, `Circle`,
//! `Rectangle`, `Polyline`) and the `FloatingPointExponent*` types.

use super::{Html5Datatype, bad, bad_literal};
use vnu_relaxng::DatatypeException;

const MINUS_OR_DIGIT: &str = "Expected a minus sign or a digit but saw ";
const DIGIT: &str = "Expected a digit but saw ";
const INSTEAD: &str = " instead.";

/// `AbstractInt.checkInt`.
fn check_int(name: &str, s: &str) -> Result<(), DatatypeException> {
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return Err(bad(name, "The empty string is not a valid integer."));
    };
    if !(first == '-' || first.is_ascii_digit()) {
        return Err(bad_literal(name, MINUS_OR_DIGIT, first, INSTEAD));
    }
    match chars.find(|c| !c.is_ascii_digit()) {
        Some(c) => Err(bad_literal(name, DIGIT, c, INSTEAD)),
        None => Ok(()),
    }
}

/// `AbstractInt.checkIntNonNegative`.
fn check_int_non_negative(name: &str, s: &str) -> Result<(), DatatypeException> {
    if s.is_empty() {
        return Err(bad(
            name,
            "The empty string is not a valid non-negative integer.",
        ));
    }
    match s.chars().find(|c| !c.is_ascii_digit()) {
        Some(c) => Err(bad_literal(name, DIGIT, c, INSTEAD)),
        None => Ok(()),
    }
}

pub struct Int;

impl Html5Datatype for Int {
    fn name(&self) -> &'static str {
        "integer"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        check_int(self.name(), s)
    }
}

pub struct IntNonNegative;

impl Html5Datatype for IntNonNegative {
    fn name(&self) -> &'static str {
        "non-negative integer"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        check_int_non_negative(self.name(), s)
    }
}

pub struct IntPositive;

impl Html5Datatype for IntPositive {
    fn name(&self) -> &'static str {
        "positive integer"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        if s.is_empty() {
            return Err(bad(
                self.name(),
                "The empty string is not a valid positive integer.",
            ));
        }
        if let Some(c) = s.chars().find(|c| !c.is_ascii_digit()) {
            return Err(bad_literal(self.name(), DIGIT, c, INSTEAD));
        }
        if s.bytes().all(|b| b == b'0') {
            return Err(bad(self.name(), "Zero is not a positive integer."));
        }
        Ok(())
    }
}

pub struct Circle;

impl Html5Datatype for Circle {
    fn name(&self) -> &'static str {
        "circle"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        let list: Vec<&str> = s.split(',').collect();
        if list.len() != 3 {
            return Err(bad(
                self.name(),
                "A circle must have three comma-separated integers.",
            ));
        }
        check_int(self.name(), list[0])?;
        check_int(self.name(), list[1])?;
        check_int_non_negative(self.name(), list[2])
    }
}

pub struct Rectangle;

impl Html5Datatype for Rectangle {
    fn name(&self) -> &'static str {
        "rectangle"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        let list: Vec<&str> = s.split(',').collect();
        if list.len() != 4 {
            return Err(bad(
                self.name(),
                "A rectangle must have four comma-separated integers.",
            ));
        }
        for item in &list {
            check_int(self.name(), item)?;
        }
        // `Integer.parseInt`: a lone "-" or a value out of range fails.
        let ints: Option<Vec<i32>> = list.iter().map(|i| i.parse().ok()).collect();
        let Some(ints) = ints else {
            return Err(bad(
                self.name(),
                format!("Expected integer less than “{}”.", i32::MAX),
            ));
        };
        if ints[0] >= ints[2] {
            return Err(bad(
                self.name(),
                "The first integer must be less than the third.",
            ));
        }
        if ints[1] >= ints[3] {
            return Err(bad(
                self.name(),
                "The second integer must be less than the fourth.",
            ));
        }
        Ok(())
    }
}

pub struct Polyline;

impl Html5Datatype for Polyline {
    fn name(&self) -> &'static str {
        "polyline"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        let list: Vec<&str> = s.split(',').collect();
        if list.len() < 6 {
            return Err(bad(
                self.name(),
                "A polyline must have at least six comma-separated integers.",
            ));
        }
        if list.len() % 2 != 0 {
            return Err(bad(
                self.name(),
                "A polyline must have an even number of comma-separated integers.",
            ));
        }
        for item in &list {
            check_int(self.name(), item)?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Float {
    AtStart,
    AtStartMinusSeen,
    AtStartPlusSeen,
    InIntegerPartDigitsSeen,
    DotSeen,
    ESeen,
    InDecimalPartDigitsSeen,
    InExponentSignSeen,
    InExponentDigitsSeen,
}

const DOT_E_OR_DIGIT: &str = "Expected a decimal point, “e”, “E” or a digit but saw ";
const DIGIT_AFTER_DOT: &str = "Expected a digit after the decimal point but saw ";
const E_OR_DIGIT: &str = "Expected “e”, “E” or a digit but saw ";
const SIGN_OR_DIGIT: &str = "Expected a minus sign, a plus sign or a digit but saw ";

/// The exponent states shared by the three float types; `None` when `state` is not
/// one of them.
fn exponent(name: &str, state: Float, c: char) -> Option<Result<Float, DatatypeException>> {
    Some(match state {
        Float::ESeen if c == '-' || c == '+' => Ok(Float::InExponentSignSeen),
        Float::ESeen if c.is_ascii_digit() => Ok(Float::InExponentDigitsSeen),
        Float::ESeen => Err(bad_literal(name, SIGN_OR_DIGIT, c, INSTEAD)),
        Float::InExponentSignSeen | Float::InExponentDigitsSeen if c.is_ascii_digit() => {
            Ok(Float::InExponentDigitsSeen)
        }
        Float::InExponentSignSeen | Float::InExponentDigitsSeen => {
            Err(bad_literal(name, DIGIT, c, INSTEAD))
        }
        _ => return None,
    })
}

/// `FloatingPointExponent` (name "floating point number").
pub struct FloatingPointExponent;

impl Html5Datatype for FloatingPointExponent {
    fn name(&self) -> &'static str {
        "floating point number"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        check_floating_point_exponent(self.name(), s, false)
    }
}

/// `CssNumberToken`: `FloatingPointExponent` with `isCSS()`, which also accepts a
/// leading plus sign.
pub struct CssNumberToken;

impl Html5Datatype for CssNumberToken {
    fn name(&self) -> &'static str {
        "CSS number token"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        check_floating_point_exponent(self.name(), s, true)
    }
}

/// `FloatingPointExponent.checkValid`; `css` is `isCSS()`.
fn check_floating_point_exponent(name: &str, s: &str, css: bool) -> Result<(), DatatypeException> {
    let mut state = Float::AtStart;
    for c in s.chars() {
        if let Some(next) = exponent(name, state, c) {
            state = next?;
            continue;
        }
        state = match state {
            Float::AtStart if c == '-' => Float::AtStartMinusSeen,
            Float::AtStart if css && c == '+' => Float::AtStartPlusSeen,
            Float::AtStart if c == '.' => Float::DotSeen,
            Float::AtStart if c.is_ascii_digit() => Float::InIntegerPartDigitsSeen,
            Float::AtStart => return Err(bad_literal(name, MINUS_OR_DIGIT, c, INSTEAD)),
            Float::AtStartMinusSeen | Float::AtStartPlusSeen if c.is_ascii_digit() => {
                Float::InIntegerPartDigitsSeen
            }
            Float::AtStartMinusSeen | Float::AtStartPlusSeen => {
                return Err(bad_literal(name, DIGIT, c, INSTEAD));
            }
            Float::InIntegerPartDigitsSeen if c == '.' => Float::DotSeen,
            Float::InIntegerPartDigitsSeen if c == 'e' || c == 'E' => Float::ESeen,
            Float::InIntegerPartDigitsSeen if c.is_ascii_digit() => state,
            Float::InIntegerPartDigitsSeen => {
                return Err(bad_literal(name, DOT_E_OR_DIGIT, c, INSTEAD));
            }
            Float::DotSeen if c.is_ascii_digit() => Float::InDecimalPartDigitsSeen,
            Float::DotSeen => return Err(bad_literal(name, DIGIT_AFTER_DOT, c, INSTEAD)),
            Float::InDecimalPartDigitsSeen if c.is_ascii_digit() => state,
            Float::InDecimalPartDigitsSeen if c == 'e' || c == 'E' => Float::ESeen,
            Float::InDecimalPartDigitsSeen => {
                return Err(bad_literal(name, E_OR_DIGIT, c, INSTEAD));
            }
            _ => unreachable!(),
        };
    }
    float_end(name, state, "minus sign")
}

/// The end-of-input switch of the float types.
fn float_end(name: &str, state: Float, start_sign: &str) -> Result<(), DatatypeException> {
    Err(bad(
        name,
        match state {
            Float::InIntegerPartDigitsSeen
            | Float::InDecimalPartDigitsSeen
            | Float::InExponentDigitsSeen => return Ok(()),
            Float::AtStart => format!("The empty string is not a valid {name}."),
            Float::AtStartMinusSeen => format!("The {start_sign} alone is not a valid {name}."),
            Float::AtStartPlusSeen => format!("The plus sign alone is not a valid {name}."),
            Float::DotSeen => format!("A {name} must not end with the decimal point."),
            Float::ESeen => format!("A {name} must not end with the exponent “e”."),
            Float::InExponentSignSeen => {
                format!("A {name} must not end with only a sign in the exponent.")
            }
        },
    ))
}

/// `FloatingPointExponentNonNegative`: "-0", "-0.00" and the like are allowed.
pub struct FloatingPointExponentNonNegative;

impl Html5Datatype for FloatingPointExponentNonNegative {
    fn name(&self) -> &'static str {
        "non-negative floating point number"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        let name = self.name();
        let mut state = Float::AtStart;
        // The `*_ZERO` states: a minus sign has been seen, so only zeros may follow.
        let mut zero = false;
        for c in s.chars() {
            if let Some(next) = exponent(name, state, c) {
                state = next?;
                continue;
            }
            state = match state {
                Float::AtStart if c == '-' => Float::AtStartMinusSeen,
                Float::AtStart if c == '.' => Float::DotSeen,
                Float::AtStart if c.is_ascii_digit() => Float::InIntegerPartDigitsSeen,
                Float::AtStart => return Err(bad_literal(name, MINUS_OR_DIGIT, c, INSTEAD)),
                Float::AtStartMinusSeen if c == '0' => {
                    zero = true;
                    Float::InIntegerPartDigitsSeen
                }
                Float::AtStartMinusSeen => {
                    return Err(bad_literal(name, "Expected a zero but saw ", c, INSTEAD));
                }
                Float::InIntegerPartDigitsSeen if c == '.' => Float::DotSeen,
                Float::InIntegerPartDigitsSeen if c == 'e' || c == 'E' => {
                    zero = false;
                    Float::ESeen
                }
                Float::InIntegerPartDigitsSeen if zero && c == '0' => state,
                Float::InIntegerPartDigitsSeen if !zero && c.is_ascii_digit() => state,
                Float::InIntegerPartDigitsSeen if zero => {
                    return Err(bad_literal(
                        name,
                        "Expected a decimal point, “e”, “E” or a zero but saw ",
                        c,
                        INSTEAD,
                    ));
                }
                Float::InIntegerPartDigitsSeen => {
                    return Err(bad_literal(name, DOT_E_OR_DIGIT, c, INSTEAD));
                }
                Float::DotSeen if zero && c == '0' => Float::InDecimalPartDigitsSeen,
                Float::DotSeen if zero => {
                    return Err(bad_literal(
                        name,
                        "Expected a zero after the decimal point but saw ",
                        c,
                        INSTEAD,
                    ));
                }
                Float::DotSeen if c.is_ascii_digit() => Float::InDecimalPartDigitsSeen,
                Float::DotSeen => return Err(bad_literal(name, DIGIT_AFTER_DOT, c, INSTEAD)),
                Float::InDecimalPartDigitsSeen if c == 'e' || c == 'E' => {
                    zero = false;
                    Float::ESeen
                }
                Float::InDecimalPartDigitsSeen if zero && c == '0' => state,
                Float::InDecimalPartDigitsSeen if !zero && c.is_ascii_digit() => state,
                Float::InDecimalPartDigitsSeen if zero => {
                    return Err(bad_literal(
                        name,
                        "Expected “e”, “E” or a zero but saw ",
                        c,
                        INSTEAD,
                    ));
                }
                Float::InDecimalPartDigitsSeen => {
                    return Err(bad_literal(name, E_OR_DIGIT, c, INSTEAD));
                }
                _ => unreachable!(),
            };
        }
        float_end(name, state, "minus sign")
    }
}

/// `FloatingPointExponentPositive`.
pub struct FloatingPointExponentPositive;

impl Html5Datatype for FloatingPointExponentPositive {
    fn name(&self) -> &'static str {
        "positive floating point number"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        let name = self.name();
        let mut state = Float::AtStart;
        let mut zero = true;
        for c in s.chars() {
            if let Some(next) = exponent(name, state, c) {
                state = next?;
                continue;
            }
            if c.is_ascii_digit() && c != '0' {
                zero = false;
            }
            state = match state {
                Float::AtStart if c == '-' => {
                    return Err(bad(
                        name,
                        "A positive floating point number cannot start with the minus sign.",
                    ));
                }
                Float::AtStart if c == '.' => Float::DotSeen,
                Float::AtStart if c.is_ascii_digit() => Float::InIntegerPartDigitsSeen,
                Float::AtStart => return Err(bad_literal(name, DIGIT, c, INSTEAD)),
                Float::InIntegerPartDigitsSeen if c == '.' => Float::DotSeen,
                Float::InIntegerPartDigitsSeen if c == 'e' || c == 'E' => Float::ESeen,
                Float::InIntegerPartDigitsSeen if c.is_ascii_digit() => state,
                Float::InIntegerPartDigitsSeen => {
                    return Err(bad_literal(name, DOT_E_OR_DIGIT, c, INSTEAD));
                }
                Float::DotSeen if c.is_ascii_digit() => Float::InDecimalPartDigitsSeen,
                Float::DotSeen => return Err(bad_literal(name, DIGIT_AFTER_DOT, c, INSTEAD)),
                Float::InDecimalPartDigitsSeen if c.is_ascii_digit() => state,
                Float::InDecimalPartDigitsSeen if c == 'e' || c == 'E' => Float::ESeen,
                Float::InDecimalPartDigitsSeen => {
                    return Err(bad_literal(name, E_OR_DIGIT, c, INSTEAD));
                }
                _ => unreachable!(),
            };
        }
        if zero
            && matches!(
                state,
                Float::InIntegerPartDigitsSeen
                    | Float::InDecimalPartDigitsSeen
                    | Float::InExponentDigitsSeen
            )
        {
            return Err(bad(
                name,
                "Zero is not a valid positive floating point number.",
            ));
        }
        float_end(name, state, "minus sign")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detail<T: Html5Datatype>(t: T, s: &str) -> Option<String> {
        t.check(s).err().and_then(|e| e.message)
    }

    #[test]
    fn integers() {
        assert_eq!(detail(Int, "-12"), None);
        assert_eq!(
            detail(IntNonNegative, "-1").as_deref(),
            Some("Bad non-negative integer: Expected a digit but saw “-” instead.")
        );
        assert_eq!(
            detail(IntPositive, "00").as_deref(),
            Some("Bad positive integer: Zero is not a positive integer.")
        );
        assert_eq!(
            detail(Rectangle, "1,2,0,4").as_deref(),
            Some("Bad rectangle: The first integer must be less than the third.")
        );
    }

    #[test]
    fn floats() {
        assert_eq!(detail(FloatingPointExponent, "-1.5e+3"), None);
        assert_eq!(
            detail(FloatingPointExponent, "1.").as_deref(),
            Some(
                "Bad floating point number: A floating point number must not end with the decimal point."
            )
        );
        assert_eq!(detail(FloatingPointExponentNonNegative, "-0.00e5"), None);
        assert_eq!(
            detail(FloatingPointExponentNonNegative, "-0.1").as_deref(),
            Some(
                "Bad non-negative floating point number: Expected a zero after the decimal point but saw “1” instead."
            )
        );
        assert_eq!(
            detail(FloatingPointExponentPositive, "0.0").as_deref(),
            Some(
                "Bad positive floating point number: Zero is not a valid positive floating point number."
            )
        );
        assert_eq!(
            detail(FloatingPointExponentPositive, "0e5").as_deref(),
            detail(FloatingPointExponentPositive, "0").as_deref()
        );
    }
}
