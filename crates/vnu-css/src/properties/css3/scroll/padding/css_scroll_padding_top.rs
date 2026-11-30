//! Port of `org.w3c.css.properties.css3.CssScrollPaddingTop`.

use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

/// Java's `getPropertyName()` for `scroll-padding-top` returns
/// `scroll-padding-bottom` (upstream copy-paste bug), so its messages say
/// `scroll-padding-bottom`. Register this parser under `scroll-padding-top`.
pub const NAME: &str = "scroll-padding-bottom";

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
