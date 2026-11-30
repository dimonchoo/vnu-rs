//! Port of `org.w3c.css.properties.css3.CssBorderLeft`.

use crate::properties::common::empty_list_get;
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "border-left";

/// `new CssBorderLeft(ac, expression, check)`.
pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let values = crate::properties::css3::border::css_border::parse_border_side(
        ac, expression, check, NAME,
    )?;
    // `inherit.equals(vl.get(0))` on an empty list.
    if values.width.is_none() && values.style.is_none() && values.color.is_none() {
        return Err(empty_list_get());
    }
    Ok(())
}
