//! `org.w3c.css.values.CssLayerList`.

use std::fmt;

use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssValue, fixed_type, types};

/// A comma-separated list of values.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CssLayerList {
    pub value: Vec<CssValue>,
}

fixed_type!(CssLayerList, types::CSS_LAYER_LIST);

impl CssLayerList {
    pub fn new() -> CssLayerList {
        CssLayerList::default()
    }

    /// `new CssLayerList(val)`.
    pub fn with_values(value: Vec<CssValue>) -> CssLayerList {
        CssLayerList { value }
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

impl fmt::Display for CssLayerList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, v) in self.value.iter().enumerate() {
            if i > 0 {
                f.write_str(", ")?;
            }
            fmt::Display::fmt(v, f)?;
        }
        Ok(())
    }
}
