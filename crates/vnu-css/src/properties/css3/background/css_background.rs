//! Port of `org.w3c.css.properties.css3.CssBackground`.

use super::{
    css_background_attachment, css_background_clip, css_background_color, css_background_image,
    css_background_origin, css_background_position, css_background_repeat, css_background_size,
};
use crate::properties::common::current_value;
use crate::properties::common::{operator_error, value_error};
use crate::util::{ApplContext, InvalidParam, catch_invalid};
use crate::values::operator::{COMMA, SPACE};
use crate::values::{CssExpression, CssIdent, CssValue, types};

pub const NAME: &str = "background";

/// `new CssBackground(ac, expression, check)`.
pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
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
                check_layer(ac, layer, check, false)?;
                single_layer = None;
            } else if op != SPACE {
                return Err(operator_error(op));
            }
        }
    }
    if let Some(layer) = single_layer.as_mut() {
        check_layer(ac, layer, check, true)?;
    }
    Ok(())
}

/// A Java `try { ... } catch (InvalidParamException)`: `Ok(false)` when an
/// `InvalidParamException` was caught; runtime exceptions still propagate.
fn caught(result: Result<(), InvalidParam>) -> Result<bool, InvalidParam> {
    catch_invalid(result.map(|()| true), |_| Ok(false))
}

/// `new CssExpression()` holding `val` only.
fn single(val: &CssValue) -> CssExpression {
    let mut exp = CssExpression::new();
    exp.add_value(val.clone());
    exp
}

/// `getCssBackgroundRepeatValue(ac, expression, check)`.
fn repeat_value(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let op = expression.get_operator();
    let mut exp = single(&current_value(expression)?);
    css_background_repeat::parse(ac, &mut exp, check)?;
    if op == SPACE && !expression.end() {
        expression.next();
        if !expression.end() {
            let val = current_value(expression)?;
            if val.get_type() == types::CSS_IDENT
                && css_background_repeat::is_matching_ident(val.get_ident()?)
            {
                exp.add_value(val);
                exp.starts();
                if !caught(css_background_repeat::parse(ac, &mut exp, check))? {
                    expression.precedent();
                }
            } else {
                expression.precedent();
            }
        }
    }
    Ok(())
}

/// `getCssBackgroundSizeValue(ac, expression, check)`.
fn size_value(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let op = expression.get_operator();
    let mut exp = single(&current_value(expression)?);
    css_background_size::parse(ac, &mut exp, check)?;
    if op == SPACE && !expression.end() {
        expression.next();
        if !expression.end() {
            exp.add_value(current_value(expression)?);
            exp.starts();
            if !caught(css_background_size::parse(ac, &mut exp, check))? {
                expression.precedent();
            }
        }
    }
    Ok(())
}

/// `getCssBackgroundPositionValue(ac, expression, check)`: takes up to three
/// more values, as long as the position stays valid.
fn position_value(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let op = expression.get_operator();
    let mut exp = single(&current_value(expression)?);
    let mut last_val: i32 = -1;
    css_background_position::parse(ac, &mut exp, check)?;
    expression.mark();
    for i in 0..3 {
        if op == SPACE && !expression.end() {
            expression.next();
            if expression.end() {
                break;
            }
            exp.add_value(current_value(expression)?);
            exp.starts();
            if caught(css_background_position::parse(ac, &mut exp, check))? {
                last_val = i;
            }
        }
    }
    expression.reset();
    while last_val >= 0 {
        expression.next();
        last_val -= 1;
    }
    Ok(())
}

/// The longhands already set in one layer (`CssBackgroundValue`).
#[derive(Default)]
struct Layer {
    color: bool,
    bg_image: bool,
    bg_position: bool,
    bg_size: bool,
    repeat_style: bool,
    attachment: bool,
    origin: bool,
    clip: bool,
}

/// `check(ac, expression, check, is_final)`: one layer; only the last one
/// may hold a color.
pub fn check_layer(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
    is_final: bool,
) -> Result<(), InvalidParam> {
    let mut v = Layer::default();
    let mut next_is_size = false;
    let mut got_size = false;
    let mut prev_is_position = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let mut op = expression.get_operator();
        // `true` falls through to the CSS_FUNCTION (color) case.
        let mut as_color = false;
        match val.get_type() {
            types::CSS_HASH_IDENT | types::CSS_COLOR => {
                prev_is_position = false;
                if v.color || next_is_size || !is_final {
                    return Err(value_error(&val, NAME));
                }
                css_background_color::parse(ac, &mut single(&val), check)?;
                v.color = true;
            }
            types::CSS_URL | types::CSS_IMAGE => {
                prev_is_position = false;
                if v.bg_image || next_is_size {
                    return Err(value_error(&val, NAME));
                }
                css_background_image::parse(ac, &mut single(&val), check)?;
                v.bg_image = true;
            }
            types::CSS_NUMBER | types::CSS_LENGTH | types::CSS_PERCENTAGE => {
                prev_is_position = false;
                if next_is_size {
                    if v.bg_size {
                        return Err(value_error(&val, NAME));
                    }
                    size_value(ac, expression, check)?;
                    op = expression.get_operator();
                    v.bg_size = true;
                    got_size = true;
                    next_is_size = false;
                } else {
                    if got_size {
                        return Err(InvalidParam::new("bg_order", &[&val.to_string(), NAME]));
                    }
                    if v.bg_position {
                        return Err(value_error(&val, NAME));
                    }
                    position_value(ac, expression, check)?;
                    op = expression.get_operator();
                    prev_is_position = true;
                    v.bg_position = true;
                }
            }
            types::CSS_IDENT => {
                prev_is_position = false;
                let ident_val = val.get_ident()?;
                if css_background_attachment::is_matching_ident(ident_val) {
                    if v.attachment || next_is_size {
                        return Err(value_error(&val, NAME));
                    }
                    css_background_attachment::parse(ac, &mut single(&val), check)?;
                    v.attachment = true;
                } else if css_background_image::is_matching_ident(ident_val) {
                    if v.bg_image || next_is_size {
                        return Err(value_error(&val, NAME));
                    }
                    css_background_image::parse(ac, &mut single(&val), check)?;
                    v.bg_image = true;
                } else if css_background_origin::is_matching_ident(ident_val) {
                    if next_is_size {
                        return Err(value_error(&val, NAME));
                    }
                    if v.origin {
                        if v.clip {
                            return Err(value_error(&val, NAME));
                        }
                        css_background_clip::parse(ac, &mut single(&val), check)?;
                        v.clip = true;
                    } else {
                        css_background_origin::parse(ac, &mut single(&val), check)?;
                        v.origin = true;
                    }
                } else if css_background_repeat::is_matching_ident(ident_val) {
                    if v.repeat_style || next_is_size {
                        return Err(value_error(&val, NAME));
                    }
                    repeat_value(ac, expression, check)?;
                    op = expression.get_operator();
                    v.repeat_style = true;
                } else if next_is_size && css_background_size::is_matching_ident(ident_val) {
                    if v.bg_size {
                        return Err(value_error(&val, NAME));
                    }
                    size_value(ac, expression, check)?;
                    op = expression.get_operator();
                    v.bg_size = true;
                    got_size = true;
                    next_is_size = false;
                } else if !next_is_size
                    && css_background_position::get_matching_ident(ident_val).is_some()
                {
                    if got_size {
                        return Err(InvalidParam::new("bg_order", &[&val.to_string(), NAME]));
                    }
                    if v.bg_position {
                        return Err(value_error(&val, NAME));
                    }
                    position_value(ac, expression, check)?;
                    op = expression.get_operator();
                    prev_is_position = true;
                    v.bg_position = true;
                } else if is_final {
                    if v.color || next_is_size {
                        return Err(value_error(&val, NAME));
                    }
                    css_background_color::parse(ac, &mut single(&val), check)?;
                    v.color = true;
                } else {
                    as_color = true;
                }
            }
            types::CSS_FUNCTION => as_color = true,
            types::CSS_SWITCH => {
                if !prev_is_position {
                    return Err(InvalidParam::new("operator", &[&val.to_string(), NAME]));
                }
                next_is_size = true;
            }
            _ => return Err(value_error(&val, NAME)),
        }
        if as_color {
            prev_is_position = false;
            if v.color || next_is_size || !is_final {
                return Err(value_error(&val, NAME));
            }
            css_background_color::parse(ac, &mut single(&val), check)?;
            v.color = true;
        }
        if op != SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string(), NAME]));
        }
        expression.next();
    }
    Ok(())
}
