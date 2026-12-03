//! The `function` production of `CssParser.jj` and the `setValue` helper for
//! a function value (`add_func_value`).

use super::declaration_values::is_term_start;
use super::{PErr, PResult, Parser};
use crate::lexer::kind;
use crate::util::InvalidParam;
use crate::values::{
    CssCheckableValue, CssColor, CssExpression, CssFunction, CssImage, CssValue, operator, types,
};

impl Parser {
    /// `setValue(func, expr, operator, null, token)`: a function value.
    pub(super) fn add_func_value(
        &mut self,
        exp: &mut CssExpression,
        v: CssValue,
        token: u16,
    ) -> PResult<()> {
        match token {
            kind::FUNCTION => match &v {
                CssValue::Function(f) if v.get_type() == types::CSS_FUNCTION => {
                    let params = f.get_parameters();
                    if params.has_vendor_extensions() {
                        exp.mark_vendor_extension();
                    }
                    if params.has_css_variable() {
                        exp.mark_css_variable();
                    }
                    if params.has_css_hack() {
                        exp.mark_css_hack();
                    }
                }
                CssValue::Image(im) if v.get_type() == types::CSS_IMAGE => {
                    if im.has_css_variable() {
                        exp.mark_css_variable();
                    }
                }
                CssValue::Color(co) if v.get_type() == types::CSS_COLOR => {
                    if co.has_css_variable() {
                        exp.mark_css_variable();
                    }
                }
                _ => {}
            },
            kind::FUNCTIONVAR => {
                if v.get_type() == types::CSS_VARIABLE {
                    exp.mark_css_variable();
                }
            }
            kind::FUNCTIONENV => {
                if v.get_type() == types::CSS_ENV {
                    exp.mark_css_variable();
                }
            }
            kind::FUNCTIONANCHOR => match &v {
                CssValue::Anchor(a) => {
                    if a.has_css_variable() {
                        exp.mark_css_variable();
                    }
                }
                // `(CssAnchor) v`: a `ClassCastException`.
                _ => return Err(PErr::Runtime(None)),
            },
            kind::FUNCTIONCALC => match &v {
                CssValue::Calc(c) => {
                    if c.has_css_variable() {
                        exp.mark_css_variable();
                    }
                }
                // `(CssCalc) v`: a `ClassCastException`.
                _ => return Err(PErr::Runtime(None)),
            },
            _ => {}
        }
        exp.add_value(v);
        Ok(())
    }

    /// `function()`.
    pub(super) fn function(&mut self) -> PResult<CssValue> {
        let n = self.consume(kind::FUNCTION)?;
        self.s_star()?;
        let image = self.image(n).to_string();
        let name = image.strip_suffix('(').unwrap_or(&image).to_string();
        if !self.jj2(2, Parser::jj_3_34)? {
            // `alpha(opacity=50)`.
            let p = self.ident()?;
            self.consume(kind::EQ)?;
            let q = self.consume(kind::NUMBER)?;
            self.consume(kind::RPAREN)?;
            let mut exp = CssExpression::new();
            self.set_value_token(&mut exp, ' ', p, kind::IDENT)?;
            exp.set_operator(operator::EQUAL);
            self.set_value_token(&mut exp, ' ', q, kind::NUMBER)?;
            exp.mark_vendor_extension();
            return Ok(CssFunction::with_name(&name, exp).into());
        }
        let mut exp = CssExpression::new();
        if is_term_start(self.ntk()?) {
            exp = self.expr()?;
        }
        self.consume(kind::RPAREN)?;
        let funcname = image.to_lowercase();
        let mut color = CssColor::new();
        let ac = &self.ac;
        let color_set = match funcname.as_str() {
            "rgb(" => Some(color.set_rgb_color(ac, &mut exp)),
            "rgba(" => Some(color.set_rgba_color(ac, &mut exp)),
            "hsl(" => Some(color.set_hsl_color(ac, &mut exp)),
            "hsla(" => Some(color.set_hsla_color(ac, &mut exp)),
            "hwb(" => Some(color.set_hwb_color(ac, &mut exp)),
            "lab(" => Some(color.set_lab_color(ac, &mut exp)),
            "lch(" => Some(color.set_lch_color(ac, &mut exp)),
            "oklab(" => Some(color.set_oklab_color(ac, &mut exp)),
            "oklch(" => Some(color.set_oklch_color(ac, &mut exp)),
            "device-cmyk(" => Some(color.set_device_cmyk_color(ac, &mut exp)),
            "light-dark(" => Some(color.set_light_dark(ac, &mut exp)),
            "color-mix(" => Some(color.set_color_mix(ac, &mut exp)),
            _ => None,
        };
        if let Some(r) = color_set {
            r?;
            return Ok(color.into());
        }
        let mut img = CssImage::new();
        let ac = &mut self.ac;
        let img_set = match funcname.as_str() {
            "image(" => Some(img.set_image_list(&mut exp, ac)),
            "linear-gradient(" => Some(img.set_linear_gradient(&mut exp, ac)),
            "repeating-linear-gradient(" => Some(img.set_repeating_linear_gradient(&mut exp, ac)),
            "radial-gradient(" => Some(img.set_radial_gradient(&mut exp, ac)),
            "repeating-radial-gradient(" => Some(img.set_repeating_radial_gradient(&mut exp, ac)),
            "conic-gradient(" => Some(img.set_conic_gradient(&mut exp, ac)),
            "repeating-conic-gradient(" => Some(img.set_repeating_conic_gradient(&mut exp, ac)),
            _ => None,
        };
        if let Some(r) = img_set {
            r?;
            return Ok(img.into());
        }
        if funcname == "atsc-rgba(" {
            // `getAtRule().toString()`: a `NullPointerException` without one.
            let Some(at_rule) = self.at_rule.as_ref().map(|r| r.to_string()) else {
                return Err(PErr::Runtime(None));
            };
            if at_rule == "@media atsc-tv" {
                color.set_atsc_rgba_color(&self.ac, &mut exp)?;
                return Ok(color.into());
            }
            self.add_error(PErr::Invalid(InvalidParam::new("onlyATSC", &[""])));
            // `return null`: the caller's `setValue` throws.
            return Err(PErr::Runtime(None));
        }
        if funcname.starts_with('-') {
            exp.mark_vendor_extension();
        }
        Ok(CssFunction::with_name(&name, exp).into())
    }
}
