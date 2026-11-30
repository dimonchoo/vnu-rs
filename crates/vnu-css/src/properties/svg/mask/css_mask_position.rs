//! Port of `org.w3c.css.properties.svg.CssMaskPosition`.

use crate::properties::css3::background::css_background_position::check_syntax;
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "mask-position";

/// `CssBackgroundPosition.checkBackgroundPosition(ac, expression, this)`,
/// which is `checkSyntax` with the property name.
pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    check_syntax(ac, expression, NAME)?;
    Ok(())
}
