//! `org.w3c.css.values.color`: the color functions behind `CssColor`
//! (`rgb()`, `hsl()`, `hwb()`, `lab()`, `lch()`, `oklab()`, `oklch()`,
//! `device-cmyk()`, `light-dark()`, `color-mix()`) and the CSS3 color names
//! (`CssColorCSS3`).

mod color_mix;
mod css_color;
mod device_cmyk;
mod hsl;
mod hwb;
mod lab;
mod lch;
mod light_dark;
mod names;
mod rgba;

use std::fmt::Display;

pub use color_mix::ColorMix;
pub use css_color::CssColor;
pub use device_cmyk::DeviceCmyk;
pub use hsl::Hsl;
pub use hwb::Hwb;
pub use lab::Lab;
pub use lch::Lch;
pub use light_dark::LightDark;
pub use rgba::{Rgb, Rgba};

pub(crate) use names::{get_deprecated_system, get_ident_color, get_rgba, get_system};

use super::operator::SPACE;
use super::{CssExpression, CssIdent, CssValue, types};
pub(crate) use super::{is_ident, is_one_of, need, null_pointer, or_null};
use crate::util::{ApplContext, InvalidParam};

/// `CssColor.relative`.
pub(crate) const RELATIVE: &str = "from";
/// `CssColor.none`.
pub(crate) const NONE: &str = "none";

/// `new InvalidParamException("invalid-color", ac)`.
pub(crate) fn invalid_color() -> InvalidParam {
    InvalidParam::new("invalid-color", &[])
}

/// `new InvalidParamException("colorfunc", val, name, ac)`.
pub(crate) fn colorfunc(val: &dyn Display, name: &str) -> InvalidParam {
    InvalidParam::new("colorfunc", &[&val.to_string(), name])
}

/// `funcname + exp.toStringFromStart() + ')'`: the representation kept
/// when a `var()` stops the parse.
pub(crate) fn func_repr(funcname: &str, exp: &CssExpression) -> String {
    format!("{funcname}{})", exp.to_string_from_start())
}

/// `new org.w3c.css.properties.css3.CssColor(ac, nex).getColor()` for a
/// one-value expression: checks that `val` is a color and returns it when
/// it is a plain one. A `None` value is Java's `NullPointerException`.
pub(crate) fn check_color(
    ac: &ApplContext,
    val: Option<&CssValue>,
) -> Result<Option<CssColor>, InvalidParam> {
    const NAME: &str = "color";
    let val = val.ok_or_else(null_pointer)?;
    match val.get_type() {
        types::CSS_HASH_IDENT => {
            let mut c = CssColor::new();
            c.set_short_rgb_color(&val.get_hash_ident()?.to_string(), ac)?;
            Ok(Some(c))
        }
        types::CSS_IDENT => {
            let ident = val.get_ident()?;
            if CssIdent::is_css_wide(ident) {
                return Ok(None);
            }
            Ok(Some(CssColor::with_ident(&ident.to_string(), ac)?))
        }
        types::CSS_COLOR => match val {
            CssValue::Color(c) => Ok(Some((**c).clone())),
            _ => Ok(None),
        },
        types::CSS_FUNCTION => {
            let f = val.get_function()?;
            let mut params = f.get_parameters().clone();
            let current =
                |p: &CssExpression| p.get_value().map_or("null".to_string(), |v| v.to_string());
            if f.get_name() != "attr" {
                return Err(InvalidParam::new("value", &[&current(&params), NAME]));
            }
            let v1_type = params.get_value().map(CssValue::get_type);
            params.next();
            let v2 = params.get_value().cloned();
            if params.get_count() != 2 || v1_type.ok_or_else(null_pointer)? != types::CSS_IDENT {
                return Err(InvalidParam::new("value", &[&current(&params), NAME]));
            }
            if v2.ok_or_else(null_pointer)?.to_string() != NAME {
                return Err(InvalidParam::new("value", &[&current(&params), NAME]));
            }
            Ok(None)
        }
        _ => {
            if val.get_raw_type() != types::CSS_VARIABLE {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
            Ok(None)
        }
    }
}

/// The `from <color>` prelude of a relative color function: `exp` is on
/// `from`, whose operator is `op`. Checks the origin color and moves `exp`
/// to the first channel. Returns the origin, the first channel and its
/// operator.
pub(crate) fn parse_origin(
    ac: &ApplContext,
    exp: &mut CssExpression,
    op: char,
) -> Result<(Option<CssValue>, CssValue, char), InvalidParam> {
    if op != SPACE && !exp.has_css_variable() {
        exp.starts();
        return Err(invalid_color());
    }
    exp.next();
    let from = exp.get_value().cloned();
    let op = exp.get_operator();
    check_color(ac, from.as_ref())?;
    if (from.is_none() || op != SPACE) && !exp.has_css_variable() {
        exp.starts();
        return Err(invalid_color());
    }
    exp.next();
    let first = exp.get_value().cloned();
    let op = exp.get_operator();
    if (first.is_none() || op != SPACE) && !exp.has_css_variable() {
        exp.starts();
        return Err(invalid_color());
    }
    Ok((from, need(first)?, op))
}
