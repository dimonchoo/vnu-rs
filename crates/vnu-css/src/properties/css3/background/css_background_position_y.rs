//! Port of `org.w3c.css.properties.css3.CssBackgroundPositionY`.

use super::css_background_position_x::{check_axis_layer, parse_axis};
use crate::properties::common::find_ident;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent};

pub const NAME: &str = "background-position-y";

/// `CssBackgroundPositionY.allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["top", "bottom", "y-start", "y-end"];

/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

/// `new CssBackgroundPositionY(ac, expression, check)`.
pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    parse_axis(ac, expression, ALLOWED_VALUES, NAME)
}

/// `checkBackgroundPositionYLayer(ac, expression, caller)`.
pub fn check_background_position_y_layer(
    ac: &ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    check_axis_layer(ac, expression, ALLOWED_VALUES, caller)
}
