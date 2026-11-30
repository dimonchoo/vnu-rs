//! `org.w3c.css.values.color.RGB` and `RGBA`.

use std::cmp::Ordering;
use std::fmt;
use std::ops::ControlFlow;

use super::{
    NONE, RELATIVE, colorfunc, func_repr, invalid_color, is_ident, is_one_of, need, or_null,
    parse_origin,
};
use crate::util::{ApplContext, InvalidParam};
use crate::values::decimal::BigDecimal;
use crate::values::int_number;
use crate::values::operator::{COMMA, SPACE};
use crate::values::{CssColor, CssExpression, CssNumber, CssPercentage, CssValue, types};

/// `RGBA.colorRelativeValues`.
const RELATIVE_VALUES: &[&str] = &["r", "g", "b", "alpha"];

/// `rgb(r g b)` or the legacy `rgb(r, g, b)`.
#[derive(Clone, Debug, Default)]
pub struct Rgb {
    percent: bool,
    pub(crate) is_modern: bool,
    pub(crate) vr: Option<CssValue>,
    pub(crate) vg: Option<CssValue>,
    pub(crate) vb: Option<CssValue>,
}

impl Rgb {
    pub fn new() -> Rgb {
        Rgb::default()
    }

    /// `new RGB(isModernCss, r, g, b)`.
    pub fn with_ints(is_modern: bool, r: i32, g: i32, b: i32) -> Rgb {
        Rgb {
            percent: false,
            is_modern,
            vr: Some(int_number(r)),
            vg: Some(int_number(g)),
            vb: Some(int_number(b)),
        }
    }

    /// `filterValue`: a negative component is `0`, a number above 255 is
    /// `255`, a percentage above 100% is `100%` (Java warns `out-of-range`).
    pub fn filter_value(ac: &ApplContext, val: &CssValue) -> Result<CssValue, InvalidParam> {
        if val.get_raw_type() == types::CSS_CALC {
            return Ok(val.clone());
        }
        match val.get_type() {
            types::CSS_NUMBER => {
                if !val.get_checkable_value()?.warn_positiveness(ac, "RGB") {
                    return Ok(int_number(0));
                }
                if val.get_raw_type() == types::CSS_NUMBER && val.get_number()?.get_value() > 255.0
                {
                    return Ok(int_number(255));
                }
            }
            types::CSS_PERCENTAGE => {
                if !val.get_checkable_value()?.warn_positiveness(ac, "RGB") {
                    return Ok(int_number(0));
                }
                if val.get_raw_type() == types::CSS_PERCENTAGE
                    && val.get_percentage()?.float_value() > 100.0
                {
                    return Ok(CssPercentage::with_int(100).into());
                }
            }
            _ => {}
        }
        Ok(val.clone())
    }

    pub fn set_red(&mut self, ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
        self.vr = Some(Rgb::filter_value(ac, val)?);
        Ok(())
    }

    pub fn set_green(&mut self, ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
        self.vg = Some(Rgb::filter_value(ac, val)?);
        Ok(())
    }

    pub fn set_blue(&mut self, ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
        self.vb = Some(Rgb::filter_value(ac, val)?);
        Ok(())
    }

    pub fn is_percent(&self) -> bool {
        self.percent
    }

    pub fn set_percent(&mut self, percent: bool) {
        self.percent = percent;
    }

    pub(crate) fn set_modern_style(&mut self, is_modern: bool) {
        self.is_modern = is_modern;
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (r, g, b) = (or_null(&self.vr), or_null(&self.vg), or_null(&self.vb));
        if self.is_modern {
            write!(f, "rgb({r} {g} {b})")
        } else {
            write!(f, "rgb({r}, {g}, {b})")
        }
    }
}

/// Java `equals`: all three components set and equal.
impl PartialEq for Rgb {
    fn eq(&self, other: &Self) -> bool {
        match (
            &self.vr, &self.vg, &self.vb, &other.vr, &other.vg, &other.vb,
        ) {
            (Some(r), Some(g), Some(b), Some(or), Some(og), Some(ob)) => {
                r == or && g == og && b == ob
            }
            _ => false,
        }
    }
}

/// `rgb()` / `rgba()` with an alpha, a relative `from` color, or a
/// `#rgb[a]` / `#rrggbb[aa]` hex color.
#[derive(Clone, Debug)]
pub struct Rgba {
    pub(crate) rgb: Rgb,
    /// `setRepresentationString`: printed instead of the components.
    output: Option<String>,
    fname: String,
    pub(crate) va: Option<CssValue>,
    is_relative: bool,
    from_value: Option<CssValue>,
}

impl Default for Rgba {
    fn default() -> Self {
        Rgba::new()
    }
}

/// `none` in modern syntax, or a channel keyword of a relative color.
fn component_ident(val: &CssValue, modern: bool, relative: bool) -> bool {
    (is_ident(val, NONE) && modern) || (relative && is_one_of(val, RELATIVE_VALUES))
}

impl Rgba {
    pub fn new() -> Rgba {
        Rgba::with_function_name("rgba")
    }

    /// `new RGBA(fname)`.
    pub fn with_function_name(fname: &str) -> Rgba {
        Rgba {
            rgb: Rgb::new(),
            output: None,
            fname: fname.to_string(),
            va: None,
            is_relative: false,
            from_value: None,
        }
    }

    /// `new RGBA(isModernCss, r, g, b)`.
    pub fn with_ints(is_modern: bool, r: i32, g: i32, b: i32) -> Rgba {
        Rgba {
            rgb: Rgb::with_ints(is_modern, r, g, b),
            ..Rgba::new()
        }
    }

    /// `new RGBA(isModernCss, r, g, b, a)`.
    pub fn with_alpha(is_modern: bool, r: i32, g: i32, b: i32, a: f32) -> Rgba {
        let mut n = CssNumber::new();
        n.set_float_value(a);
        Rgba {
            va: Some(n.into()),
            ..Rgba::with_ints(is_modern, r, g, b)
        }
    }

    pub fn set_function_name(&mut self, fname: &str) {
        self.fname = fname.to_string();
    }

    pub(crate) fn set_representation_string(&mut self, s: String) {
        self.output = Some(s);
    }

    /// `filterAlpha`: a negative alpha is `0`, a number above 1 is `1`, a
    /// percentage above 100% is `100%` (Java warns `out-of-range`).
    pub fn filter_alpha(_ac: &ApplContext, val: &CssValue) -> Result<CssValue, InvalidParam> {
        if val.get_raw_type() == types::CSS_CALC {
            return Ok(val.clone());
        }
        match val.get_type() {
            types::CSS_NUMBER => {
                if !val.get_checkable_value()?.is_positive() {
                    return Ok(int_number(0));
                }
                if val.get_raw_type() == types::CSS_NUMBER
                    && val
                        .get_number()?
                        .get_big_decimal_value()
                        .compare_to(&BigDecimal::from_i64(1))
                        == Ordering::Greater
                {
                    return Ok(int_number(1));
                }
            }
            types::CSS_PERCENTAGE => {
                if !val.get_checkable_value()?.is_positive() {
                    return Ok(int_number(0));
                }
                if val.get_raw_type() == types::CSS_PERCENTAGE
                    && val.get_percentage()?.float_value() > 100.0
                {
                    return Ok(CssPercentage::with_int(100).into());
                }
            }
            _ => {}
        }
        Ok(val.clone())
    }

    pub fn set_red(&mut self, ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
        self.rgb.set_red(ac, val)
    }

    pub fn set_green(&mut self, ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
        self.rgb.set_green(ac, val)
    }

    pub fn set_blue(&mut self, ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
        self.rgb.set_blue(ac, val)
    }

    pub fn set_alpha(&mut self, ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
        self.output = None;
        self.va = Some(Rgba::filter_alpha(ac, val)?);
        Ok(())
    }

    /// `parseShortRGBColor`: `#rgb`, `#rgba`, `#rrggbb` or `#rrggbbaa`. Java
    /// does not double the short digits: `#fff` has components 15.
    pub fn parse_short_rgb_color(_ac: &ApplContext, s: &str) -> Result<Rgba, InvalidParam> {
        let err = || InvalidParam::new("rgb", &[s]);
        let chars: Vec<u16> = s.encode_utf16().collect();
        let digit = |i: usize| {
            char::from_u32(u32::from(chars[i]))
                .and_then(|c| c.to_digit(16))
                .map(|d| d as i32)
                .ok_or_else(err)
        };
        let pair = |i: usize| Ok::<i32, InvalidParam>((digit(i)? << 4) + digit(i + 1)?);
        let (r, g, b, a) = match chars.len() {
            5 => {
                let a = digit(4)?;
                (digit(1)?, digit(2)?, digit(3)?, Some(a))
            }
            4 => (digit(1)?, digit(2)?, digit(3)?, None),
            9 => {
                let a = pair(7)?;
                (pair(1)?, pair(3)?, pair(5)?, Some(a))
            }
            7 => (pair(1)?, pair(3)?, pair(5)?, None),
            _ => return Err(err()),
        };
        let mut rgba = match a {
            Some(a) => Rgba::with_alpha(true, r, g, b, a as f32),
            None => Rgba::with_ints(true, r, g, b),
        };
        rgba.set_representation_string(s.to_string());
        Ok(rgba)
    }

    /// `parseModernRGBA`: the arguments of `rgb()` / `rgba()`, in modern
    /// (space) or legacy (comma) syntax. `funcname` is printed back when a
    /// `var()` stops the parse.
    pub fn parse_modern_rgba(
        ac: &ApplContext,
        exp: &mut CssExpression,
        caller: &mut CssColor,
        funcname: &str,
    ) -> Result<Rgba, InvalidParam> {
        let mut rgba = Rgba::new();
        match funcname.rfind('(') {
            Some(paren) if paren > 0 => rgba.set_function_name(&funcname[..paren]),
            _ => rgba.set_function_name(funcname),
        }
        if exp.has_css_variable() {
            caller.mark_css_variable();
        }
        let mut op = exp.get_operator();
        let Some(mut val) = exp.get_value().cloned() else {
            if !exp.has_css_variable() {
                return Err(invalid_color());
            }
            rgba.set_representation_string(func_repr(funcname, exp));
            return Ok(rgba);
        };
        if is_ident(&val, RELATIVE) {
            (rgba.from_value, val, op) = parse_origin(ac, exp, op)?;
            rgba.is_relative = true;
            rgba.rgb.is_modern = true;
        }
        rgba.rgb.set_modern_style(op == SPACE);
        let ControlFlow::Continue(red_unit) = rgba.parse_red(ac, exp, caller, funcname, val)?
        else {
            return Ok(rgba);
        };
        if rgba
            .parse_green(ac, exp, caller, funcname, red_unit)?
            .is_break()
        {
            return Ok(rgba);
        }
        let ControlFlow::Continue(op) = rgba.parse_blue(ac, exp, caller, funcname, red_unit)?
        else {
            return Ok(rgba);
        };
        rgba.parse_alpha(ac, exp, caller, funcname, op)?;
        Ok(rgba)
    }

    fn channel_error(&self, val: &CssValue) -> InvalidParam {
        colorfunc(val, &self.fname)
    }

    /// A green or blue number or percentage: Java refuses one whose unit
    /// differs from the red channel's, `red_unit`.
    fn check_unit(&self, val: &CssValue, red_unit: Option<i32>) -> Result<(), InvalidParam> {
        if red_unit.is_some_and(|unit| unit != val.get_type()) {
            return Err(self.channel_error(val));
        }
        Ok(())
    }

    /// Keeps the arguments as written and ends the parse.
    fn stop<C>(&mut self, exp: &CssExpression, funcname: &str) -> ControlFlow<(), C> {
        self.set_representation_string(func_repr(funcname, exp));
        ControlFlow::Break(())
    }

    /// The red channel, `val`. Continues with its unit (`CSS_NUMBER` or
    /// `CSS_PERCENTAGE`), if it has one.
    fn parse_red(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
        caller: &mut CssColor,
        funcname: &str,
        val: CssValue,
    ) -> Result<ControlFlow<(), Option<i32>>, InvalidParam> {
        match val.get_type() {
            types::CSS_VARIABLE => {
                exp.mark_css_variable();
                caller.mark_css_variable();
                if exp.get_remaining_count() >= 3 {
                    self.set_red(ac, &val)?;
                } else {
                    return Ok(self.stop(exp, funcname));
                }
            }
            t @ (types::CSS_NUMBER | types::CSS_PERCENTAGE) => {
                self.set_red(ac, &val)?;
                return Ok(ControlFlow::Continue(Some(t)));
            }
            t => {
                if t == types::CSS_IDENT
                    && component_ident(&val, self.rgb.is_modern, self.is_relative)
                {
                    self.set_red(ac, &val)?;
                } else if !exp.has_css_variable() {
                    return Err(self.channel_error(&val));
                }
            }
        }
        Ok(ControlFlow::Continue(None))
    }

    /// The green channel, after the red one.
    fn parse_green(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
        caller: &mut CssColor,
        funcname: &str,
        red_unit: Option<i32>,
    ) -> Result<ControlFlow<()>, InvalidParam> {
        exp.next();
        let next = exp.get_value().cloned();
        let op = exp.get_operator();
        let modern = self.rgb.is_modern;
        if (next.is_none() || (modern && op != SPACE) || (!modern && op != COMMA))
            && !exp.has_css_variable()
        {
            exp.starts();
            return Err(invalid_color());
        }
        let val = need(next)?;
        match val.get_type() {
            types::CSS_VARIABLE => {
                exp.mark_css_variable();
                caller.mark_css_variable();
                if exp.get_remaining_count() >= 2 {
                    self.set_green(ac, &val)?;
                } else {
                    return Ok(self.stop(exp, funcname));
                }
            }
            types::CSS_NUMBER | types::CSS_PERCENTAGE => {
                self.check_unit(&val, red_unit)?;
                self.set_green(ac, &val)?;
            }
            t => {
                if t == types::CSS_IDENT && component_ident(&val, modern, self.is_relative) {
                    self.set_green(ac, &val)?;
                } else {
                    if t == types::CSS_IDENT || t == types::CSS_SWITCH {
                        exp.precedent();
                    }
                    if !exp.has_css_variable() {
                        return Err(self.channel_error(&val));
                    }
                }
            }
        }
        Ok(ControlFlow::Continue(()))
    }

    /// The blue channel, after the green one. Continues with its operator.
    fn parse_blue(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
        caller: &mut CssColor,
        funcname: &str,
        red_unit: Option<i32>,
    ) -> Result<ControlFlow<(), char>, InvalidParam> {
        exp.next();
        let next = exp.get_value().cloned();
        let op = exp.get_operator();
        let Some(val) = next else {
            if !exp.has_css_variable() {
                exp.starts();
                return Err(invalid_color());
            }
            return Ok(self.stop(exp, funcname));
        };
        match val.get_type() {
            types::CSS_VARIABLE => {
                exp.mark_css_variable();
                caller.mark_css_variable();
                if exp.get_remaining_count() >= 1 {
                    self.set_blue(ac, &val)?;
                } else {
                    return Ok(self.stop(exp, funcname));
                }
            }
            types::CSS_NUMBER | types::CSS_PERCENTAGE => {
                self.check_unit(&val, red_unit)?;
                self.set_blue(ac, &val)?;
            }
            t => {
                if t == types::CSS_IDENT
                    && component_ident(&val, self.rgb.is_modern, self.is_relative)
                {
                    self.set_blue(ac, &val)?;
                } else {
                    if t == types::CSS_IDENT || t == types::CSS_SWITCH {
                        exp.precedent();
                    }
                    if !exp.has_css_variable() {
                        return Err(self.channel_error(&val));
                    }
                }
            }
        }
        Ok(ControlFlow::Continue(op))
    }

    /// The optional alpha after the blue channel, whose operator is `op`:
    /// `/ alpha` in the modern syntax, `, alpha` in the legacy one.
    fn parse_alpha(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
        caller: &mut CssColor,
        funcname: &str,
        op: char,
    ) -> Result<(), InvalidParam> {
        exp.next();
        if exp.end() {
            return Ok(());
        }
        let modern = self.rgb.is_modern;
        if ((modern && op != SPACE) || (!modern && op != COMMA)) && !exp.has_css_variable() {
            return Err(invalid_color());
        }
        if modern {
            let sep = need(exp.get_value().cloned())?;
            let op = exp.get_operator();
            if sep.get_type() != types::CSS_SWITCH && !exp.has_css_variable() {
                return Err(colorfunc(&sep, "LCH"));
            }
            if op != SPACE && !exp.has_css_variable() {
                return Err(invalid_color());
            }
            exp.next();
        }
        let Some(val) = exp.get_value().cloned() else {
            if !exp.has_css_variable() {
                exp.starts();
                return Err(invalid_color());
            }
            self.set_representation_string(func_repr(funcname, exp));
            return Ok(());
        };
        match val.get_type() {
            types::CSS_VARIABLE => {
                exp.mark_css_variable();
                caller.mark_css_variable();
                self.set_alpha(ac, &val)?;
            }
            types::CSS_NUMBER | types::CSS_PERCENTAGE => self.set_alpha(ac, &val)?,
            t => {
                if t == types::CSS_IDENT && component_ident(&val, modern, self.is_relative) {
                    self.set_alpha(ac, &val)?;
                } else if !exp.has_css_variable() {
                    return Err(self.channel_error(&val));
                }
            }
        }
        Ok(())
    }
}

impl fmt::Display for Rgba {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(o) = &self.output {
            return f.write_str(o);
        }
        let rgb = &self.rgb;
        let (r, g, b) = (or_null(&rgb.vr), or_null(&rgb.vg), or_null(&rgb.vb));
        if rgb.is_modern {
            if self.is_relative {
                write!(f, "from {} ", or_null(&self.from_value))?;
            }
            write!(f, "rgb({r} {g} {b}")?;
            if let Some(a) = &self.va {
                write!(f, " / {a}")?;
            }
        } else {
            write!(f, "{}({r}, {g}, {b}", self.fname)?;
            if let Some(a) = &self.va {
                write!(f, ", {a}")?;
            }
        }
        f.write_str(")")
    }
}

/// Java `equals`: the components and the alpha.
impl PartialEq for Rgba {
    fn eq(&self, other: &Self) -> bool {
        self.rgb == other.rgb && self.va == other.va
    }
}
