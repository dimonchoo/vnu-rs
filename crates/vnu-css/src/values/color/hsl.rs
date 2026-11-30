//! `org.w3c.css.values.color.HSL`: `hsl()` and `hsla()`.

use std::fmt;
use std::ops::ControlFlow;

use super::{
    NONE, RELATIVE, Rgba, colorfunc, func_repr, invalid_color, is_ident, is_one_of, need, or_null,
    parse_origin,
};
use crate::util::{ApplContext, InvalidParam};
use crate::values::int_number;
use crate::values::operator::{COMMA, SPACE};
use crate::values::{CssColor, CssExpression, CssNumber, CssPercentage, CssValue, types};

/// `HSL.colorRelativeValues`.
const RELATIVE_VALUES: &[&str] = &["h", "s", "l", "alpha"];

const NAME: &str = "HSL";

/// `((p % 360) + 360) % 360`, computed in `double` as Java does.
fn wrap_hue(p: f32) -> CssValue {
    let mut n = CssNumber::new();
    n.set_float_value(((f64::from(p) % 360.0 + 360.0) % 360.0) as f32);
    n.into()
}

#[derive(Clone, Debug)]
pub struct Hsl {
    /// Printed instead of the components (a `var()` stopped the parse).
    output: Option<String>,
    pub(crate) vh: Option<CssValue>,
    pub(crate) vs: Option<CssValue>,
    pub(crate) vl: Option<CssValue>,
    pub(crate) va: Option<CssValue>,
    is_relative: bool,
    from_value: Option<CssValue>,
    functionname: String,
}

impl Default for Hsl {
    fn default() -> Self {
        Hsl::new()
    }
}

impl Hsl {
    pub fn new() -> Hsl {
        Hsl {
            output: None,
            vh: None,
            vs: None,
            vl: None,
            va: None,
            is_relative: false,
            from_value: None,
            functionname: "hsl".to_string(),
        }
    }

    /// `HSL.parseHSL`: the arguments of `hsl()` / `hsla()`.
    pub fn parse_hsl(
        ac: &ApplContext,
        exp: &mut CssExpression,
        caller: &mut CssColor,
    ) -> Result<Hsl, InvalidParam> {
        let val = exp.get_value().cloned();
        let op = exp.get_operator();
        let mut hsl = Hsl::new();
        let separator_space = op == SPACE;

        if exp.has_css_variable() {
            caller.mark_css_variable();
            if exp.get_count() < 3 {
                while !exp.end() {
                    if let Some(CssValue::Variable(v)) = exp.get_value()
                        && v.get_variable_expression()
                            .is_some_and(|e| e.get_count() > 1)
                    {
                        return Ok(hsl);
                    }
                    exp.next();
                }
                return Ok(hsl);
            }
        }
        if val.is_none() || (!separator_space && op != COMMA) {
            if !exp.has_css_variable() {
                return Err(invalid_color());
            }
            hsl.output = Some(func_repr("hsl(", exp));
            return Ok(hsl);
        }
        let mut first = need(val)?;
        if is_ident(&first, RELATIVE) {
            (hsl.from_value, first, _) = parse_origin(ac, exp, op)?;
            hsl.is_relative = true;
        }
        if hsl
            .parse_hue(ac, exp, caller, first, separator_space)?
            .is_break()
            || hsl
                .parse_saturation(ac, exp, caller, separator_space)?
                .is_break()
        {
            return Ok(hsl);
        }
        let op = hsl.parse_lightness(ac, exp, separator_space)?;
        if hsl.parse_alpha(ac, exp, op, separator_space)?.is_break() {
            return Ok(hsl);
        }
        if !exp.end() && !exp.has_css_variable() {
            return Err(colorfunc(&or_null(&exp.get_value().cloned()), NAME));
        }
        Ok(hsl)
    }

    /// `none` with space separators, or a channel keyword of a relative
    /// color.
    fn relative_ident(&self, val: &CssValue, separator_space: bool) -> bool {
        (separator_space && is_ident(val, NONE))
            || (self.is_relative && is_one_of(val, RELATIVE_VALUES))
    }

    /// Keeps the arguments as written and ends the parse.
    fn stop(&mut self, exp: &CssExpression) -> ControlFlow<()> {
        self.output = Some(func_repr("hsl(", exp));
        ControlFlow::Break(())
    }

    /// The hue channel, `val`.
    fn parse_hue(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
        caller: &mut CssColor,
        val: CssValue,
        separator_space: bool,
    ) -> Result<ControlFlow<()>, InvalidParam> {
        match val.get_type() {
            types::CSS_VARIABLE => {
                exp.mark_css_variable();
                caller.mark_css_variable();
                if exp.get_remaining_count() >= 3 {
                    self.set_hue(ac, &val)?;
                } else {
                    return Ok(self.stop(exp));
                }
            }
            types::CSS_ANGLE | types::CSS_NUMBER => self.set_hue(ac, &val)?,
            t => {
                if t == types::CSS_IDENT && self.relative_ident(&val, separator_space) {
                    self.set_hue(ac, &val)?;
                } else if !exp.has_css_variable() {
                    return Err(colorfunc(&val, NAME));
                }
            }
        }
        Ok(ControlFlow::Continue(()))
    }

    /// The saturation channel, after the hue.
    fn parse_saturation(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
        caller: &mut CssColor,
        separator_space: bool,
    ) -> Result<ControlFlow<()>, InvalidParam> {
        exp.next();
        let next = exp.get_value().cloned();
        let op = exp.get_operator();
        if (next.is_none()
            || ((self.is_relative || separator_space) && op != SPACE)
            || (!separator_space && op != COMMA))
            && !exp.has_css_variable()
        {
            return Err(invalid_color());
        }
        let val = need(next)?;
        match val.get_type() {
            types::CSS_VARIABLE => {
                exp.mark_css_variable();
                caller.mark_css_variable();
                if exp.get_remaining_count() >= 2 {
                    self.set_saturation(ac, &val)?;
                } else {
                    return Ok(self.stop(exp));
                }
            }
            types::CSS_NUMBER if !separator_space => return Err(colorfunc(&val, NAME)),
            types::CSS_NUMBER | types::CSS_PERCENTAGE => self.set_saturation(ac, &val)?,
            t => {
                if t == types::CSS_IDENT && self.relative_ident(&val, separator_space) {
                    self.set_saturation(ac, &val)?;
                } else {
                    if t == types::CSS_IDENT || t == types::CSS_SWITCH {
                        exp.precedent();
                    }
                    exp.starts();
                    if !exp.has_css_variable() {
                        return Err(colorfunc(&val, NAME));
                    }
                }
            }
        }
        Ok(ControlFlow::Continue(()))
    }

    /// The lightness channel, after the saturation. Returns its operator.
    fn parse_lightness(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
        separator_space: bool,
    ) -> Result<char, InvalidParam> {
        exp.next();
        let next = exp.get_value().cloned();
        let op = exp.get_operator();
        if next.is_none() && !exp.has_css_variable() {
            return Err(invalid_color());
        }
        let val = need(next)?;
        match val.get_type() {
            types::CSS_NUMBER if !separator_space => return Err(colorfunc(&val, NAME)),
            types::CSS_NUMBER | types::CSS_PERCENTAGE | types::CSS_VARIABLE => {
                self.set_lightness(ac, &val)?;
            }
            t => {
                if t == types::CSS_IDENT && self.relative_ident(&val, separator_space) {
                    self.set_lightness(ac, &val)?;
                } else {
                    if t == types::CSS_IDENT || t == types::CSS_SWITCH {
                        exp.precedent();
                    }
                    exp.starts();
                    if !exp.has_css_variable() {
                        return Err(colorfunc(&val, NAME));
                    }
                }
            }
        }
        Ok(op)
    }

    /// The optional alpha after the lightness, whose operator is `op`:
    /// `, alpha` in the legacy syntax, `/ alpha` in the modern one.
    /// Breaks when the arguments end before it.
    fn parse_alpha(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
        op: char,
        separator_space: bool,
    ) -> Result<ControlFlow<()>, InvalidParam> {
        exp.next();
        if exp.end() {
            return Ok(ControlFlow::Break(()));
        }
        if op == COMMA && !separator_space && !self.is_relative {
            let val = need(exp.get_value().cloned())?;
            match val.get_type() {
                types::CSS_NUMBER | types::CSS_PERCENTAGE | types::CSS_VARIABLE => {
                    self.set_alpha(ac, &val)?;
                }
                _ => {
                    exp.starts();
                    if !exp.has_css_variable() {
                        return Err(colorfunc(&val, NAME));
                    }
                }
            }
        } else {
            if op != SPACE && !exp.has_css_variable() {
                return Err(invalid_color());
            }
            let sep = need(exp.get_value().cloned())?;
            let op = exp.get_operator();
            if sep.get_type() != types::CSS_SWITCH && !exp.has_css_variable() {
                return Err(colorfunc(&sep, NAME));
            }
            if op != SPACE && !exp.has_css_variable() {
                return Err(invalid_color());
            }
            exp.next();
            if exp.end() && !exp.has_css_variable() {
                return Err(colorfunc(&or_null(&exp.get_value().cloned()), NAME));
            }
            let Some(val) = exp.get_value().cloned() else {
                return Ok(self.stop(exp));
            };
            match val.get_type() {
                types::CSS_NUMBER | types::CSS_PERCENTAGE | types::CSS_VARIABLE => {
                    self.set_alpha(ac, &val)?;
                }
                t => {
                    if t == types::CSS_IDENT
                        && op != COMMA
                        && (is_ident(&val, NONE)
                            || (self.is_relative && is_one_of(&val, RELATIVE_VALUES)))
                    {
                        self.set_alpha(ac, &val)?;
                    } else if !exp.has_css_variable() {
                        return Err(colorfunc(&val, NAME));
                    }
                }
            }
        }
        exp.next();
        Ok(ControlFlow::Continue(()))
    }

    /// `filterValue`: a negative saturation or lightness is `0`, a
    /// percentage above 100% is `100%` (Java warns `out-of-range`).
    pub(crate) fn filter_value(ac: &ApplContext, val: &CssValue) -> Result<CssValue, InvalidParam> {
        if val.get_raw_type() == types::CSS_CALC {
            return Ok(val.clone());
        }
        let t = val.get_type();
        if t == types::CSS_PERCENTAGE || t == types::CSS_NUMBER {
            if !val.get_checkable_value()?.warn_positiveness(ac, "RGB") {
                return Ok(int_number(0));
            }
            if val.get_raw_type() == types::CSS_PERCENTAGE
                && val.get_percentage()?.float_value() > 100.0
            {
                return Ok(CssPercentage::with_int(100).into());
            }
        }
        Ok(val.clone())
    }

    /// `filterHue`: a number hue out of `[0, 360]` wraps around; an angle
    /// is normalized to `[0, 360deg)`.
    pub(crate) fn filter_hue(_ac: &ApplContext, val: &CssValue) -> Result<CssValue, InvalidParam> {
        if val.get_raw_type() == types::CSS_CALC {
            return Ok(val.clone());
        }
        match val.get_type() {
            types::CSS_NUMBER => {
                if val.get_raw_type() == types::CSS_NUMBER {
                    let p = val.get_number()?.get_value();
                    if !val.get_checkable_value()?.is_positive() || p > 360.0 {
                        return Ok(wrap_hue(p));
                    }
                }
            }
            types::CSS_ANGLE => {
                if val.get_raw_type() == types::CSS_ANGLE {
                    let mut a = val.get_angle()?;
                    a.normalize_value();
                    return Ok(a.into());
                }
            }
            _ => {}
        }
        Ok(val.clone())
    }

    pub fn set_hue(&mut self, ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
        self.output = None;
        self.vh = Some(Hsl::filter_hue(ac, val)?);
        Ok(())
    }

    pub fn set_saturation(&mut self, ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
        self.output = None;
        self.vs = Some(Hsl::filter_value(ac, val)?);
        Ok(())
    }

    pub fn set_lightness(&mut self, ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
        self.output = None;
        self.vl = Some(Hsl::filter_value(ac, val)?);
        Ok(())
    }

    pub fn set_alpha(&mut self, ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
        self.output = None;
        self.va = Some(Rgba::filter_alpha(ac, val)?);
        Ok(())
    }

    pub fn set_function_name(&mut self, name: &str) {
        self.functionname = name.to_string();
    }
}

/// Always printed in the modern syntax, even when parsed with commas.
impl fmt::Display for Hsl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(o) = &self.output {
            return f.write_str(o);
        }
        write!(f, "{}(", self.functionname)?;
        if self.is_relative {
            write!(f, "from {} ", or_null(&self.from_value))?;
        }
        write!(
            f,
            "{} {} {}",
            or_null(&self.vh),
            or_null(&self.vs),
            or_null(&self.vl)
        )?;
        if let Some(a) = &self.va {
            write!(f, " / {a}")?;
        }
        f.write_str(")")
    }
}

/// Java `equals`: the components set and equal, the alpha, and for a
/// relative color the origin.
impl PartialEq for Hsl {
    fn eq(&self, other: &Self) -> bool {
        let (Some(h), Some(s), Some(l)) = (&self.vh, &self.vs, &self.vl) else {
            return false;
        };
        let (Some(oh), Some(os), Some(ol)) = (&other.vh, &other.vs, &other.vl) else {
            return false;
        };
        if self.is_relative && (!other.is_relative || self.from_value != other.from_value) {
            return false;
        }
        h == oh && s == os && l == ol && self.va == other.va
    }
}
