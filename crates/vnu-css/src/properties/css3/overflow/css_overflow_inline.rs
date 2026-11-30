//! Port of `org.w3c.css.properties.css3.CssOverflowInline`.

use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "overflow-inline";

/// Upstream `CssOverflowInline` extends `css.CssOverflowInline`, whose
/// `getPropertyName()` (used in error messages) returns "overflow-block".
const JAVA_NAME: &str = "overflow-block";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    super::css_overflow::check_overflow_axis(ac, expression, check, JAVA_NAME)?;
    Ok(())
}
