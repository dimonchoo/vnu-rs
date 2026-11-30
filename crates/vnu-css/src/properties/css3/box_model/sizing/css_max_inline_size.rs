//! Port of `org.w3c.css.properties.css3.CssMaxInlineSize`.

use crate::properties::common::unrecognize;
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "max-inline-size";

/// Upstream `CssMaxInlineSize` extends `css.CssMinInlineSize`, so its
/// `getPropertyName()` (used in error messages) is "min-inline-size".
const JAVA_NAME: &str = "min-inline-size";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    super::css_max_width::parse_max_width(ac, expression, JAVA_NAME)?;
    Ok(())
}
