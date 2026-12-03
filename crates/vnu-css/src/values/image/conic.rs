//! `conic-gradient()` and `repeating-conic-gradient()`.

use super::position::check_syntax;
use super::*;

impl CssImage {
    pub fn set_conic_gradient(
        &mut self,
        exp: &mut CssExpression,
        ac: &mut ApplContext,
    ) -> Result<(), InvalidParam> {
        self.name = "conic-gradient".to_string();
        self.parse_conic_gradient(exp, ac)
    }

    pub fn set_repeating_conic_gradient(
        &mut self,
        exp: &mut CssExpression,
        ac: &mut ApplContext,
    ) -> Result<(), InvalidParam> {
        self.name = "repeating-conic-gradient".to_string();
        self.parse_conic_gradient(exp, ac)
    }

    /// `_setConicGradient`.
    fn parse_conic_gradient(
        &mut self,
        exp: &mut CssExpression,
        ac: &mut ApplContext,
    ) -> Result<(), InvalidParam> {
        let mut v: Vec<CssValue> = Vec::new();
        let mut op = exp.get_operator();
        if exp.has_css_variable() {
            self.mark_css_variable();
        }
        while op != COMMA {
            let val = need_val(exp.get_value().cloned())?;
            op = exp.get_operator();
            if is_ident(&val, "from") {
                if exp.get_remaining_count() < 1 {
                    return Err(InvalidParam::new("few-value", &[&self.name]));
                }
                if !v.is_empty() {
                    return Err(value_error(&val, &self.name));
                }
                if op != SPACE {
                    return Err(operator_error(op));
                }
                exp.next();
                let next_val = need(exp.get_value().cloned())?;
                op = exp.get_operator();
                match next_val.get_type() {
                    types::CSS_NUMBER | types::CSS_ANGLE => {
                        if next_val.get_type() == types::CSS_NUMBER {
                            next_val
                                .get_checkable_value()?
                                .check_equals_zero(ac, &self.name)?;
                        }
                        v.push(CssValueList::with_values(vec![val, next_val]).into());
                        exp.next();
                    }
                    _ => return Err(value_error(&next_val, &self.name)),
                }
            } else if is_ident(&val, "at") {
                if exp.get_remaining_count() < 1 {
                    return Err(InvalidParam::new("few-value", &[&self.name]));
                }
                let mut nex = CssExpression::new();
                while !exp.end() && exp.get_operator() != COMMA {
                    exp.next();
                    if let Some(x) = exp.get_value() {
                        nex.add_value(x.clone());
                    }
                    op = exp.get_operator();
                }
                let pos = check_syntax(ac, &mut nex, &self.name)?;
                v.push(CssValueList::with_values(vec![val, pos]).into());
                exp.next();
            } else {
                op = COMMA;
            }
        }
        let stops = self.parse_color_stops(exp, ac, false)?;
        if stops.len() < 2 && !self.has_css_variable() {
            return Err(InvalidParam::new("few-value", &[&self.name]));
        }
        v.extend(stops);
        self.value = Some(CssLayerList::with_values(v).into());
        Ok(())
    }
}
