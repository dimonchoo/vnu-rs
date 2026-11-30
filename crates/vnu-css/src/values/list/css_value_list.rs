//! `org.w3c.css.values.CssValueList`.

use std::fmt;

use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssValue, fixed_type, types};

/// A space-separated list of values.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CssValueList {
    pub value: Vec<CssValue>,
}

fixed_type!(CssValueList, types::CSS_VALUE_LIST);

impl CssValueList {
    pub fn new() -> CssValueList {
        CssValueList::default()
    }

    /// `new CssValueList(val)`.
    pub fn with_values(value: Vec<CssValue>) -> CssValueList {
        CssValueList { value }
    }

    pub fn size(&self) -> usize {
        self.value.len()
    }

    /// `set(s, ac)` always throws `invalid-class`.
    pub fn set(&mut self, s: &str, _ac: &ApplContext) -> Result<(), InvalidParam> {
        Err(InvalidParam::new("invalid-class", &[s]))
    }

    pub fn add(&mut self, val: impl Into<CssValue>) {
        self.value.push(val.into());
    }

    /// `get(idx)`.
    pub fn get(&self, idx: usize) -> Option<&CssValue> {
        self.value.get(idx)
    }
}

impl fmt::Display for CssValueList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, v) in self.value.iter().enumerate() {
            if i > 0 {
                f.write_str(" ")?;
            }
            fmt::Display::fmt(v, f)?;
        }
        Ok(())
    }
}
