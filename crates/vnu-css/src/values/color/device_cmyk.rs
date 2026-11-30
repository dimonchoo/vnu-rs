//! `org.w3c.css.values.color.DeviceCMYK`: `device-cmyk()`.

use std::fmt;

use super::{NONE, Rgba, colorfunc, invalid_color, is_ident, need, or_null};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::{COMMA, SPACE};
use crate::values::{CssColor, CssExpression, CssValue, types};

const NAME: &str = "device-cmyk";

#[derive(Clone, Debug)]
pub struct DeviceCmyk {
    pub(crate) vc: Option<CssValue>,
    pub(crate) vy: Option<CssValue>,
    pub(crate) vm: Option<CssValue>,
    pub(crate) vk: Option<CssValue>,
    pub(crate) alpha: Option<CssValue>,
    fa_set: bool,
    is_modern: bool,
}

impl Default for DeviceCmyk {
    fn default() -> Self {
        DeviceCmyk::new()
    }
}

/// Which component a value goes to.
#[derive(Clone, Copy)]
enum Part {
    C,
    M,
    Y,
    K,
}

impl DeviceCmyk {
    pub fn new() -> DeviceCmyk {
        DeviceCmyk {
            vc: None,
            vy: None,
            vm: None,
            vk: None,
            alpha: None,
            fa_set: false,
            is_modern: true,
        }
    }

    /// `DeviceCMYK.parseDeviceCMYK`: the arguments of `device-cmyk()`, in
    /// modern (space) or legacy (comma) syntax.
    pub fn parse_device_cmyk(
        ac: &ApplContext,
        exp: &mut CssExpression,
        caller: &mut CssColor,
    ) -> Result<DeviceCmyk, InvalidParam> {
        let mut cmyk = DeviceCmyk::new();
        let val = exp.get_value().cloned();
        let mut op = exp.get_operator();
        if op == SPACE {
            cmyk.is_modern = true;
        } else if op == COMMA {
            cmyk.is_modern = false;
        } else if !exp.has_css_variable() {
            return Err(invalid_color());
        }
        if exp.has_css_variable() {
            caller.mark_css_variable();
        }
        if val.is_none() && !exp.has_css_variable() {
            return Err(invalid_color());
        }
        let val = need(val)?;
        cmyk.set_part(ac, exp, Part::C, &val, false)?;
        for part in [Part::M, Part::Y] {
            exp.next();
            let next = exp.get_value().cloned();
            op = exp.get_operator();
            let bad_op = (op != SPACE && cmyk.is_modern) || (op != COMMA && !cmyk.is_modern);
            if next.is_none() || (bad_op && !exp.has_css_variable()) {
                exp.starts();
                return Err(match part {
                    Part::M => invalid_color(),
                    _ => colorfunc(&exp.to_string_from_start(), NAME),
                });
            }
            cmyk.set_part(ac, exp, part, &need(next)?, true)?;
        }
        exp.next();
        let next = exp.get_value().cloned();
        op = exp.get_operator();
        if next.is_none() && !exp.has_css_variable() {
            return Err(colorfunc(&exp.to_string_from_start(), NAME));
        }
        cmyk.set_part(ac, exp, Part::K, &need(next)?, true)?;
        // Alpha.
        exp.next();
        if !exp.end() {
            if (op != SPACE || !cmyk.is_modern) && !exp.has_css_variable() {
                exp.starts();
                return Err(colorfunc(&exp.to_string_from_start(), NAME));
            }
            let sep = need(exp.get_value().cloned())?;
            op = exp.get_operator();
            if sep.get_type() != types::CSS_SWITCH && !exp.has_css_variable() {
                return Err(InvalidParam::new("invalid-color", &[&sep.to_string()]));
            }
            if op != SPACE && !exp.has_css_variable() {
                return Err(invalid_color());
            }
            exp.next();
            let next = exp.get_value().cloned();
            if next.is_none() && !exp.has_css_variable() {
                return Err(InvalidParam::new(
                    "invalid-color",
                    &[&exp.to_string_from_start()],
                ));
            }
            let val = need(next)?;
            match val.get_type() {
                types::CSS_NUMBER | types::CSS_PERCENTAGE | types::CSS_VARIABLE => {
                    cmyk.set_alpha(ac, &val)?;
                }
                t => {
                    if t == types::CSS_IDENT && is_ident(&val, NONE) {
                        cmyk.set_alpha(ac, &val)?;
                    } else if !exp.has_css_variable() {
                        exp.starts();
                        return Err(colorfunc(&val, NAME));
                    }
                }
            }
            exp.next();
        }
        if !exp.end() && !exp.has_css_variable() {
            exp.starts();
            return Err(colorfunc(&exp.to_string_from_start(), NAME));
        }
        Ok(cmyk)
    }

    /// One component: a number, a percentage, a `var()`, or `none` in
    /// modern syntax. `rewind` is false only for the first one, whose
    /// error Java throws without `exp.starts()`.
    fn set_part(
        &mut self,
        ac: &ApplContext,
        exp: &mut CssExpression,
        part: Part,
        val: &CssValue,
        rewind: bool,
    ) -> Result<(), InvalidParam> {
        let t = val.get_type();
        let ok = matches!(
            t,
            types::CSS_NUMBER | types::CSS_PERCENTAGE | types::CSS_VARIABLE
        ) || (t == types::CSS_IDENT && self.is_modern && is_ident(val, NONE));
        if !ok {
            if exp.has_css_variable() {
                return Ok(());
            }
            if rewind {
                exp.starts();
            }
            return Err(colorfunc(val, NAME));
        }
        let v = Some(Rgba::filter_alpha(ac, val)?);
        match part {
            Part::C => self.vc = v,
            Part::M => self.vm = v,
            Part::Y => self.vy = v,
            Part::K => self.vk = v,
        }
        Ok(())
    }

    pub fn set_c(&mut self, ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
        self.vc = Some(Rgba::filter_alpha(ac, val)?);
        Ok(())
    }

    pub fn set_m(&mut self, ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
        self.vm = Some(Rgba::filter_alpha(ac, val)?);
        Ok(())
    }

    pub fn set_y(&mut self, ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
        self.vy = Some(Rgba::filter_alpha(ac, val)?);
        Ok(())
    }

    pub fn set_k(&mut self, ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
        self.vk = Some(Rgba::filter_alpha(ac, val)?);
        Ok(())
    }

    pub fn set_alpha(&mut self, ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
        self.fa_set = true;
        self.alpha = Some(Rgba::filter_alpha(ac, val)?);
        Ok(())
    }
}

/// The legacy (comma) form drops the alpha.
impl fmt::Display for DeviceCmyk {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (c, m, y, k) = (
            or_null(&self.vc),
            or_null(&self.vm),
            or_null(&self.vy),
            or_null(&self.vk),
        );
        if self.is_modern {
            write!(f, "device-cmyk({c} {m} {y} {k}")?;
            if self.fa_set {
                write!(f, " / {}", or_null(&self.alpha))?;
            }
        } else {
            write!(f, "device-cmyk({c}, {m}, {y}, {k}")?;
        }
        f.write_str(")")
    }
}

/// Java `equals` (where Java throws on a missing component, two missing
/// ones are equal here).
impl PartialEq for DeviceCmyk {
    fn eq(&self, other: &Self) -> bool {
        self.vc == other.vc
            && self.vm == other.vm
            && self.vy == other.vy
            && self.vk == other.vk
            && self.alpha == other.alpha
    }
}
