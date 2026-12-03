//! `radial-gradient()` and `repeating-radial-gradient()`.

use super::position::check_syntax;
use super::*;

impl CssImage {
    pub fn set_radial_gradient(
        &mut self,
        exp: &mut CssExpression,
        ac: &mut ApplContext,
    ) -> Result<(), InvalidParam> {
        self.name = "radial-gradient".to_string();
        self.parse_radial_gradient(exp, ac)
    }

    pub fn set_repeating_radial_gradient(
        &mut self,
        exp: &mut CssExpression,
        ac: &mut ApplContext,
    ) -> Result<(), InvalidParam> {
        self.name = "repeating-radial-gradient".to_string();
        self.parse_radial_gradient(exp, ac)
    }

    /// `_setRadialGradient`.
    fn parse_radial_gradient(
        &mut self,
        exp: &mut CssExpression,
        ac: &mut ApplContext,
    ) -> Result<(), InvalidParam> {
        let mut v = Vec::new();
        let val = need_val(exp.get_value().cloned())?;
        if exp.has_css_variable() {
            self.mark_css_variable();
        }
        let parse_prolog = match val.get_type() {
            types::CSS_NUMBER => {
                val.get_length()?;
                true
            }
            types::CSS_LENGTH | types::CSS_PERCENTAGE => true,
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                *id == CssIdent::get_ident("at")
                    || Self::get_shape(id).is_some()
                    || Self::get_extent_ident(id).is_some()
            }
            _ => false,
        };
        if parse_prolog {
            let mut newexp = CssExpression::new();
            let mut done = false;
            while !done && !exp.end() {
                let val = need_val(exp.get_value().cloned())?;
                let op = exp.get_operator();
                newexp.add_value(val);
                done = op == COMMA;
                exp.next();
            }
            v.push(self.parse_radial_prolog(&mut newexp, ac)?);
        }
        let stops = self.parse_color_stops(exp, ac, true)?;
        if stops.len() < 2 && !self.has_css_variable() {
            return Err(InvalidParam::new("few-value", &[&self.name]));
        }
        v.extend(stops);
        self.value = Some(CssLayerList::with_values(v).into());
        Ok(())
    }

    /// `parseRadialProlog`: shape, extent and `at <position>`.
    fn parse_radial_prolog(
        &self,
        expression: &mut CssExpression,
        ac: &mut ApplContext,
    ) -> Result<CssValue, InvalidParam> {
        let name = self.name.as_str();
        let mut shape: Option<&'static str> = None;
        let mut extend: Option<CssValue> = None;
        let mut extend2: Option<CssValue> = None;
        let mut at_position: Option<CssValue> = None;
        let mut shape_in_middle = false;
        while !expression.end() {
            let val = need_val(expression.get_value().cloned())?;
            match val.get_type() {
                types::CSS_PERCENTAGE | types::CSS_NUMBER | types::CSS_LENGTH => {
                    if shape_in_middle {
                        return Err(value_error(&val, name));
                    }
                    let positive = if val.get_type() == types::CSS_PERCENTAGE {
                        val.get_percentage()?.is_positive()
                    } else {
                        val.get_length()?.is_positive()
                    };
                    if !positive {
                        return Err(InvalidParam::new(
                            "negative-value",
                            &[&val.to_string(), name],
                        ));
                    }
                    if let Some(e) = &extend {
                        if val.get_type() != types::CSS_PERCENTAGE
                            && e.get_type() == types::CSS_IDENT
                        {
                            return Err(value_error(&val, name));
                        }
                        if extend2.is_some() {
                            return Err(value_error(&val, name));
                        }
                        extend2 = Some(val);
                    } else {
                        extend = Some(val);
                    }
                }
                types::CSS_IDENT => {
                    let id = val.get_ident()?.clone();
                    if id == CssIdent::get_ident("at") {
                        let mut exp = CssExpression::new();
                        expression.next();
                        while !expression.end() {
                            exp.add_value(need(expression.get_value().cloned())?);
                            expression.next();
                        }
                        at_position = Some(check_syntax(ac, &mut exp, name)?);
                    } else if let Some(s) = shape.is_none().then(|| Self::get_shape(&id)).flatten()
                    {
                        shape = Some(s);
                        shape_in_middle =
                            expression.get_count() != expression.get_remaining_count();
                    } else if let Some(e) = extend
                        .is_none()
                        .then(|| Self::get_extent_ident(&id))
                        .flatten()
                    {
                        if shape_in_middle {
                            return Err(value_error(&val, name));
                        }
                        extend = Some(ident(e));
                    } else {
                        return Err(value_error(&val, name));
                    }
                }
                _ => return Err(value_error(&val, name)),
            }
            expression.next();
        }
        let ext_type = extend.as_ref().map(CssValue::get_type);
        let bad = match shape {
            Some("circle") => extend2.is_some() || ext_type == Some(types::CSS_PERCENTAGE),
            Some(_) => extend2.is_none() && ext_type.is_some_and(|t| t != types::CSS_IDENT),
            None => extend2.is_none() && ext_type == Some(types::CSS_PERCENTAGE),
        };
        if bad {
            return Err(value_error(&expression.to_string_from_start(), name));
        }
        let mut v = Vec::new();
        if let Some(s) = shape {
            v.push(ident(s));
        }
        if let Some(e) = extend {
            v.push(e);
            if let Some(e2) = extend2 {
                v.push(e2);
            }
        }
        if let Some(p) = at_position {
            v.push(ident("at"));
            v.push(p);
        }
        Ok(if v.len() == 1 {
            v.remove(0)
        } else {
            CssValueList::with_values(v).into()
        })
    }
}
