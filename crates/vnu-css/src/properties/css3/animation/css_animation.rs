//! Port of `org.w3c.css.properties.css3.CssAnimation`.

use super::{
    css_animation_direction, css_animation_fill_mode, css_animation_iteration_count,
    css_animation_name, css_animation_play_state, css_animation_timing_function,
};
use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::{COMMA, SPACE};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "animation";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    let mut single_layer: Option<CssExpression> = None;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() == types::CSS_IDENT && CssIdent::is_css_wide(val.get_ident()?) {
            if expression.get_count() > 1 {
                return Err(value_error(&val, NAME));
            }
            expression.next();
            return Ok(());
        }
        let layer = single_layer.get_or_insert_with(CssExpression::new);
        layer.add_value(val);
        layer.set_operator(op);
        expression.next();
        if !expression.end() {
            if op == COMMA {
                layer.set_operator(SPACE);
                let mut layer = single_layer.take().unwrap_or_default();
                check_layer(ac, &mut layer, NAME)?;
            } else if op != SPACE {
                return Err(operator_error(op));
            }
        }
    }
    if let Some(mut layer) = single_layer {
        check_layer(ac, &mut layer, NAME)?;
    }
    Ok(())
}

/// `checkLayer`: one `<single-animation>`.
fn check_layer(
    ac: &ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    if expression.get_count() > 8 {
        return Err(unrecognize());
    }
    let (mut itercount, mut duration, mut delay, mut timingfunc) = (false, false, false, false);
    let (mut direction, mut fillmode, mut play_state, mut name) = (false, false, false, false);
    while !expression.end() {
        let val = current_value(expression)?;
        match val.get_type() {
            types::CSS_NUMBER if !itercount => {
                val.get_checkable_value()?.check_positiveness(ac, NAME)?;
                itercount = true;
            }
            types::CSS_TIME if !duration => duration = true,
            types::CSS_TIME if !delay => delay = true,
            types::CSS_FUNCTION if !timingfunc => {
                css_animation_timing_function::parse_function_values(ac, &val, NAME)?;
                timingfunc = true;
            }
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if CssIdent::is_css_wide(id) {
                    if expression.get_count() != 1 {
                        return Err(unrecognize());
                    }
                    name = true;
                } else if !timingfunc
                    && css_animation_timing_function::get_allowed_ident(id).is_some()
                {
                    timingfunc = true;
                } else if !direction && css_animation_direction::get_allowed_ident(id).is_some() {
                    direction = true;
                } else if !fillmode && css_animation_fill_mode::get_allowed_ident(id).is_some() {
                    fillmode = true;
                } else if !itercount
                    && css_animation_iteration_count::get_allowed_ident(id).is_some()
                {
                    itercount = true;
                } else if !play_state && css_animation_play_state::get_allowed_ident(id).is_some() {
                    play_state = true;
                } else if !name && css_animation_name::get_allowed_ident(ac, id).is_some() {
                    name = true;
                } else {
                    return Err(value_error(&val, caller));
                }
            }
            _ => return Err(value_error(&val, caller)),
        }
        expression.next();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::{CssTime, CssValue};

    fn build(items: &[(&str, char)]) -> CssExpression {
        let mut e = CssExpression::new();
        for (s, op) in items {
            let v: CssValue = if let Some(t) = s.strip_suffix("ms") {
                let mut time = CssTime::new();
                time.set(&format!("{t}ms"), &ApplContext::default())
                    .unwrap();
                time.into()
            } else {
                CssIdent::get_ident(s).into()
            };
            e.add_value(v);
            e.set_operator(*op);
        }
        e
    }

    #[test]
    fn animation() {
        let mut ac = ApplContext::default();
        let ok = [
            ("slide", ' '),
            ("300ms", ' '),
            ("ease-in", ','),
            ("fade", ' '),
            ("infinite", ' '),
        ];
        assert!(parse(&mut ac, &mut build(&ok), true).is_ok());
        // `ease` twice: the second one is a name, the third is an error.
        let bad = [("ease", ' '), ("ease", ' '), ("ease", ' ')];
        assert!(parse(&mut ac, &mut build(&bad), true).is_err());
        let wide = [("inherit", ' '), ("slide", ' ')];
        assert_eq!(
            parse(&mut ac, &mut build(&wide), true)
                .unwrap_err()
                .error_type,
            "value"
        );
        let op = [("slide", '/'), ("fade", ' ')];
        assert_eq!(
            parse(&mut ac, &mut build(&op), true)
                .unwrap_err()
                .error_type,
            "operator"
        );
    }
}
