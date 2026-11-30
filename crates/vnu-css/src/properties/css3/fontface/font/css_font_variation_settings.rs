//! Port of `org.w3c.css.properties.css3.fontface.CssFontVariationSettings`.

use crate::properties::css3::font::css_font_variation_settings::parse_font_variation_settings;
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "font-variation-settings";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    parse_font_variation_settings(ac, expression, NAME)?;
    Ok(())
}
