//! `org.w3c.css.values.color.LightDark`: `light-dark()`.

use std::fmt;

use super::{check_color, invalid_color};
use crate::util::{ApplContext, InvalidParam};
use crate::values::helpers::null_val;
use crate::values::operator::COMMA;
use crate::values::or_null;
use crate::values::{CssColor, CssExpression};

#[derive(Clone, Debug, Default)]
pub struct LightDark {
    light: Option<Box<CssColor>>,
    dark: Option<Box<CssColor>>,
    has_css_variable: bool,
}

impl LightDark {
    pub fn new() -> LightDark {
        LightDark::default()
    }

    /// `LightDark.parseLightDark`: exactly two colors, comma-separated.
    pub fn parse_light_dark(
        ac: &ApplContext,
        exp: &mut CssExpression,
        caller: &mut CssColor,
    ) -> Result<LightDark, InvalidParam> {
        if exp.get_count() != 2 {
            return Err(invalid_color());
        }
        let mut ld = LightDark::new();
        let light = exp.get_value().cloned();
        if light.is_none() || exp.get_operator() != COMMA {
            return Err(invalid_color());
        }
        exp.next();
        // Java calls `setLight(getColor())`, which throws on a `null` color
        // (`val.getType()` on its parameter `val`).
        ld.set_light(check_color(ac, light.as_ref())?.ok_or_else(null_val)?);
        let dark = exp.get_value().cloned();
        ld.set_dark(check_color(ac, dark.as_ref())?.ok_or_else(null_val)?);
        exp.next();
        if ld.has_css_variable {
            caller.mark_css_variable();
        }
        Ok(ld)
    }

    pub fn set_light(&mut self, color: CssColor) {
        if color.has_css_variable() {
            self.has_css_variable = true;
        }
        self.light = Some(Box::new(color));
    }

    pub fn set_dark(&mut self, color: CssColor) {
        if color.has_css_variable() {
            self.has_css_variable = true;
        }
        self.dark = Some(Box::new(color));
    }

    pub fn get_light(&self) -> Option<&CssColor> {
        self.light.as_deref()
    }

    pub fn get_dark(&self) -> Option<&CssColor> {
        self.dark.as_deref()
    }
}

impl fmt::Display for LightDark {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "light-dark({}, {})",
            or_null(&self.light),
            or_null(&self.dark)
        )
    }
}

/// Java `equals`: both colors equal.
impl PartialEq for LightDark {
    fn eq(&self, other: &Self) -> bool {
        self.light == other.light && self.dark == other.dark
    }
}
