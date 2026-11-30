//! The type rules of each math function: `computeResultingType` and the
//! per-function checks it dispatches to.

use super::*;

/// `valueHasVar`: unlike `CssCalc`'s, it only looks at checkable values.
fn value_has_var(v: &CssValue) -> bool {
    v.is_checkable_value() && v.get_checkable_value().is_ok_and(|c| c.has_css_variable())
}

/// The types `atan2()` and `round()` accept.
fn is_length_like(t: i32) -> bool {
    matches!(
        t,
        types::CSS_PERCENTAGE | types::CSS_LENGTH | types::CSS_NUMBER
    )
}

impl CssMathFunction {
    pub(super) fn check_acceptable_type(&self, t: i32) -> Result<i32, InvalidParam> {
        if !is_acceptable_type(t) {
            return Err(InvalidParam::new(
                "invalidtype",
                &[&self.to_string_unprefixed()],
            ));
        }
        Ok(t)
    }

    /// `incompatibletypes` with `toString()`.
    fn incompatible(&self) -> ValueError {
        InvalidParam::new("incompatibletypes", &[&self.to_string()]).into()
    }

    /// The type of value `i`; Java throws `IndexOutOfBoundsException`.
    fn type_at(&self, i: usize) -> Result<i32, ValueError> {
        self.values.get(i).map(CssValue::get_type).ok_or_else(|| {
            ValueError::Java(format!(
                "java.lang.IndexOutOfBoundsException: Index {i} out of bounds for length {}",
                self.values.len()
            ))
        })
    }

    pub(super) fn compute_resulting_type(&mut self, is_final: bool) -> Result<(), ValueError> {
        match self.prefix.as_str() {
            "clamp(" | "min(" | "max(" | "hypot(" => self.compute_list(),
            "sin(" | "cos(" | "tan(" | "asin(" | "acos(" | "atan(" if is_final => {
                self.compute_trig()
            }
            "exp(" | "sqrt(" => self.compute_one_num(),
            "pow(" if is_final => self.compute_two_num(),
            "log(" if is_final => self.compute_two_num_opt(),
            "mod(" | "rem(" if is_final => self.compute_two_any(),
            "abs(" => self.compute_one_any(),
            "atan2(" if is_final => self.compute_atan2(),
            "sign(" if is_final => self.compute_sign(),
            "round(" if is_final => self.compute_round(),
            "sin(" | "cos(" | "tan(" | "asin(" | "acos(" | "atan(" | "pow(" | "log(" | "mod("
            | "rem(" | "atan2(" | "sign(" | "round(" => Ok(()),
            _ => Err(unrecognize().into()),
        }
    }

    fn compute_one_num(&mut self) -> Result<(), ValueError> {
        if self.values.len() > 1 {
            return Err(unrecognize().into());
        }
        match self.type_at(0)? {
            types::CSS_NUMBER => self.computed_type = types::CSS_NUMBER,
            types::CSS_VARIABLE => {
                self.contains_variable = true;
                self.computed_type = types::CSS_VARIABLE;
            }
            _ => return Err(self.incompatible()),
        }
        Ok(())
    }

    fn compute_two_num(&mut self) -> Result<(), ValueError> {
        if self.values.len() != 2 {
            return Err(unrecognize().into());
        }
        let (t1, t2) = (self.type_at(0)?, self.type_at(1)?);
        const NUM: i32 = types::CSS_NUMBER;
        const VAR: i32 = types::CSS_VARIABLE;
        self.computed_type = match (t1, t2) {
            (NUM, NUM) => NUM,
            (VAR, NUM | VAR) => t2,
            (NUM, VAR) => t1,
            _ => return Err(self.incompatible()),
        };
        Ok(())
    }

    fn compute_two_num_opt(&mut self) -> Result<(), ValueError> {
        if self.values.len() > 2 {
            return Err(unrecognize().into());
        }
        match self.type_at(0)? {
            types::CSS_NUMBER => self.computed_type = types::CSS_NUMBER,
            types::CSS_VARIABLE => {
                self.contains_variable = true;
                self.computed_type = types::CSS_VARIABLE;
            }
            _ => return Err(self.incompatible()),
        }
        if self.values.len() > 1 {
            match self.type_at(1)? {
                types::CSS_NUMBER => {}
                types::CSS_VARIABLE => {
                    if self.computed_type != types::CSS_VARIABLE {
                        self.contains_variable = true;
                    }
                }
                _ => return Err(self.incompatible()),
            }
        }
        Ok(())
    }

    fn compute_atan2(&mut self) -> Result<(), ValueError> {
        if self.values.len() != 2 {
            return Err(unrecognize().into());
        }
        let (t1, t2) = (self.type_at(0)?, self.type_at(1)?);
        if t1 == types::CSS_VARIABLE || t2 == types::CSS_VARIABLE {
            self.contains_variable = true;
            if t1 != types::CSS_VARIABLE {
                if !is_length_like(t1) {
                    return Err(self.incompatible());
                }
            } else if t2 != types::CSS_VARIABLE && !is_length_like(t2) {
                return Err(self.incompatible());
            }
            self.computed_type = types::CSS_ANGLE;
            return Ok(());
        }
        if !is_length_like(t1) || t1 != t2 {
            return Err(self.incompatible());
        }
        self.computed_type = types::CSS_ANGLE;
        Ok(())
    }

    fn compute_round(&mut self) -> Result<(), ValueError> {
        let vsize = self.values.len();
        if !(2..=3).contains(&vsize) {
            return Err(unrecognize().into());
        }
        let (mut t1, t2);
        if vsize == 2 {
            t1 = self.type_at(0)?;
            if t1 == types::CSS_IDENT {
                let mut n = CssNumber::new();
                let ident = self.values[0].get_ident()?.to_string();
                if n.set(&ident, &ApplContext::default()).is_ok() {
                    t1 = types::CSS_NUMBER;
                }
            } else if t1 == types::CSS_VARIABLE {
                self.contains_variable = true;
                let t2 = self.type_at(1)?;
                if t2 == types::CSS_VARIABLE {
                    self.computed_type = t1;
                    return Ok(());
                }
                if !is_length_like(t2) {
                    return Err(self.incompatible());
                }
                self.computed_type = t2;
                return Ok(());
            } else if !is_length_like(t1) {
                return Err(self.incompatible());
            }
            t2 = self.type_at(1)?;
        } else {
            let v = &self.values[0];
            if v.get_type() != types::CSS_IDENT || !is_allowed_rounding(v.get_ident()?) {
                return Err(self.incompatible());
            }
            t1 = self.type_at(1)?;
            t2 = self.type_at(2)?;
        }
        if t1 == types::CSS_VARIABLE {
            self.contains_variable = true;
            if t2 == types::CSS_VARIABLE {
                self.computed_type = t1;
                return Ok(());
            }
            if !is_length_like(t2) {
                return Err(self.incompatible());
            }
            self.computed_type = t2;
            return Ok(());
        }
        if t2 == types::CSS_VARIABLE {
            self.contains_variable = true;
            if !is_length_like(t1) {
                return Err(self.incompatible());
            }
            self.computed_type = t1;
            return Ok(());
        }
        if t1 == t2 && is_length_like(t1) {
            self.computed_type = t1;
            Ok(())
        } else {
            Err(self.incompatible())
        }
    }

    fn compute_sign(&mut self) -> Result<(), ValueError> {
        if self.values.len() > 1 {
            return Err(unrecognize().into());
        }
        if self.type_at(0)? == types::CSS_VARIABLE {
            self.contains_variable = true;
        }
        self.computed_type = types::CSS_NUMBER;
        Ok(())
    }

    fn compute_one_any(&mut self) -> Result<(), ValueError> {
        if self.values.len() > 1 {
            return Err(unrecognize().into());
        }
        let t = self.type_at(0)?;
        if t == types::CSS_VARIABLE {
            self.contains_variable = true;
        }
        self.computed_type = t;
        Ok(())
    }

    fn compute_two_any(&mut self) -> Result<(), ValueError> {
        if self.values.len() != 2 {
            return Err(unrecognize().into());
        }
        let (t1, t2) = (self.type_at(0)?, self.type_at(1)?);
        if t1 == types::CSS_VARIABLE || t2 == types::CSS_VARIABLE {
            self.contains_variable = true;
            self.computed_type = if t1 != types::CSS_VARIABLE {
                t1
            } else if t2 != types::CSS_VARIABLE {
                t2
            } else {
                t1
            };
            return Ok(());
        }
        if t1 != t2 {
            return Err(self.incompatible());
        }
        self.computed_type = t1;
        Ok(())
    }

    fn compute_trig(&mut self) -> Result<(), ValueError> {
        if self.values.len() > 1 {
            return Err(unrecognize().into());
        }
        let t = self.type_at(0)?;
        if t == types::CSS_VARIABLE {
            self.contains_variable = true;
        } else if t != types::CSS_NUMBER && t != types::CSS_ANGLE {
            return Err(self.incompatible());
        }
        self.computed_type = if self.prefix.starts_with('a') {
            types::CSS_ANGLE
        } else {
            types::CSS_NUMBER
        };
        Ok(())
    }

    fn compute_list(&mut self) -> Result<(), ValueError> {
        let mut valtype = types::CSS_MATH_FUNCTION;
        let mut first_val = true;
        let mut prev: Option<usize> = None;
        let mut mark = false;
        for (i, v) in self.values.iter().enumerate() {
            let vt = v.get_type();
            if first_val {
                valtype = vt;
                if valtype == types::CSS_VARIABLE || value_has_var(v) {
                    mark = true;
                    continue;
                }
                self.check_acceptable_type(valtype)?;
                self.computed_type = valtype;
                first_val = false;
                prev = Some(i);
                continue;
            }
            if valtype == vt {
                prev = Some(i);
                continue;
            }
            if valtype == types::CSS_PERCENTAGE {
                valtype = self.check_acceptable_type(vt)?;
                prev = Some(i);
                continue;
            }
            if vt == types::CSS_PERCENTAGE {
                continue;
            }
            // `prev` is set once the first value is past.
            let prev_v = &self.values[prev.unwrap_or(0)];
            if valtype == types::CSS_NUMBER && prev_v.get_number()?.is_zero() {
                valtype = self.check_acceptable_type(vt)?;
                prev = Some(i);
                continue;
            }
            if vt == types::CSS_NUMBER && v.get_number()?.is_zero() {
                continue;
            }
            if vt == types::CSS_VARIABLE
                || v.get_raw_type() == types::CSS_VARIABLE
                || value_has_var(v)
            {
                mark = true;
                continue;
            }
            if mark {
                self.contains_variable = true;
            }
            return Err(
                InvalidParam::new("incompatibletypes", &[&self.to_string_unprefixed()]).into(),
            );
        }
        if mark {
            self.contains_variable = true;
        }
        self.computed_type = valtype;
        Ok(())
    }
}
