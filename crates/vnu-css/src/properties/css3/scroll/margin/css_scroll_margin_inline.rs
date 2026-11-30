//! Port of `org.w3c.css.properties.css3.CssScrollMarginInline` (same code as
//! `CssScrollMarginBlock`).

use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "scroll-margin-inline";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    super::css_scroll_margin_block::parse_start_end(ac, expression, check, NAME)
}
