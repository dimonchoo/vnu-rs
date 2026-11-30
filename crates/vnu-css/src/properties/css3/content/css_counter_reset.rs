//! Port of `org.w3c.css.properties.css3.CssCounterReset`.

use crate::properties::css3::content::css_counter_increment::parse_counter;
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "counter-reset";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    parse_counter(ac, expression, NAME)
}
