//! `org.w3c.css.values.CssDashedIdent`.

use std::cmp::Ordering;
use std::fmt;

use crate::util::ApplContext;
use crate::values::{fixed_type, java_hash_code, java_lower, types};

/// A dashed identifier (`--foo`). Equality is case-insensitive, through the hash code of the
/// lowercase text as Java compares it.
#[derive(Clone, Debug, Default)]
pub struct CssDashedIdent {
    value: String,
}

fixed_type!(CssDashedIdent, types::CSS_DASHED_IDENT);

impl CssDashedIdent {
    pub fn new() -> CssDashedIdent {
        CssDashedIdent::default()
    }

    /// `new CssDashedIdent(s)`.
    pub fn with_value(s: &str) -> CssDashedIdent {
        CssDashedIdent {
            value: s.to_string(),
        }
    }

    pub fn set(&mut self, s: &str, _ac: &ApplContext) {
        self.value = s.to_string();
    }

    /// `get()`.
    pub fn get(&self) -> &str {
        &self.value
    }

    /// `hashCode()`.
    pub fn hash_code(&self) -> i32 {
        java_hash_code(&java_lower(&self.value))
    }

    /// `compareTo`: by hash code, larger hash first.
    pub fn compare_to(&self, other: &CssDashedIdent) -> Ordering {
        other.hash_code().cmp(&self.hash_code())
    }

    pub fn has_backslash9_hack(&self) -> bool {
        self.value.ends_with("\\9")
    }
}

impl fmt::Display for CssDashedIdent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.value)
    }
}

impl PartialEq for CssDashedIdent {
    fn eq(&self, other: &Self) -> bool {
        self.hash_code() == other.hash_code()
    }
}
