//! `linear-gradient()` and `repeating-linear-gradient()`.

use super::*;

impl CssImage {
    pub fn set_linear_gradient(
        &mut self,
        exp: &mut CssExpression,
        ac: &mut ApplContext,
    ) -> Result<(), InvalidParam> {
        self.name = "linear-gradient".to_string();
        self.parse_linear_gradient(exp, ac)
    }

    pub fn set_repeating_linear_gradient(
        &mut self,
        exp: &mut CssExpression,
        ac: &mut ApplContext,
    ) -> Result<(), InvalidParam> {
        self.name = "repeating-linear-gradient".to_string();
        self.parse_linear_gradient(exp, ac)
    }

    /// `_setLinearGradient`.
    fn parse_linear_gradient(
        &mut self,
        exp: &mut CssExpression,
        ac: &mut ApplContext,
    ) -> Result<(), InvalidParam> {
        let mut v = Vec::new();
        let mut val = need_val(exp.get_value().cloned())?;
        let mut op = exp.get_operator();
        if exp.has_css_variable() {
            self.mark_css_variable();
        }
        let var = self.has_css_variable();
        match val.get_type() {
            types::CSS_NUMBER | types::CSS_ANGLE => {
                if val.get_type() == types::CSS_NUMBER {
                    val.get_angle()?;
                }
                v.push(val.clone());
                if op != COMMA && !var {
                    exp.starts();
                    return Err(operator_error(op));
                }
                exp.next();
            }
            types::CSS_IDENT => {
                let id = val.get_ident()?.clone();
                'to: {
                    if id != CssIdent::get_ident("to") {
                        break 'to;
                    }
                    let mut vl = CssValueList::new();
                    vl.add(ident("to"));
                    if op != SPACE && !var {
                        exp.starts();
                        return Err(operator_error(op));
                    }
                    exp.next();
                    if exp.end() {
                        if !var {
                            return Err(InvalidParam::new("few-value", &[&self.name]));
                        }
                        break 'to;
                    }
                    val = need_val(exp.get_value().cloned())?;
                    op = exp.get_operator();
                    if val.get_type() != types::CSS_IDENT && !var {
                        return Err(value_error(&val, &self.name));
                    }
                    let v1 = Self::get_linear_gradient_ident(val.get_ident()?);
                    if v1.is_none() && !var {
                        return Err(value_error(&val, &self.name));
                    }
                    // Java's `isVerticalIdent(null)` throws.
                    let v1 = v1.ok_or_else(null_pointer)?;
                    vl.add(if val.get_raw_type() == types::CSS_IDENT {
                        ident(v1)
                    } else {
                        val.clone()
                    });
                    let is_v1_vertical = matches!(v1, "top" | "bottom");
                    exp.next();
                    if exp.end() {
                        // Java inverts this test; kept.
                        if var {
                            return Err(InvalidParam::new("few-value", &[&self.name]));
                        }
                        break 'to;
                    }
                    if op == SPACE {
                        val = need_val(exp.get_value().cloned())?;
                        op = exp.get_operator();
                        if val.get_type() != types::CSS_IDENT && !var {
                            return Err(value_error(&val, &self.name));
                        }
                        let v2 = Self::get_linear_gradient_ident(val.get_ident()?);
                        if v2.is_none() && !var {
                            return Err(value_error(&val, &self.name));
                        }
                        let v2 = v2.ok_or_else(null_pointer)?;
                        let is_v2_vertical = matches!(v2, "top" | "bottom");
                        if is_v1_vertical == is_v2_vertical && !var {
                            return Err(value_error(&val, &self.name));
                        }
                        vl.add(if val.get_raw_type() == types::CSS_IDENT {
                            ident(v2)
                        } else {
                            val.clone()
                        });
                        exp.next();
                    }
                    v.push(vl.into());
                    if op != COMMA && !var {
                        exp.starts();
                        return Err(operator_error(op));
                    }
                }
                if Self::get_linear_gradient_ident(&id).is_some() && !var {
                    return Err(InvalidParam::new(
                        "linear-gradient-missing-to",
                        &[&format!("to {id}"), &id.to_string()],
                    ));
                }
            }
            _ => {}
        }
        let stops = self.parse_color_stops(exp, ac, true)?;
        if stops.len() < 2 && !self.has_css_variable() {
            return Err(InvalidParam::new("few-value", &[&self.name]));
        }
        v.extend(stops);
        self.value = Some(CssLayerList::with_values(v).into());
        Ok(())
    }
}
