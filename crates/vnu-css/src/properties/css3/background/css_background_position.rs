//! Port of `org.w3c.css.properties.css3.CssBackgroundPosition`.

use crate::properties::common::current_value;
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::COMMA;
use crate::values::{CssExpression, CssIdent, CssValue, operator::SPACE, types};

pub use crate::values::image::position::{
    ALLOWED_VALUES, check_syntax, get_matching_ident, is_horizontal, is_vertical,
};

pub const NAME: &str = "background-position";

/// `new CssBackgroundPosition(ac, expression, check)`.
pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    let mut layer: Vec<CssValue> = Vec::new();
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
        layer.push(val);
        expression.next();
        if !expression.end() {
            if op == COMMA {
                check_layer(ac, &layer, NAME)?;
                layer.clear();
            } else if op != SPACE {
                return Err(operator_error(op));
            }
        }
    }
    if !layer.is_empty() {
        check_layer(ac, &layer, NAME)?;
    }
    Ok(())
}

/// `check(CssBackgroundPositionValue, ac, caller)`: one layer.
fn check_layer(ac: &ApplContext, v: &[CssValue], caller: &str) -> Result<(), InvalidParam> {
    let nb_values = v.len();
    if nb_values > 4 {
        return Err(unrecognize());
    }
    let (mut nb_length, mut nb_percentage, mut nb_keyword) = (0, 0, 0);
    for a_value in v {
        match a_value.get_type() {
            types::CSS_NUMBER | types::CSS_LENGTH => {
                if a_value.get_type() == types::CSS_NUMBER {
                    a_value.get_length()?;
                }
                nb_length += 1;
            }
            types::CSS_PERCENTAGE => nb_percentage += 1,
            types::CSS_IDENT => nb_keyword += 1,
            _ => return Err(unrecognize()),
        }
    }
    if nb_keyword > 2 || nb_length > 2 || nb_percentage > 2 {
        return Err(unrecognize());
    }
    match nb_keyword {
        0 => {
            if nb_values > 2 {
                return Err(unrecognize());
            }
        }
        1 => match nb_values {
            1 => {
                if get_matching_ident(v[0].get_ident()?).is_none() {
                    return Err(unrecognize());
                }
            }
            2 => {
                let val0 = &v[0];
                if val0.get_type() == types::CSS_IDENT {
                    let Some(ident) = get_matching_ident(val0.get_ident()?) else {
                        return Err(unrecognize());
                    };
                    if is_vertical(&CssIdent::get_ident(ident)) {
                        return Err(InvalidParam::new(
                            "incompatible",
                            &[ident, &v[1].to_string()],
                        ));
                    }
                } else {
                    let value1 = &v[1];
                    if value1.get_type() != types::CSS_IDENT {
                        return Err(unrecognize());
                    }
                    let Some(ident) = get_matching_ident(value1.get_ident()?) else {
                        return Err(unrecognize());
                    };
                    if is_horizontal(&CssIdent::get_ident(ident)) {
                        return Err(InvalidParam::new(
                            "incompatible",
                            &[&val0.to_string(), &value1.to_string()],
                        ));
                    }
                }
            }
            _ => return Err(unrecognize()),
        },
        _ => {
            let mut got_ident = false;
            let mut id1: Option<CssIdent> = None;
            let mut id2: Option<CssIdent> = None;
            let mut off1 = false;
            let mut off2 = false;
            for a_value in v {
                match a_value.get_type() {
                    types::CSS_IDENT => {
                        let id = a_value.get_ident()?;
                        if get_matching_ident(id).is_none() {
                            return Err(unrecognize());
                        }
                        got_ident = true;
                        match &id1 {
                            None => id1 = Some(id.clone()),
                            Some(first) => {
                                if (is_vertical(first) && is_vertical(id))
                                    || (is_horizontal(first) && is_horizontal(id))
                                {
                                    return Err(InvalidParam::new(
                                        "incompatible",
                                        &[&first.to_string(), &id.to_string()],
                                    ));
                                }
                                id2 = Some(id.clone());
                            }
                        }
                    }
                    types::CSS_NUMBER | types::CSS_PERCENTAGE | types::CSS_LENGTH => {
                        if a_value.get_type() == types::CSS_NUMBER {
                            a_value
                                .get_checkable_value()?
                                .check_equals_zero(ac, caller)?;
                        }
                        if !got_ident {
                            return Err(unrecognize());
                        }
                        if id2.is_none() {
                            off1 = true;
                        } else {
                            off2 = true;
                        }
                        got_ident = false;
                    }
                    _ => {}
                }
            }
            let (Some(id1), Some(id2)) = (id1, id2) else {
                return Err(crate::properties::common::null_pointer());
            };
            let bad = if is_vertical(&id1) || is_horizontal(&id2) {
                (off1 && !is_vertical(&id1)) || (off2 && !is_horizontal(&id2))
            } else {
                (off2 && !is_vertical(&id2)) || (off1 && !is_horizontal(&id1))
            };
            if bad {
                return Err(InvalidParam::new(
                    "incompatible",
                    &[&id1.to_string(), &id2.to_string()],
                ));
            }
        }
    }
    Ok(())
}
