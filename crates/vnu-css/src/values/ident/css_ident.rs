//! `org.w3c.css.values.CssIdent`.

use std::cmp::Ordering;
use std::fmt;

use crate::util::ApplContext;
use crate::values::{fixed_type, java_lower_hash_code, types};

/// An identifier. Equality is case-insensitive, through the hash code of
/// the lowercase text as Java compares it.
#[derive(Clone, Debug, Default)]
pub struct CssIdent {
    value: String,
}

fixed_type!(CssIdent, types::CSS_IDENT);

/// `CssIdent.css_wide`.
pub const CSS_WIDE: &[&str] = &["inherit", "initial", "unset", "revert", "revert-layer"];

impl CssIdent {
    pub fn new() -> CssIdent {
        CssIdent::default()
    }

    /// `new CssIdent(s)`.
    pub fn with_value(s: &str) -> CssIdent {
        CssIdent {
            value: s.to_string(),
        }
    }

    /// `CssIdent.getIdent(name)`: Java caches the instances; equal values
    /// are all that matters here.
    pub fn get_ident(name: &str) -> CssIdent {
        CssIdent::with_value(name)
    }

    /// `isCssWide(ident)`.
    pub fn is_css_wide(ident: &CssIdent) -> bool {
        let hash = ident.hash_code();
        CSS_WIDE.iter().any(|w| java_lower_hash_code(w) == hash)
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
        java_lower_hash_code(&self.value)
    }

    /// `compareTo`: by hash code, larger hash first.
    pub fn compare_to(&self, other: &CssIdent) -> Ordering {
        other.hash_code().cmp(&self.hash_code())
    }

    pub fn has_backslash9_hack(&self) -> bool {
        self.value.ends_with("\\000009")
    }
}

impl fmt::Display for CssIdent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.value)
    }
}

impl PartialEq for CssIdent {
    fn eq(&self, other: &Self) -> bool {
        self.hash_code() == other.hash_code()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idents() {
        assert_eq!(CssIdent::get_ident("AUTO"), CssIdent::get_ident("auto"));
        assert!(CssIdent::is_css_wide(&CssIdent::get_ident("Revert-Layer")));
        assert!(CssIdent::get_ident("a\\000009").has_backslash9_hack());
        assert_eq!(CssIdent::get_ident("Auto").to_string(), "Auto");
    }
}
