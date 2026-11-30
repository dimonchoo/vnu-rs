//! Port of `org.w3c.css.properties.css3.CssOverscrollBehaviorInline`.

use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "overscroll-behavior-inline";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    super::css_overscroll_behavior::check_overscroll_behavior_axis(ac, expression, check, NAME)?;
    Ok(())
}
