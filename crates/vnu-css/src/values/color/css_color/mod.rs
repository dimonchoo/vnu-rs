//! `org.w3c.css.values.CssColor`.

use std::fmt;

use crate::util::{ApplContext, InvalidParam};
use crate::values::color::{
    self, ColorMix, DeviceCmyk, Hsl, Hwb, Lab, Lch, LightDark, Rgb, Rgba, invalid_color,
};
use crate::values::operator::COMMA;
use crate::values::{CssExpression, CssValue, fixed_type, java_lower, types};

/// A color value. Only one representation is set, the first one in field
/// order wins for printing and comparing (as in Java).
#[derive(Clone, Debug, Default)]
pub struct CssColor {
    /// A keyword: a named, system or deprecated system color, or
    /// `currentColor`.
    color: Option<String>,
    rgb: Option<Rgb>,
    rgba: Option<Rgba>,
    hsl: Option<Hsl>,
    hwb: Option<Hwb>,
    lab: Option<Lab>,
    lch: Option<Lch>,
    cmyk: Option<DeviceCmyk>,
    lightdark: Option<LightDark>,
    colormix: Option<ColorMix>,
    contains_variable: bool,
    /// The replacement of a deprecated system color (Java adds the
    /// `deprecated_replacement` warning to the frame).
    deprecated_replacement: Option<String>,
}

fixed_type!(CssColor, types::CSS_COLOR);

fn value_error(s: &str) -> InvalidParam {
    InvalidParam::new("value", &[s, "color"])
}

fn val_error(kind: &str, val: &CssValue) -> InvalidParam {
    InvalidParam::new(kind, &[&val.to_string()])
}

impl CssColor {
    pub fn new() -> CssColor {
        CssColor::default()
    }

    /// `CssColor(ApplContext, String)`: a color keyword.
    pub fn with_ident(s: &str, ac: &ApplContext) -> Result<CssColor, InvalidParam> {
        let mut c = CssColor::new();
        c.set_ident_color(s, ac)?;
        Ok(c)
    }

    pub fn has_css_variable(&self) -> bool {
        self.contains_variable
    }

    pub fn mark_css_variable(&mut self) {
        self.contains_variable = true;
    }

    /// The replacement keyword when this is a deprecated system color.
    pub fn get_deprecated_replacement(&self) -> Option<&str> {
        self.deprecated_replacement.as_deref()
    }

    /// `set`: a `#rgb` hex color or a color keyword.
    pub fn set(&mut self, s: &str, ac: &ApplContext) -> Result<(), InvalidParam> {
        if s.starts_with('#') {
            self.set_short_rgb_color(&java_lower(s), ac)
        } else {
            self.set_ident_color(s, ac)
        }
    }

    /// `get`: the keyword, or Java's legacy `RGB` (as text).
    pub fn get(&self) -> Option<String> {
        match &self.color {
            Some(c) => Some(c.clone()),
            None => self.rgb.as_ref().map(ToString::to_string),
        }
    }

    pub fn get_rgba(&self) -> Option<&Rgba> {
        self.rgba.as_ref()
    }

    pub fn get_hsl(&self) -> Option<&Hsl> {
        self.hsl.as_ref()
    }

    pub fn get_hwb(&self) -> Option<&Hwb> {
        self.hwb.as_ref()
    }

    pub fn get_lab(&self) -> Option<&Lab> {
        self.lab.as_ref()
    }

    pub fn get_lch(&self) -> Option<&Lch> {
        self.lch.as_ref()
    }

    pub fn get_device_cmyk(&self) -> Option<&DeviceCmyk> {
        self.cmyk.as_ref()
    }

    pub fn get_light_dark(&self) -> Option<&LightDark> {
        self.lightdark.as_ref()
    }

    pub fn get_color_mix(&self) -> Option<&ColorMix> {
        self.colormix.as_ref()
    }

    pub fn set_light_dark(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
    ) -> Result<(), InvalidParam> {
        self.lightdark = Some(LightDark::parse_light_dark(ac, exp, self)?);
        Ok(())
    }

    /// `setRGBColor` (CSS3 and later): `rgb(`.
    pub fn set_rgb_color(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
    ) -> Result<(), InvalidParam> {
        self.rgba = Some(Rgba::parse_modern_rgba(ac, exp, self, "rgb(")?);
        Ok(())
    }

    /// `setLegacyRGBColor`: CSS1/CSS2 `rgb(r, g, b)`.
    pub fn set_legacy_rgb_color(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
    ) -> Result<(), InvalidParam> {
        self.color = None;
        let rgb = self.rgb.insert(Rgb::new());
        let val = exp.get_value().cloned();
        let op = exp.get_operator();
        let val = match val {
            Some(v) if op == COMMA => v,
            _ => return Err(invalid_color()),
        };
        match val.get_type() {
            types::CSS_NUMBER => {
                rgb.set_percent(false);
                rgb.set_red(ac, &val)?;
            }
            types::CSS_PERCENTAGE => {
                rgb.set_percent(true);
                rgb.set_red(ac, &val)?;
            }
            _ => return Err(val_error("rgb", &val)),
        }
        for blue in [false, true] {
            exp.next();
            let val = exp.get_value().cloned();
            let op = exp.get_operator();
            let val = match val {
                Some(v) if blue || op == COMMA => v,
                _ => return Err(invalid_color()),
            };
            match val.get_type() {
                types::CSS_NUMBER if rgb.is_percent() => return Err(val_error("percent", &val)),
                types::CSS_PERCENTAGE if !rgb.is_percent() => {
                    return Err(val_error("integer", &val));
                }
                types::CSS_NUMBER | types::CSS_PERCENTAGE => {
                    if blue {
                        rgb.set_blue(ac, &val)?;
                    } else {
                        rgb.set_green(ac, &val)?;
                    }
                }
                _ => return Err(val_error("rgb", &val)),
            }
        }
        exp.next();
        if let Some(v) = exp.get_value() {
            return Err(val_error("rgb", v));
        }
        Ok(())
    }

    /// `setModernRGBColor`: `rgb` (without the parenthesis).
    pub fn set_modern_rgb_color(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
    ) -> Result<(), InvalidParam> {
        self.rgba = Some(Rgba::parse_modern_rgba(ac, exp, self, "rgb")?);
        Ok(())
    }

    pub fn set_hsl_color(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
    ) -> Result<(), InvalidParam> {
        self.hsl = Some(Hsl::parse_hsl(ac, exp, self)?);
        Ok(())
    }

    pub fn set_hsla_color(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
    ) -> Result<(), InvalidParam> {
        let mut hsl = Hsl::parse_hsl(ac, exp, self)?;
        hsl.set_function_name("hsla");
        self.hsl = Some(hsl);
        Ok(())
    }

    /// `setShortRGBColor`: a `#rgb`, `#rgba`, `#rrggbb` or `#rrggbbaa`
    /// color.
    pub fn set_short_rgb_color(&mut self, s: &str, ac: &ApplContext) -> Result<(), InvalidParam> {
        self.rgba = Some(Rgba::parse_short_rgb_color(ac, s)?);
        self.color = None;
        Ok(())
    }

    /// `setIdentColor` (CSS3 and later): a named color, `transparent`, a
    /// system color, a deprecated system color or `currentColor`.
    pub fn set_ident_color(&mut self, s: &str, _ac: &ApplContext) -> Result<(), InvalidParam> {
        let lower_s = java_lower(s);
        self.rgba = color::get_rgba(&lower_s);
        if self.rgba.is_some() {
            self.color = Some(lower_s);
            return Ok(());
        }
        if let Some(c) = color::get_system(&lower_s) {
            self.color = Some(c.to_string());
            return Ok(());
        }
        if let Some(r) = color::get_deprecated_system(&lower_s) {
            self.deprecated_replacement = Some(r.to_string());
            self.color = Some(s.to_string());
            return Ok(());
        }
        if let Some(c) = color::get_ident_color(&lower_s) {
            self.color = Some(c.to_string());
            return Ok(());
        }
        self.color = None;
        Err(value_error(s))
    }

    /// `setATSCRGBAColor`: `atsc-rgba(r, g, b, a)`.
    pub fn set_atsc_rgba_color(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
    ) -> Result<(), InvalidParam> {
        let rgba = self.rgba.insert(Rgba::with_function_name("atsc-rgba"));
        self.color = None;
        set_legacy_rgba(ac, exp, rgba)
    }

    /// `setRGBAColor`: `rgba(`.
    pub fn set_rgba_color(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
    ) -> Result<(), InvalidParam> {
        self.rgba = Some(Rgba::parse_modern_rgba(ac, exp, self, "rgba(")?);
        Ok(())
    }

    pub fn set_hwb_color(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
    ) -> Result<(), InvalidParam> {
        self.hwb = Some(Hwb::parse_hwb_color(ac, exp, self)?);
        Ok(())
    }

    pub fn set_lab_color(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
    ) -> Result<(), InvalidParam> {
        self.lab = Some(Lab::parse_lab_color(ac, exp, self)?);
        Ok(())
    }

    pub fn set_oklab_color(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
    ) -> Result<(), InvalidParam> {
        self.lab = Some(Lab::parse_oklab_color(ac, exp, self)?);
        Ok(())
    }

    pub fn set_lch_color(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
    ) -> Result<(), InvalidParam> {
        self.lch = Some(Lch::parse_lch_color(ac, exp, self)?);
        Ok(())
    }

    pub fn set_oklch_color(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
    ) -> Result<(), InvalidParam> {
        self.lch = Some(Lch::parse_oklch_color(ac, exp, self)?);
        Ok(())
    }

    pub fn set_device_cmyk_color(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
    ) -> Result<(), InvalidParam> {
        self.cmyk = Some(DeviceCmyk::parse_device_cmyk(ac, exp, self)?);
        Ok(())
    }

    pub fn set_color_mix(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
    ) -> Result<(), InvalidParam> {
        self.colormix = Some(ColorMix::parse_color_mix(ac, exp, self)?);
        Ok(())
    }
}

/// `__setRGBAColor`: the legacy `r, g, b, a` arguments.
fn set_legacy_rgba(
    ac: &ApplContext,
    exp: &mut CssExpression,
    rgba: &mut Rgba,
) -> Result<(), InvalidParam> {
    let val = exp.get_value().cloned();
    let op = exp.get_operator();
    let val = match val {
        Some(v) if op == COMMA => v,
        _ => return Err(invalid_color()),
    };
    match val.get_type() {
        types::CSS_NUMBER => {
            rgba.set_red(ac, &val)?;
            rgba.rgb.set_percent(false);
        }
        types::CSS_PERCENTAGE => {
            rgba.set_red(ac, &val)?;
            rgba.rgb.set_percent(true);
        }
        _ => return Err(val_error("rgb", &val)),
    }
    for blue in [false, true] {
        exp.next();
        let val = exp.get_value().cloned();
        let op = exp.get_operator();
        let val = match val {
            Some(v) if op == COMMA => v,
            _ => {
                if blue {
                    exp.starts();
                }
                return Err(invalid_color());
            }
        };
        let percent = rgba.rgb.is_percent();
        match val.get_type() {
            types::CSS_NUMBER if percent => {
                exp.starts();
                return Err(val_error("percent", &val));
            }
            types::CSS_PERCENTAGE if !percent => {
                exp.starts();
                return Err(val_error("integer", &val));
            }
            types::CSS_NUMBER | types::CSS_PERCENTAGE => {
                if blue {
                    rgba.set_blue(ac, &val)?;
                } else {
                    rgba.set_green(ac, &val)?;
                }
            }
            _ => {
                exp.starts();
                return Err(val_error("rgb", &val));
            }
        }
    }
    exp.next();
    let Some(val) = exp.get_value().cloned() else {
        exp.starts();
        return Err(invalid_color());
    };
    match val.get_type() {
        types::CSS_NUMBER | types::CSS_PERCENTAGE => rgba.set_alpha(ac, &val)?,
        _ => {
            exp.starts();
            return Err(val_error("rgb", &val));
        }
    }
    exp.next();
    if exp.get_value().is_some() {
        exp.starts();
        return Err(invalid_color());
    }
    Ok(())
}

impl fmt::Display for CssColor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(c) = &self.color {
            f.write_str(c)
        } else if let Some(c) = &self.rgb {
            write!(f, "{c}")
        } else if let Some(c) = &self.rgba {
            write!(f, "{c}")
        } else if let Some(c) = &self.hsl {
            write!(f, "{c}")
        } else if let Some(c) = &self.hwb {
            write!(f, "{c}")
        } else if let Some(c) = &self.lab {
            write!(f, "{c}")
        } else if let Some(c) = &self.lch {
            write!(f, "{c}")
        } else if let Some(c) = &self.cmyk {
            write!(f, "{c}")
        } else if let Some(c) = &self.lightdark {
            write!(f, "{c}")
        } else if let Some(c) = &self.colormix {
            write!(f, "{c}")
        } else {
            f.write_str("*invalid*")
        }
    }
}

/// Java `equals`: the first representation set on both sides decides
/// (`light-dark()` and `color-mix()` are never equal).
impl PartialEq for CssColor {
    fn eq(&self, other: &Self) -> bool {
        fn pair<'a, T>(a: &'a Option<T>, b: &'a Option<T>) -> Option<(&'a T, &'a T)> {
            a.as_ref().zip(b.as_ref())
        }
        if let Some((a, b)) = pair(&self.color, &other.color) {
            a == b
        } else if let Some((a, b)) = pair(&self.rgb, &other.rgb) {
            a == b
        } else if let Some((a, b)) = pair(&self.rgba, &other.rgba) {
            a == b
        } else if let Some((a, b)) = pair(&self.hsl, &other.hsl) {
            a == b
        } else if let Some((a, b)) = pair(&self.hwb, &other.hwb) {
            a == b
        } else if let Some((a, b)) = pair(&self.lab, &other.lab) {
            a == b
        } else if let Some((a, b)) = pair(&self.lch, &other.lch) {
            a == b
        } else if let Some((a, b)) = pair(&self.cmyk, &other.cmyk) {
            a == b
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests;
