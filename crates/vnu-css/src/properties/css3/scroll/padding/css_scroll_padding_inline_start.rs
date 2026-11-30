//! Port of `org.w3c.css.properties.css3.CssScrollPaddingInlineStart`.

use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "scroll-padding-inline-start";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    super::css_scroll_padding::check_padding_value(ac, expression, NAME)?;
    Ok(())
}
