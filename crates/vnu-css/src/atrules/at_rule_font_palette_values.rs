//! `org.w3c.css.atrules.css.AtRuleFontPaletteValues`.

use std::fmt;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AtRuleFontPaletteValues {
    pub name: Option<String>,
}

impl AtRuleFontPaletteValues {
    pub fn new() -> AtRuleFontPaletteValues {
        AtRuleFontPaletteValues::default()
    }

    pub fn set_name(&mut self, name: &str) {
        self.name = Some(name.to_string());
    }
}

impl fmt::Display for AtRuleFontPaletteValues {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("@font-palette-values")?;
        if let Some(name) = &self.name {
            write!(f, " {name}")?;
        }
        Ok(())
    }
}
