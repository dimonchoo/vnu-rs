//! `org.w3c.css.values.color.HWB`: `hwb()`.

use std::cmp::Ordering;
use std::fmt;
use std::ops::ControlFlow;

use super::{
    Hsl, NONE, RELATIVE, Rgba, colorfunc, func_repr, invalid_color, is_ident, is_one_of, need,
    or_null, parse_origin,
};
use crate::util::{ApplContext, InvalidParam};
use crate::values::decimal::{BigDecimal, RoundingMode};
use crate::values::operator::SPACE;
use crate::values::{CssColor, CssExpression, CssPercentage, CssValue, types};

/// `HWB.colorRelativeValues`.
const RELATIVE_VALUES: &[&str] = &["h", "w", "b", "alpha"];

const NAME: &str = "HWB";

#[derive(Clone, Debug, Default)]
pub struct Hwb {
    /// Printed instead of the components (a `var()` stopped the parse).
    output: Option<String>,
    fa_set: bool,
    pub(crate) vh: Option<CssValue>,
    pub(crate) vw: Option<CssValue>,
    pub(crate) vb: Option<CssValue>,
    pub(crate) va: Option<CssValue>,
    is_relative: bool,
    from_value: Option<CssValue>,
}

impl Hwb {
    pub fn new() -> Hwb {
        Hwb::default()
    }

    /// `HWB.parseHWBColor`: the arguments of `hwb()`.
    pub fn parse_hwb_color(
        ac: &ApplContext,
        exp: &mut CssExpression,
        caller: &mut CssColor,
    ) -> Result<Hwb, InvalidParam> {
        if exp.has_css_variable() {
            caller.mark_css_variable();
        }
        let mut hwb = Hwb::new();
        let val = exp.get_value().cloned();
        let op = exp.get_operator();
        if val.is_none() || op != SPACE {
            if !exp.has_css_variable() {
                return Err(invalid_color());
            }
            hwb.output = Some(func_repr("hwb(", exp));
        }
        let mut first = need(val)?;
        if is_ident(&first, RELATIVE) {
            (hwb.from_value, first, _) = parse_origin(ac, exp, op)?;
            hwb.is_relative = true;
        }
        if hwb.parse_hue(ac, exp, caller, first)?.is_break()
            || hwb.parse_whiteness(ac, exp, caller)?.is_break()
        {
            return Ok(hwb);
        }
        let ControlFlow::Continue(op) = hwb.parse_blackness(ac, exp, caller)? else {
            return Ok(hwb);
        };
        hwb.normalize();
        if hwb.parse_alpha(ac, exp, op)?.is_break() {
            return Ok(hwb);
        }
        if !exp.end() && !exp.has_css_variable() {
            exp.starts();
            return Err(colorfunc(&exp.to_string_from_start(), NAME));
        }
        Ok(hwb)
    }

    /// `none`, or a channel keyword of a relative color.
    fn component_ident(&self, val: &CssValue) -> bool {
        is_ident(val, NONE) || (self.is_relative && is_one_of(val, RELATIVE_VALUES))
    }

    /// Keeps the arguments as written and ends the parse.
    fn stop<C>(&mut self, exp: &CssExpression) -> ControlFlow<(), C> {
        self.output = Some(func_repr("hwb(", exp));
        ControlFlow::Break(())
    }

    /// The hue channel, `val`.
    fn parse_hue(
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
                    self.set_hue(ac, &val)?;
                } else {
                    return Ok(self.stop(exp));
                }
            }
            types::CSS_ANGLE | types::CSS_NUMBER => self.set_hue(ac, &val)?,
            t => {
                if t == types::CSS_IDENT && self.component_ident(&val) {
                    self.set_hue(ac, &val)?;
                } else if !exp.has_css_variable() {
                    return Err(colorfunc(&val, NAME));
                }
            }
        }
        Ok(ControlFlow::Continue(()))
    }

    /// The whiteness channel, after the hue.
    fn parse_whiteness(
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
                    self.set_whiteness(ac, &val)?;
                } else {
                    return Ok(self.stop(exp));
                }
            }
            types::CSS_PERCENTAGE | types::CSS_NUMBER => self.set_whiteness(ac, &val)?,
            t => {
                if t == types::CSS_IDENT && self.component_ident(&val) {
                    self.set_whiteness(ac, &val)?;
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

    /// The blackness channel, after the whiteness. Continues with its
    /// operator.
    fn parse_blackness(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
        caller: &mut CssColor,
    ) -> Result<ControlFlow<(), char>, InvalidParam> {
        exp.next();
        let next = exp.get_value().cloned();
        let op = exp.get_operator();
        if (next.is_none() || (op != SPACE && exp.get_remaining_count() > 1))
            && !exp.has_css_variable()
        {
            exp.starts();
            return Err(invalid_color());
        }
        let Some(val) = next else {
            return Ok(self.stop(exp));
        };
        match val.get_type() {
            types::CSS_VARIABLE => {
                exp.mark_css_variable();
                caller.mark_css_variable();
                if exp.get_remaining_count() >= 2 {
                    self.set_blackness(ac, &val)?;
                } else {
                    return Ok(self.stop(exp));
                }
            }
            types::CSS_PERCENTAGE | types::CSS_NUMBER => self.set_blackness(ac, &val)?,
            t => {
                if t == types::CSS_IDENT && self.component_ident(&val) {
                    self.set_blackness(ac, &val)?;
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

    /// The optional `/ alpha` after the blackness, whose operator is `op`.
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
            if !exp.has_css_variable() {
                return Err(InvalidParam::new(
                    "invalid-color",
                    &[&exp.to_string_from_start()],
                ));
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

    /// `filterValue`: a whiteness or blackness percentage must be in
    /// `[0, 100]`.
    pub fn filter_value(ac: &ApplContext, val: &CssValue) -> Result<CssValue, InvalidParam> {
        if val.get_raw_type() != types::CSS_CALC && val.get_type() == types::CSS_PERCENTAGE {
            val.get_checkable_value()?.check_positiveness(ac, "RGB")?;
            if val.get_raw_type() == types::CSS_PERCENTAGE
                && val.get_percentage()?.float_value() > 100.0
            {
                return Err(InvalidParam::new("range", &[&val.to_string()]));
            }
        }
        Ok(val.clone())
    }

    pub fn set_hue(&mut self, ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
        self.output = None;
        self.vh = Some(Hsl::filter_hue(ac, val)?);
        Ok(())
    }

    pub fn set_whiteness(&mut self, ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
        self.output = None;
        self.vw = Some(Hwb::filter_value(ac, val)?);
        Ok(())
    }

    pub fn set_blackness(&mut self, ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
        self.output = None;
        self.vb = Some(Hwb::filter_value(ac, val)?);
        Ok(())
    }

    pub fn set_alpha(&mut self, ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
        self.output = None;
        self.fa_set = true;
        self.va = Some(Rgba::filter_alpha(ac, val)?);
        Ok(())
    }

    /// `normalize`: when whiteness and blackness are percentages adding up
    /// to more than 100%, scales both so that they add up to 100%.
    pub fn normalize(&mut self) {
        let (Some(CssValue::Percentage(pw)), Some(CssValue::Percentage(pb))) = (&self.vw, &self.vb)
        else {
            return;
        };
        let s100 = BigDecimal::from_i64(100);
        let s = pw.get_value().add(pb.get_value());
        if s.compare_to(&s100) == Ordering::Greater {
            let scale = |v: &BigDecimal| {
                v.multiply(&s100)
                    .divide_scale(&s, 3, RoundingMode::HalfUp)
                    .strip_trailing_zeros()
            };
            let w = CssPercentage::with_big_decimal(scale(pw.get_value()));
            let b = CssPercentage::with_big_decimal(scale(pb.get_value()));
            self.vw = Some(w.into());
            self.vb = Some(b.into());
        }
    }
}

impl fmt::Display for Hwb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(o) = &self.output {
            return f.write_str(o);
        }
        let mut n = self.clone();
        n.normalize();
        f.write_str("hwb(")?;
        if n.is_relative {
            write!(f, "from {} ", or_null(&n.from_value))?;
        }
        write!(
            f,
            "{} {} {}",
            or_null(&n.vh),
            or_null(&n.vw),
            or_null(&n.vb)
        )?;
        if n.fa_set {
            write!(f, " / {}", or_null(&n.va))?;
        }
        f.write_str(")")
    }
}

/// Java `equals`: the components set and equal, the alpha, and for a
/// relative color the origin.
impl PartialEq for Hwb {
    fn eq(&self, other: &Self) -> bool {
        let (Some(h), Some(w), Some(b)) = (&self.vh, &self.vw, &self.vb) else {
            return false;
        };
        let (Some(oh), Some(ow), Some(ob)) = (&other.vh, &other.vw, &other.vb) else {
            return false;
        };
        if self.is_relative && (!other.is_relative || self.from_value != other.from_value) {
            return false;
        }
        h == oh && w == ow && b == ob && self.va == other.va
    }
}
