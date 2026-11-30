//! `org.w3c.css.values.color.LAB` and `OKLAB`: `lab()` and `oklab()`.

use std::fmt;
use std::ops::ControlFlow;

use super::{
    NONE, RELATIVE, Rgba, colorfunc, func_repr, invalid_color, is_ident, is_one_of, need, or_null,
    parse_origin,
};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssColor, CssExpression, CssNumber, CssValue, types};

/// `LAB.colorRelativeValues`.
const RELATIVE_VALUES: &[&str] = &["l", "a", "b", "alpha"];

const NAME: &str = "Lab";

/// `LAB`, or `OKLAB` when `ok` is set (Java's subclass only changes the
/// printed function name).
#[derive(Clone, Debug, Default)]
pub struct Lab {
    /// Printed instead of the components (a `var()` stopped the parse).
    output: Option<String>,
    pub(crate) vl: Option<CssValue>,
    pub(crate) va: Option<CssValue>,
    pub(crate) vb: Option<CssValue>,
    pub(crate) alpha: Option<CssValue>,
    fa_set: bool,
    is_relative: bool,
    from_value: Option<CssValue>,
    ok: bool,
}

impl Lab {
    pub fn new() -> Lab {
        Lab::default()
    }

    pub fn is_ok(&self) -> bool {
        self.ok
    }

    /// `filterL`: a negative lightness percentage is `0` (Java warns
    /// `out-of-range`).
    pub fn filter_l(_ac: &ApplContext, val: &CssValue) -> Result<CssValue, InvalidParam> {
        if val.get_raw_type() != types::CSS_CALC
            && val.get_type() == types::CSS_PERCENTAGE
            && !val.get_checkable_value()?.is_positive()
        {
            let mut n = CssNumber::new();
            n.set_int_value(0);
            return Ok(n.into());
        }
        Ok(val.clone())
    }

    /// `OKLAB.parseOKLABColor`. Java copies the components into a new
    /// `OKLAB` but not the representation kept for `var()`.
    pub fn parse_oklab_color(
        ac: &ApplContext,
        exp: &mut CssExpression,
        caller: &mut CssColor,
    ) -> Result<Lab, InvalidParam> {
        let mut lab = Lab::parse_lab_color(ac, exp, caller)?;
        lab.output = None;
        lab.ok = true;
        Ok(lab)
    }

    /// `LAB.parseLABColor`: the arguments of `lab()`.
    pub fn parse_lab_color(
        ac: &ApplContext,
        exp: &mut CssExpression,
        caller: &mut CssColor,
    ) -> Result<Lab, InvalidParam> {
        if exp.has_css_variable() {
            caller.mark_css_variable();
        }
        let mut lab = Lab::new();
        let val = exp.get_value().cloned();
        let op = exp.get_operator();
        if val.is_none() || op != SPACE {
            if !exp.has_css_variable() {
                return Err(colorfunc(exp, NAME));
            }
            lab.output = Some(func_repr("lab(", exp));
            return Ok(lab);
        }
        let mut first = need(val)?;
        if is_ident(&first, RELATIVE) {
            (lab.from_value, first, _) = parse_origin(ac, exp, op)?;
            lab.is_relative = true;
        }
        if lab.parse_lightness(ac, exp, caller, first)?.is_break()
            || lab.parse_a_channel(exp, caller)?.is_break()
        {
            return Ok(lab);
        }
        let ControlFlow::Continue(op) = lab.parse_b_channel(exp, caller)? else {
            return Ok(lab);
        };
        if lab.parse_alpha(ac, exp, op)?.is_break() {
            return Ok(lab);
        }
        if !exp.end() {
            exp.starts();
            if !exp.has_css_variable() {
                return Err(colorfunc(&exp.to_string_from_start(), NAME));
            }
        }
        Ok(lab)
    }

    /// `none`, or a channel keyword of a relative color.
    fn component_ident(&self, val: &CssValue) -> bool {
        is_ident(val, NONE) || (self.is_relative && is_one_of(val, RELATIVE_VALUES))
    }

    /// Keeps the arguments as written and ends the parse.
    fn stop<C>(&mut self, exp: &CssExpression) -> ControlFlow<(), C> {
        self.output = Some(func_repr("lab(", exp));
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

    /// The `a` channel, after the lightness.
    fn parse_a_channel(
        &mut self,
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
                    self.set_a(&val);
                } else {
                    return Ok(self.stop(exp));
                }
            }
            types::CSS_NUMBER => self.set_a(&val),
            t => {
                if t == types::CSS_IDENT && self.component_ident(&val) {
                    self.set_a(&val);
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

    /// The `b` channel, after `a`. Continues with its operator.
    fn parse_b_channel(
        &mut self,
        exp: &mut CssExpression,
        caller: &mut CssColor,
    ) -> Result<ControlFlow<(), char>, InvalidParam> {
        exp.next();
        let next = exp.get_value().cloned();
        let op = exp.get_operator();
        let Some(val) = next else {
            if !exp.has_css_variable() {
                exp.starts();
                return Err(colorfunc(exp, NAME));
            }
            return Ok(self.stop(exp));
        };
        match val.get_type() {
            types::CSS_VARIABLE => {
                exp.mark_css_variable();
                caller.mark_css_variable();
                if exp.get_remaining_count() >= 1 {
                    // Java sets `a` here, not `b`.
                    self.set_a(&val);
                } else {
                    return Ok(self.stop(exp));
                }
            }
            types::CSS_NUMBER => self.set_b(&val),
            t => {
                if t == types::CSS_IDENT && self.component_ident(&val) {
                    self.set_b(&val);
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

    /// The optional `/ alpha` after the `b` channel, whose operator is `op`.
    fn parse_alpha(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
        op: char,
    ) -> Result<ControlFlow<()>, InvalidParam> {
        exp.next();
        if exp.end() {
            return Ok(ControlFlow::Continue(()));
        }
        if op != SPACE && !exp.has_css_variable() {
            return Err(colorfunc(&op, NAME));
        }
        let sep = need(exp.get_value().cloned())?;
        let op = exp.get_operator();
        if sep.get_type() != types::CSS_SWITCH && !exp.has_css_variable() {
            return Err(colorfunc(&sep, NAME));
        }
        if op != SPACE && !exp.has_css_variable() {
            return Err(colorfunc(&sep, NAME));
        }
        exp.next();
        let Some(val) = exp.get_value().cloned() else {
            if !exp.has_css_variable() {
                return Err(colorfunc(&exp.to_string_from_start(), NAME));
            }
            return Ok(self.stop(exp));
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
        Ok(ControlFlow::Continue(()))
    }

    pub fn set_l(&mut self, ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
        self.output = None;
        self.vl = Some(Lab::filter_l(ac, val)?);
        Ok(())
    }

    pub fn set_a(&mut self, val: &CssValue) {
        self.output = None;
        self.va = Some(val.clone());
    }

    pub fn set_b(&mut self, val: &CssValue) {
        self.output = None;
        self.vb = Some(val.clone());
    }

    pub fn set_alpha(&mut self, ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
        self.output = None;
        self.fa_set = true;
        self.alpha = Some(Rgba::filter_alpha(ac, val)?);
        Ok(())
    }
}

impl fmt::Display for Lab {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(o) = &self.output {
            return f.write_str(o);
        }
        f.write_str(if self.ok { "oklab(" } else { "lab(" })?;
        if self.is_relative {
            write!(f, "from {} ", or_null(&self.from_value))?;
        }
        write!(
            f,
            "{} {} {}",
            or_null(&self.vl),
            or_null(&self.va),
            or_null(&self.vb)
        )?;
        if self.fa_set {
            write!(f, " / {}", or_null(&self.alpha))?;
        }
        f.write_str(")")
    }
}

/// Java `equals` (`OKLAB` does not override it, so `lab()` and `oklab()`
/// with the same components are equal).
impl PartialEq for Lab {
    fn eq(&self, other: &Self) -> bool {
        let (Some(l), Some(a), Some(b)) = (&self.vl, &self.va, &self.vb) else {
            return false;
        };
        let (Some(ol), Some(oa), Some(ob)) = (&other.vl, &other.va, &other.vb) else {
            return false;
        };
        if self.is_relative && (!other.is_relative || self.from_value != other.from_value) {
            return false;
        }
        l == ol && a == oa && b == ob && self.alpha == other.alpha
    }
}
