//! `org.w3c.css.values.CssHashIdent`.

use std::cmp::Ordering;
use std::fmt;

use crate::util::ApplContext;
use crate::values::{fixed_type, java_hash_code, java_lower, types};

/// A hash identifier (`#foo`). Equality is case-insensitive, through the hash code of the
/// lowercase text as Java compares it.
#[derive(Clone, Debug, Default)]
pub struct CssHashIdent {
    value: String,
}

fixed_type!(CssHashIdent, types::CSS_HASH_IDENT);

impl CssHashIdent {
    pub fn new() -> CssHashIdent {
        CssHashIdent::default()
    }

    /// `new CssHashIdent(s)`.
    pub fn with_value(s: &str) -> CssHashIdent {
        CssHashIdent {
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
    pub fn compare_to(&self, other: &CssHashIdent) -> Ordering {
        other.hash_code().cmp(&self.hash_code())
    }

    pub fn has_backslash9_hack(&self) -> bool {
        self.value.ends_with("\\9")
    }
}

impl fmt::Display for CssHashIdent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.value)
    }
}

impl PartialEq for CssHashIdent {
    fn eq(&self, other: &Self) -> bool {
        self.hash_code() == other.hash_code()
    }
}
