//! Port of `org.w3c.css.properties.svg.CssClipPath`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::properties::css3::background::css_background_clip;
use crate::properties::css3::background::css_background_position::check_syntax;
use crate::properties::css3::border::radius::css_border_radius::parse_border_corner_radius;
use crate::properties::svg::paint::css_fill_rule;
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::{COMMA, SPACE};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "clip-path";

/// `geometry_box_allowed_values`.
pub const GEOMETRY_BOX_ALLOWED_VALUES: &[&str] =
    &["margin-box", "fill-box", "stroke-box", "view-box"];

/// `shape_radius_allowed_values`.
pub const SHAPE_RADIUS_ALLOWED_VALUES: &[&str] = &["closest-side", "farthest-side"];

/// `getGeometryBoxAllowedValue(ident)`.
pub fn get_geometry_box_allowed_value(ident: &CssIdent) -> Option<&'static str> {
    css_background_clip::get_matching_ident(ident)
        .or_else(|| find_ident(ident, GEOMETRY_BOX_ALLOWED_VALUES))
}

/// `getShapeRadiusAllowedValue(ident)`.
pub fn get_shape_radius_allowed_value(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, SHAPE_RADIUS_ALLOWED_VALUES)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    let mut got_geometry_box = false;
    let mut got_basic_shape = false;
    while !expression.end() {
        let op = expression.get_operator();
        let val = current_value(expression)?;
        match val.get_type() {
            types::CSS_FUNCTION if !got_basic_shape => {
                let func = val.get_function()?;
                let mut params = func.get_parameters().clone();
                match func.get_name().to_lowercase().as_str() {
                    "inset" => check_inset_function(ac, &mut params, NAME)?,
                    "circle" => check_circle_function(ac, &mut params, NAME)?,
                    "ellipse" => check_ellipse_function(ac, &mut params, NAME)?,
                    "polygon" => check_polygon_function(ac, &mut params, NAME)?,
                    _ => return Err(value_error(&val, NAME)),
                }
                got_basic_shape = true;
            }
            types::CSS_URL => {}
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if CssIdent::is_css_wide(id) || *id == CssIdent::get_ident("none") {
                } else if !got_geometry_box && get_geometry_box_allowed_value(id).is_some() {
                    got_geometry_box = true;
                } else {
                    return Err(value_error(&val, NAME));
                }
            }
            _ => return Err(value_error(&val, NAME)),
        }
        expression.next();
        if op != SPACE {
            return Err(operator_error(op));
        }
    }
    Ok(())
}

/// Moves the values after the cursor into a new expression (Java's `nex`
/// loop after `round` / `at`).
fn rest(expression: &mut CssExpression) -> Result<CssExpression, InvalidParam> {
    let mut nex = CssExpression::new();
    expression.next();
    while !expression.end() {
        nex.add_value(current_value(expression)?);
        nex.set_operator(expression.get_operator());
        expression.next();
    }
    if nex.get_count() == 0 {
        return Err(unrecognize());
    }
    Ok(nex)
}

/// `checkInsetFunction(ac, expression, caller)`.
pub fn check_inset_function(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    let mut nb_shape_arg = 0;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_NUMBER | types::CSS_LENGTH | types::CSS_PERCENTAGE => {
                if val.get_type() == types::CSS_NUMBER {
                    val.get_checkable_value()?.check_equals_zero(ac, caller)?;
                }
                nb_shape_arg += 1;
                if nb_shape_arg > 4 {
                    return Err(unrecognize());
                }
            }
            types::CSS_IDENT if *val.get_ident()? == CssIdent::get_ident("round") => {
                let mut nex = rest(expression)?;
                parse_border_corner_radius(ac, &mut nex, true, caller)?;
            }
            _ => return Err(value_error(&val, caller)),
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    Ok(())
}

/// `checkCircleFunction` (`max_radius` 1) and `checkEllipseFunction`
/// (`max_radius` 2).
fn check_radius_function(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
    max_radius: usize,
) -> Result<(), InvalidParam> {
    if expression.get_count() == 0 {
        return Ok(());
    }
    let mut nb_radius = 0;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_NUMBER | types::CSS_LENGTH | types::CSS_PERCENTAGE => {
                if val.get_type() == types::CSS_NUMBER {
                    val.get_checkable_value()?.check_equals_zero(ac, caller)?;
                }
                if nb_radius >= max_radius {
                    return Err(unrecognize());
                }
                val.get_checkable_value()?.check_positiveness(ac, caller)?;
                nb_radius += 1;
            }
            types::CSS_IDENT if get_shape_radius_allowed_value(val.get_ident()?).is_some() => {
                if nb_radius >= max_radius {
                    return Err(unrecognize());
                }
                nb_radius += 1;
            }
            types::CSS_IDENT if *val.get_ident()? == CssIdent::get_ident("at") => {
                let mut nex = rest(expression)?;
                check_syntax(ac, &mut nex, caller)?;
            }
            _ => return Err(value_error(&val, caller)),
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    Ok(())
}

/// `checkCircleFunction(ac, expression, caller)`.
pub fn check_circle_function(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    check_radius_function(ac, expression, caller, 1)
}

/// `checkEllipseFunction(ac, expression, caller)`.
pub fn check_ellipse_function(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    check_radius_function(ac, expression, caller, 2)
}

/// `checkPolygonFunction(ac, expression, caller)`.
pub fn check_polygon_function(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    if expression.get_count() == 0 {
        return Err(unrecognize());
    }
    let mut nb_shape_args = 0;
    let mut nb_points = 0;
    let mut got_fill_rule = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_NUMBER | types::CSS_LENGTH | types::CSS_PERCENTAGE => {
                if val.get_type() == types::CSS_NUMBER {
                    val.get_checkable_value()?.check_equals_zero(ac, caller)?;
                }
                if nb_shape_args >= 2 {
                    return Err(unrecognize());
                }
                nb_shape_args += 1;
            }
            types::CSS_IDENT
                if !got_fill_rule
                    && nb_points == 0
                    && nb_shape_args == 0
                    && css_fill_rule::get_allowed_ident(val.get_ident()?).is_some() =>
            {
                got_fill_rule = true;
            }
            _ => return Err(value_error(&val, caller)),
        }
        if got_fill_rule && nb_points == 0 && nb_shape_args == 0 {
            if op != COMMA {
                return Err(operator_error(op));
            }
        } else if nb_shape_args == 2 {
            if expression.get_remaining_count() > 1 && op != COMMA {
                return Err(operator_error(op));
            }
            nb_points += 1;
            nb_shape_args = 0;
        } else if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    if nb_shape_args == 1 {
        return Err(unrecognize());
    }
    Ok(())
}
