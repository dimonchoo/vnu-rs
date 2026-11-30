//! Port of `org.w3c.css.properties.svg.CssMaskClip`.

use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::properties::svg::css_clip_path;
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::COMMA;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "mask-clip";

/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    css_clip_path::get_geometry_box_allowed_value(ident)
        .or_else(|| (*ident == CssIdent::get_ident("no-clip")).then_some("no-clip"))
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(value_error(&val, NAME));
        }
        let id = val.get_ident()?;
        if CssIdent::is_css_wide(id) {
            if expression.get_count() > 1 {
                return Err(unrecognize());
            }
        } else if get_allowed_ident(id).is_none() {
            return Err(value_error(&val, NAME));
        }
        expression.next();
        if op != COMMA && !expression.end() {
            return Err(operator_error(op));
        }
    }
    Ok(())
}
