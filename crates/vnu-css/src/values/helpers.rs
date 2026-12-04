//! Small helpers shared by the value classes and the property ports.

use std::fmt::Display;

use super::error::null_pointer;
use super::{CssExpression, CssIdent, CssNumber, CssValue, types};
use crate::util::InvalidParam;

/// `String.hashCode()` of a Rust string taken as UTF-16, as Java computes it.
pub(crate) fn java_hash_code(s: &str) -> i32 {
    s.encode_utf16()
        .fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(c as i32))
}

/// `s.toLowerCase().hashCode()`, without building the lowercase string when
/// `s` is ASCII.
pub(crate) fn java_lower_hash_code(s: &str) -> i32 {
    if !s.is_ascii() {
        return java_hash_code(&java_lower(s));
    }
    s.bytes().fold(0i32, |h, b| {
        h.wrapping_mul(31)
            .wrapping_add(b.to_ascii_lowercase() as i32)
    })
}

/// `String.toLowerCase()` (Java's default locale is English for v.Nu).
pub(crate) fn java_lower(s: &str) -> String {
    s.to_lowercase()
}

/// `expression.getValue()` where Java then dereferences the result: a copy
/// of the current value, or a `NullPointerException` past the end.
pub fn current_value(expression: &CssExpression) -> Result<CssValue, InvalidParam> {
    expression.get_value().cloned().ok_or_else(null_pointer)
}

/// A value Java dereferences: the value, or a `NullPointerException`.
pub(crate) fn need(val: Option<CssValue>) -> Result<CssValue, InvalidParam> {
    val.ok_or_else(null_pointer)
}

/// `val.getType()` on a null local `val`: the value, or the helpful
/// `NullPointerException` Java reports for it.
pub(crate) fn need_val(val: Option<CssValue>) -> Result<CssValue, InvalidParam> {
    val.ok_or_else(null_val)
}

/// The helpful `NullPointerException` of `val.getType()` on a null `val`.
pub(crate) fn null_val() -> InvalidParam {
    InvalidParam::runtime(
        "java.lang.NullPointerException",
        "Cannot invoke \"org.w3c.css.values.CssValue.getType()\" because \"val\" is null",
    )
}

/// Java prints a null value as `null`.
pub(crate) fn or_null<T: Display>(v: &Option<T>) -> String {
    v.as_ref()
        .map_or_else(|| "null".to_string(), ToString::to_string)
}

/// `getAllowedIdent(ident)` / `getMatchingIdent(ident)`: the entry of a
/// `CssIdent[]` table equal to `ident` (`CssIdent.equals`, case-insensitive).
pub fn find_ident<'a>(ident: &CssIdent, table: &[&'a str]) -> Option<&'a str> {
    table
        .iter()
        .copied()
        .find(|s| CssIdent::get_ident(s) == *ident)
}

/// `ident.equals(val)` with a `CssValue` argument: true only for a
/// `CssIdent` equal to `name` (a `var()` resolving to it does not count).
pub fn value_is_ident(val: &CssValue, name: &str) -> bool {
    matches!(val, CssValue::Ident(i) if CssIdent::get_ident(name) == *i)
}

/// `val.getType() == CSS_IDENT && ident.equals(val.getIdent())`: unlike
/// [`value_is_ident`], a `var()` or `env()` resolving to the ident counts.
pub(crate) fn is_ident(val: &CssValue, name: &str) -> bool {
    val.get_type() == types::CSS_IDENT
        && val
            .get_ident()
            .is_ok_and(|i| *i == CssIdent::get_ident(name))
}

/// [`is_ident`] for any of `names`.
pub(crate) fn is_one_of(val: &CssValue, names: &[&str]) -> bool {
    names.iter().any(|n| is_ident(val, n))
}

/// A `CssNumber` holding the integer `v`.
pub(crate) fn int_number(v: i32) -> CssValue {
    let mut n = CssNumber::new();
    n.set_int_value(v);
    n.into()
}

/// `_isCheckableType` of `CssEnv`; `CssVariable` also accepts math
/// functions.
pub(crate) fn is_checkable_type(t: i32) -> bool {
    matches!(
        t,
        types::CSS_ANGLE
            | types::CSS_FLEX
            | types::CSS_FREQUENCY
            | types::CSS_LENGTH
            | types::CSS_NUMBER
            | types::CSS_PERCENTAGE
            | types::CSS_SEMITONE
            | types::CSS_TIME
            | types::CSS_VOLUME
    )
}
