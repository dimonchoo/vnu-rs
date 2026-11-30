//! Color stops and hints shared by the gradient functions.

use super::*;

impl CssImage {
    /// The NUMBER / ANGLE / LENGTH fall-through of a stop position: a
    /// number must be zero; an angle (`match_length`) or a length (not
    /// `match_length`) is rejected.
    fn check_stop_position(
        &self,
        ac: &ApplContext,
        val: &CssValue,
        match_length: bool,
    ) -> Result<(), InvalidParam> {
        let t = val.get_type();
        if t == types::CSS_NUMBER {
            val.get_checkable_value()?
                .check_equals_zero(ac, &self.name)?;
        }
        let wrong = if match_length {
            types::CSS_ANGLE
        } else {
            types::CSS_LENGTH
        };
        if t == wrong {
            return Err(value_error(val, "color-stop"));
        }
        Ok(())
    }

    fn is_position(t: i32) -> bool {
        matches!(
            t,
            types::CSS_NUMBER | types::CSS_LENGTH | types::CSS_ANGLE | types::CSS_PERCENTAGE
        )
    }

    /// `parseColorStops`.
    pub(super) fn parse_color_stops(
        &mut self,
        expression: &mut CssExpression,
        ac: &ApplContext,
        match_length: bool,
    ) -> Result<Vec<CssValue>, InvalidParam> {
        let mut v = Vec::new();
        if expression.has_css_variable() {
            self.mark_css_variable();
            while !expression.end() {
                let stop1 = need(expression.get_value().cloned())?;
                let op = expression.get_operator();
                if op == SPACE && expression.get_remaining_count() > 1 {
                    expression.next();
                    let second = need(expression.get_value().cloned())?;
                    v.push(CssValueList::with_values(vec![stop1, second]).into());
                } else {
                    v.push(stop1);
                }
                expression.next();
            }
            return Ok(v);
        }
        let mut prev_is_hint = false;
        while !expression.end() {
            let val = need(expression.get_value().cloned())?;
            let mut op = expression.get_operator();
            let mut got = false;
            let mut stop1: CssValue = match val.get_type() {
                t if Self::is_position(t) => {
                    if t != types::CSS_PERCENTAGE {
                        self.check_stop_position(ac, &val, match_length)?;
                    }
                    got = true;
                    let mut stop1 = val.clone();
                    if let Some(nv) = expression.get_next_value().cloned()
                        && Self::is_position(nv.get_type())
                    {
                        if nv.get_type() != types::CSS_PERCENTAGE {
                            self.check_stop_position(ac, &nv, match_length)?;
                        }
                        if op != SPACE {
                            return Err(operator_error(op));
                        }
                        stop1 = CssValueList::with_values(vec![stop1, nv]).into();
                        expression.next();
                        op = expression.get_operator();
                    }
                    stop1
                }
                types::CSS_HASH_IDENT => {
                    Self::ident_or_hash_color(ac, &val, types::CSS_HASH_IDENT)?
                }
                types::CSS_IDENT => {
                    if is_ident(&val, "currentColor") {
                        if val.get_raw_type() == types::CSS_IDENT {
                            ident("currentColor")
                        } else {
                            val.clone()
                        }
                    } else {
                        Self::ident_or_hash_color(ac, &val, types::CSS_IDENT)?
                    }
                }
                types::CSS_COLOR => val.clone(),
                _ => return Err(value_error(&val, "color")),
            };
            if op == SPACE && expression.get_remaining_count() > 1 {
                expression.next();
                let val = need(expression.get_value().cloned())?;
                op = expression.get_operator();
                let t = val.get_type();
                if Self::is_position(t) {
                    if t != types::CSS_PERCENTAGE {
                        self.check_stop_position(ac, &val, match_length)?;
                    }
                    if got {
                        return Err(value_error(&val, "color-stop"));
                    }
                    let mut stop = vec![stop1];
                    match expression.get_next_value().cloned() {
                        Some(nv) if op == SPACE => {
                            if Self::is_position(nv.get_type()) {
                                if nv.get_type() != types::CSS_PERCENTAGE {
                                    self.check_stop_position(ac, &nv, match_length)?;
                                }
                                stop.push(CssValueList::with_values(vec![val, nv]).into());
                                expression.next();
                                op = expression.get_operator();
                            }
                            // Java drops `val` when the next value is not a
                            // position; kept.
                        }
                        _ => stop.push(val),
                    }
                    v.push(CssValueList::with_values(stop).into());
                } else {
                    if !got {
                        return Err(value_error(&val, "color-stop"));
                    }
                    let color = match t {
                        types::CSS_HASH_IDENT => {
                            Self::ident_or_hash_color(ac, &val, types::CSS_HASH_IDENT)?
                        }
                        // Java compares the raw type with CSS_HASH_IDENT
                        // here, so `currentColor` is always kept as written.
                        types::CSS_IDENT if is_ident(&val, "currentColor") => val.clone(),
                        types::CSS_IDENT => Self::ident_or_hash_color(ac, &val, types::CSS_IDENT)?,
                        types::CSS_COLOR => val.clone(),
                        _ => return Err(value_error(&val, "color-stop")),
                    };
                    stop1 = CssValueList::with_values(vec![color, stop1]).into();
                    v.push(stop1);
                }
                prev_is_hint = false;
            } else {
                if prev_is_hint && got {
                    return Err(value_error(&stop1, "color-stop"));
                }
                v.push(stop1);
                prev_is_hint = got;
            }
            expression.next();
            if !expression.end() && op != COMMA {
                expression.starts();
                return Err(operator_error(op));
            }
        }
        Ok(v)
    }
}
