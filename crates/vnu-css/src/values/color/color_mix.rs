//! `org.w3c.css.values.color.ColorMix`: `color-mix()`.

use std::cmp::Ordering;
use std::fmt;

use super::{check_color, colorfunc, is_ident, need};
use crate::util::{ApplContext, InvalidParam};
use crate::values::decimal::BigDecimal;
use crate::values::operator::{COMMA, SPACE};
use crate::values::{CssColor, CssExpression, CssValue, CssValueList, types};
use crate::values::{operator_error, unrecognize, value_error};

/// `ColorMix.in`.
const IN: &str = "in";
/// `ColorMix.hue`.
const HUE: &str = "hue";

/// `ColorMix.rectangularColorSpaceValues`.
const RECTANGULAR_COLOR_SPACES: &[&str] = &[
    "srgb",
    "srgb-linear",
    "display-p3",
    "display-p3-linear",
    "a98-rgb",
    "prophoto-rgb",
    "rec2020",
    "lab",
    "oklab",
    "xyz",
    "xyz-d50",
    "xyz-d65",
];

/// `ColorMix.polarColorSpaceValues`.
const POLAR_COLOR_SPACES: &[&str] = &["hsl", "hwb", "lch", "oklch"];

/// `ColorMix.hueInterpolationMethodModifiers`.
const HUE_INTERPOLATION_MODIFIERS: &[&str] = &["shorter", "longer", "increasing", "decreasing"];

#[derive(Clone, Debug, Default)]
pub struct ColorMix {
    color_percentages: Vec<CssValue>,
    color_interpolation_method: Option<CssValue>,
}

/// `getAllowedValue(id, values) != null` for an identifier value.
fn is_allowed(val: &CssValue, values: &[&str]) -> bool {
    values.iter().any(|v| is_ident(val, v))
}

/// `new org.w3c.css.properties.css3.CssColor(ac, e).getColor()` for a
/// one-value expression: the color, or the value itself when it is a
/// CSS-wide keyword, `attr()` or `var()`.
fn color_value(ac: &ApplContext, val: &CssValue) -> Result<CssValue, InvalidParam> {
    Ok(match check_color(ac, Some(val))? {
        Some(c) => c.into(),
        None => val.clone(),
    })
}

/// A percentage in a color/percentage pair must be in `[0%, 100%]`.
fn check_percentage(val: &CssValue, exp: &CssExpression) -> Result<(), InvalidParam> {
    if !val.get_checkable_value()?.is_positive() {
        return Err(InvalidParam::new(
            "value",
            &[&val.to_string(), &exp.to_string_from_start()],
        ));
    }
    if val.get_raw_type() == types::CSS_PERCENTAGE {
        let other = BigDecimal::from_i64(100);
        if val.get_percentage()?.get_value().compare_to(&other) == Ordering::Greater {
            return Err(InvalidParam::new(
                "lowerequal",
                &[&exp.to_string_from_start(), &other.to_string()],
            ));
        }
    }
    Ok(())
}

impl ColorMix {
    pub fn new() -> ColorMix {
        ColorMix::default()
    }

    /// `ColorMix.parseColorMix`: an optional interpolation method, then
    /// comma-separated color/percentage pairs.
    pub fn parse_color_mix(
        ac: &ApplContext,
        exp: &mut CssExpression,
        caller: &mut CssColor,
    ) -> Result<ColorMix, InvalidParam> {
        let mut color_mix = ColorMix::new();
        let mut expressions: Vec<CssExpression> = Vec::with_capacity(3);
        // Java copies the values only, so every operator in the split
        // expressions is the default one.
        let mut e = CssExpression::new();
        while !exp.end() {
            let val = need(exp.get_value().cloned())?;
            let op = exp.get_operator();
            e.add_value(val);
            if op == COMMA {
                expressions.push(std::mem::take(&mut e));
            } else if op != SPACE {
                return Err(operator_error(op));
            }
            exp.next();
        }
        if e.get_count() != 0 {
            expressions.push(e);
        }
        if expressions.is_empty() {
            return Err(colorfunc(&exp.to_string_from_start(), "color-mix"));
        }
        let first = need(expressions[0].get_value().cloned())?;
        if is_ident(&first, IN) {
            let mut method = expressions.remove(0);
            color_mix.set_color_interpolation_method(ac, &mut method, caller)?;
        }
        for mut colorex in expressions {
            color_mix.add_color_percentage_value(ac, &mut colorex, caller)?;
        }
        Ok(color_mix)
    }

    /// `ColorMix.parseColorInterpolationMethod`: `in <space>`, with an
    /// optional `<modifier> hue` for a polar color space, or
    /// `in <dashed-ident>`.
    pub fn parse_color_interpolation_method(
        _ac: &ApplContext,
        exp: &mut CssExpression,
        caller: &dyn fmt::Display,
    ) -> Result<CssValue, InvalidParam> {
        if exp.get_count() < 2 || exp.get_count() > 4 {
            return Err(unrecognize());
        }
        let val = need(exp.get_value().cloned())?;
        let op = exp.get_operator();
        if val.get_type() != types::CSS_IDENT || !is_ident(&val, IN) {
            return Err(value_error(&val, &caller.to_string()));
        }
        let mut values = Vec::with_capacity(4);
        values.push(val);
        if op != SPACE {
            return Err(operator_error(op));
        }
        exp.next();
        let mut val = need(exp.get_value().cloned())?;
        let op = exp.get_operator();
        if val.get_type() == types::CSS_DASHED_IDENT {
            values.push(val);
            exp.next();
            if !exp.end() {
                return Err(unrecognize());
            }
            return Ok(CssValueList::with_values(values).into());
        }
        if val.get_type() != types::CSS_IDENT {
            return Err(value_error(&val, &caller.to_string()));
        }
        if is_allowed(&val, RECTANGULAR_COLOR_SPACES) {
            values.push(val);
            exp.next();
            if !exp.end() {
                return Err(unrecognize());
            }
            return Ok(CssValueList::with_values(values).into());
        }
        if !is_allowed(&val, POLAR_COLOR_SPACES) {
            return Err(unrecognize());
        }
        values.push(val.clone());
        if op != SPACE {
            return Err(operator_error(op));
        }
        exp.next();
        if exp.end() {
            return Ok(CssValueList::with_values(values).into());
        }
        val = need(exp.get_value().cloned())?;
        let op = exp.get_operator();
        if val.get_type() == types::CSS_IDENT {
            if is_allowed(&val, HUE_INTERPOLATION_MODIFIERS) {
                values.push(val.clone());
            }
            if op != SPACE {
                return Err(operator_error(op));
            }
            exp.next();
            val = need(exp.get_value().cloned())?;
            // Java's `hue.equals(val.getIdent())`: `getIdent()` throws on a
            // value that is not an identifier.
            val.get_ident()?;
            if is_ident(&val, HUE) {
                values.push(val);
                exp.next();
                if !exp.end() {
                    return Err(unrecognize());
                }
                return Ok(CssValueList::with_values(values).into());
            }
        }
        Err(value_error(&val, &caller.to_string()))
    }

    /// `ColorMix.parseColorPercentageValue`: a color and an optional
    /// percentage, in either order.
    pub fn parse_color_percentage_value(
        ac: &ApplContext,
        exp: &mut CssExpression,
        caller: &dyn fmt::Display,
    ) -> Result<CssValue, InvalidParam> {
        if exp.get_count() > 2 {
            return Err(unrecognize());
        }
        let mut values = Vec::with_capacity(2);
        let val = need(exp.get_value().cloned())?;
        let op = exp.get_operator();
        let got_percentage = val.get_type() == types::CSS_PERCENTAGE;
        if got_percentage {
            check_percentage(&val, exp)?;
            values.push(val);
        } else {
            values.push(color_value(ac, &val)?);
        }
        exp.next();
        if !exp.end() {
            if op != SPACE {
                return Err(operator_error(op));
            }
            let val = need(exp.get_value().cloned())?;
            if val.get_type() == types::CSS_PERCENTAGE {
                if got_percentage {
                    return Err(value_error(&val, &caller.to_string()));
                }
                check_percentage(&val, exp)?;
                values.push(val);
            } else {
                if !got_percentage {
                    return Err(value_error(&val, &caller.to_string()));
                }
                values.push(color_value(ac, &val)?);
            }
            exp.next();
        }
        Ok(if values.len() == 1 {
            values.remove(0)
        } else {
            CssValueList::with_values(values).into()
        })
    }

    pub fn add_color_percentage_value(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
        caller: &dyn fmt::Display,
    ) -> Result<(), InvalidParam> {
        let v = ColorMix::parse_color_percentage_value(ac, exp, caller)?;
        self.color_percentages.push(v);
        Ok(())
    }

    pub fn set_color_interpolation_method(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
        caller: &dyn fmt::Display,
    ) -> Result<(), InvalidParam> {
        self.color_interpolation_method =
            Some(ColorMix::parse_color_interpolation_method(ac, exp, caller)?);
        Ok(())
    }
}

impl fmt::Display for ColorMix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("color-mix(")?;
        let mut is_first = true;
        if let Some(m) = &self.color_interpolation_method {
            write!(f, "{m}")?;
            is_first = false;
        }
        for v in &self.color_percentages {
            if !is_first {
                f.write_str(", ")?;
            }
            is_first = false;
            write!(f, "{v}")?;
        }
        f.write_str(")")
    }
}

/// Java `equals` always returns `false`.
impl PartialEq for ColorMix {
    fn eq(&self, _other: &Self) -> bool {
        false
    }
}
