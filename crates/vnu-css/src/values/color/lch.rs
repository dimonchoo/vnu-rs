//! `org.w3c.css.values.color.LCH` and `OKLCH`: `lch()` and `oklch()`.

use std::cmp::Ordering;
use std::fmt;
use std::ops::ControlFlow;

use super::{
    Lab, NONE, RELATIVE, Rgba, colorfunc, func_repr, invalid_color, is_ident, is_one_of, need,
    or_null, parse_origin,
};
use crate::util::{ApplContext, InvalidParam};
use crate::values::decimal::BigDecimal;
use crate::values::operator::SPACE;
use crate::values::{CssCheckableValue, CssColor, CssExpression, CssNumber, CssValue, types};

/// `LCH.colorRelativeValues`.
const RELATIVE_VALUES: &[&str] = &["l", "c", "h", "alpha"];

const NAME: &str = "LCH";

/// `LCH`, or `OKLCH` when `ok` is set (Java's subclass only changes the
/// printed function name).
#[derive(Clone, Debug, Default)]
pub struct Lch {
    /// Printed instead of the components (a `var()` stopped the parse).
    output: Option<String>,
    pub(crate) vl: Option<CssValue>,
    pub(crate) vc: Option<CssValue>,
    pub(crate) vh: Option<CssValue>,
    pub(crate) alpha: Option<CssValue>,
    fa_set: bool,
    is_relative: bool,
    from_value: Option<CssValue>,
    ok: bool,
}

impl Lch {
    pub fn new() -> Lch {
        Lch::default()
    }

    pub fn is_ok(&self) -> bool {
        self.ok
    }

    /// `OKLCH.parseOKLCHColor`. Java copies the components into a new
    /// `OKLCH` but not the representation kept for `var()`.
    pub fn parse_oklch_color(
        ac: &ApplContext,
        exp: &mut CssExpression,
        caller: &mut CssColor,
    ) -> Result<Lch, InvalidParam> {
        let mut lch = Lch::parse_lch_color(ac, exp, caller)?;
        lch.output = None;
        lch.ok = true;
        Ok(lch)
    }

    /// `LCH.parseLCHColor`: the arguments of `lch()`.
    pub fn parse_lch_color(
        ac: &ApplContext,
        exp: &mut CssExpression,
        caller: &mut CssColor,
    ) -> Result<Lch, InvalidParam> {
        if exp.has_css_variable() {
            caller.mark_css_variable();
        }
        let mut lch = Lch::new();
        let val = exp.get_value().cloned();
        let op = exp.get_operator();
        if val.is_none() || op != SPACE {
            if !exp.has_css_variable() {
                return Err(invalid_color());
            }
            lch.output = Some(func_repr("lch(", exp));
        }
        let mut first = need(val)?;
        if is_ident(&first, RELATIVE) {
            (lch.from_value, first, _) = parse_origin(ac, exp, op)?;
            lch.is_relative = true;
        }
        if lch.parse_lightness(ac, exp, caller, first)?.is_break()
            || lch.parse_chroma(ac, exp, caller)?.is_break()
        {
            return Ok(lch);
        }
        let ControlFlow::Continue(op) = lch.parse_hue(ac, exp, caller)? else {
            return Ok(lch);
        };
        lch.parse_alpha(ac, exp, op)?;
        if !exp.end() && !exp.has_css_variable() {
            exp.starts();
            return Err(colorfunc(&exp.to_string_from_start(), NAME));
        }
        Ok(lch)
    }

    /// `none`, or a channel keyword of a relative color.
    fn component_ident(&self, val: &CssValue) -> bool {
        is_ident(val, NONE) || (self.is_relative && is_one_of(val, RELATIVE_VALUES))
    }

    /// Keeps the arguments as written and ends the parse.
    fn stop<C>(&mut self, exp: &CssExpression) -> ControlFlow<(), C> {
        self.output = Some(func_repr("lch(", exp));
        ControlFlow::Break(())
    }

    /// The lightness channel, `val`.
    fn parse_lightness(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
        caller: &mut CssColor,
        val: CssValue,
    ) -> Result<ControlFlow<()>, InvalidParam> {
        match val.get_type() {
            types::CSS_VARIABLE => {
                exp.mark_css_variable();
                caller.mark_css_variable();
                if exp.get_remaining_count() >= 3 {
                    self.set_l(ac, &val)?;
                } else {
                    return Ok(self.stop(exp));
                }
            }
            types::CSS_NUMBER | types::CSS_PERCENTAGE => self.set_l(ac, &val)?,
            t => {
                if t == types::CSS_IDENT && self.component_ident(&val) {
                    self.set_l(ac, &val)?;
                } else if !exp.has_css_variable() {
                    return Err(colorfunc(&val, NAME));
                }
            }
        }
        Ok(ControlFlow::Continue(()))
    }

    /// The chroma channel, after the lightness.
    fn parse_chroma(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
        caller: &mut CssColor,
    ) -> Result<ControlFlow<()>, InvalidParam> {
        exp.next();
        let next = exp.get_value().cloned();
        let op = exp.get_operator();
        if (next.is_none() || op != SPACE) && !exp.has_css_variable() {
            exp.starts();
            return Err(invalid_color());
        }
        let val = need(next)?;
        match val.get_type() {
            types::CSS_VARIABLE => {
                exp.mark_css_variable();
                caller.mark_css_variable();
                if exp.get_remaining_count() >= 2 {
                    // Java sets the lightness here, not the chroma.
                    self.set_l(ac, &val)?;
                } else {
                    return Ok(self.stop(exp));
                }
            }
            types::CSS_NUMBER | types::CSS_PERCENTAGE => self.set_c(ac, &val)?,
            t => {
                if t == types::CSS_IDENT && self.component_ident(&val) {
                    self.set_c(ac, &val)?;
                } else {
                    if t == types::CSS_IDENT || t == types::CSS_SWITCH {
                        exp.precedent();
                    }
                    if !exp.has_css_variable() {
                        exp.starts();
                        return Err(colorfunc(&val, NAME));
                    }
                }
            }
        }
        Ok(ControlFlow::Continue(()))
    }

    /// The hue channel, after the chroma. Continues with its operator.
    fn parse_hue(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
        caller: &mut CssColor,
    ) -> Result<ControlFlow<(), char>, InvalidParam> {
        exp.next();
        let next = exp.get_value().cloned();
        let op = exp.get_operator();
        let Some(val) = next else {
            if !exp.has_css_variable() {
                return Err(colorfunc(&exp.to_string_from_start(), NAME));
            }
            return Ok(self.stop(exp));
        };
        match val.get_type() {
            t @ (types::CSS_VARIABLE | types::CSS_NUMBER | types::CSS_ANGLE) => {
                if t == types::CSS_VARIABLE {
                    exp.mark_css_variable();
                    caller.mark_css_variable();
                }
                self.set_h(ac, &val)?;
            }
            t => {
                if t == types::CSS_IDENT && self.component_ident(&val) {
                    self.set_h(ac, &val)?;
                } else {
                    if t == types::CSS_IDENT || t == types::CSS_SWITCH {
                        exp.precedent();
                    }
                    if !exp.has_css_variable() {
                        exp.starts();
                        return Err(colorfunc(&val, NAME));
                    }
                }
            }
        }
        Ok(ControlFlow::Continue(op))
    }

    /// The optional `/ alpha` after the hue, whose operator is `op`.
    fn parse_alpha(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
        op: char,
    ) -> Result<(), InvalidParam> {
        exp.next();
        if exp.end() {
            return Ok(());
        }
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
        let Some(val) = exp.get_value().cloned() else {
            return Err(colorfunc(&exp.to_string_from_start(), NAME));
        };
        match val.get_type() {
            types::CSS_NUMBER | types::CSS_PERCENTAGE | types::CSS_VARIABLE => {
                self.set_alpha(ac, &val)?;
            }
            t => {
                if t == types::CSS_IDENT && self.component_ident(&val) {
                    self.set_alpha(ac, &val)?;
                } else if !exp.has_css_variable() {
                    exp.starts();
                    return Err(colorfunc(&val, NAME));
                }
            }
        }
        exp.next();
        Ok(())
    }

    /// `filterC`: a negative chroma is set to `0` (Java warns
    /// `out-of-range`).
    pub fn filter_c(_ac: &ApplContext, val: &CssValue) -> Result<CssValue, InvalidParam> {
        let t = val.get_type();
        if val.get_raw_type() != types::CSS_CALC
            && (t == types::CSS_NUMBER || t == types::CSS_PERCENTAGE)
            && !val.get_checkable_value()?.is_positive()
        {
            let mut v = val.clone();
            v.get_checkable_value_mut()?.set_value(BigDecimal::zero());
            return Ok(v);
        }
        Ok(val.clone())
    }

    /// `filterH`: a negative number hue is `0`, one above 360 is `360`
    /// (Java warns `out-of-range`).
    pub fn filter_h(_ac: &ApplContext, val: &CssValue) -> Result<CssValue, InvalidParam> {
        if val.get_raw_type() == types::CSS_CALC || val.get_type() != types::CSS_NUMBER {
            return Ok(val.clone());
        }
        if !val.get_checkable_value()?.is_positive() {
            let mut n = CssNumber::new();
            n.set_int_value(0);
            return Ok(n.into());
        }
        if val.get_raw_type() == types::CSS_NUMBER {
            let deg360 = BigDecimal::from_i64(360);
            if val
                .get_number()?
                .get_big_decimal_value()
                .compare_to(&deg360)
                == Ordering::Greater
            {
                let mut n = CssNumber::new();
                n.set_value(deg360);
                return Ok(n.into());
            }
        }
        Ok(val.clone())
    }

    pub fn set_l(&mut self, ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
        self.output = None;
        self.vl = Some(Lab::filter_l(ac, val)?);
        Ok(())
    }

    pub fn set_c(&mut self, ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
        self.output = None;
        self.vc = Some(Lch::filter_c(ac, val)?);
        Ok(())
    }

    pub fn set_h(&mut self, ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
        self.output = None;
        self.vh = Some(Lch::filter_h(ac, val)?);
        Ok(())
    }

    pub fn set_alpha(&mut self, ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
        self.output = None;
        self.fa_set = true;
        self.alpha = Some(Rgba::filter_alpha(ac, val)?);
        Ok(())
    }
}

impl fmt::Display for Lch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(o) = &self.output {
            return f.write_str(o);
        }
        f.write_str(if self.ok { "oklch(" } else { "lch(" })?;
        if self.is_relative {
            write!(f, "from {} ", or_null(&self.from_value))?;
        }
        write!(
            f,
            "{} {} {}",
            or_null(&self.vl),
            or_null(&self.vc),
            or_null(&self.vh)
        )?;
        if self.fa_set {
            write!(f, " / {}", or_null(&self.alpha))?;
        }
        f.write_str(")")
    }
}

/// Java `equals` (`OKLCH` does not override it, so `lch()` and `oklch()`
/// with the same components are equal).
impl PartialEq for Lch {
    fn eq(&self, other: &Self) -> bool {
        let (Some(l), Some(c), Some(h)) = (&self.vl, &self.vc, &self.vh) else {
            return false;
        };
        let (Some(ol), Some(oc), Some(oh)) = (&other.vl, &other.vc, &other.vh) else {
            return false;
        };
        if self.is_relative && (!other.is_relative || self.from_value != other.from_value) {
            return false;
        }
        l == ol && c == oc && h == oh && self.alpha == other.alpha
    }
}
