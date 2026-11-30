//! Port of `org.w3c.css.properties.css3.CssScrollPaddingInline` (same checks
//! as `CssScrollPaddingBlock`).

use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "scroll-padding-inline";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    super::css_scroll_padding_block::parse_start_end(ac, expression, check, NAME)
}
