//! Port of `org.w3c.css.properties.css3.CssBackdropFilter`.

use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "backdrop-filter";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    super::css_filter::parse_filter(ac, expression, check, NAME)
}
