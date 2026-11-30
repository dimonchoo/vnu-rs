//! Port of `org.w3c.css.properties.css3.CssAnimationDuration`.

use crate::properties::common::parse_comma_list;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, types};

pub const NAME: &str = "animation-duration";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    parse_comma_list(expression, NAME, |val| {
        if val.get_type() != types::CSS_TIME {
            return Ok(false);
        }
        val.get_checkable_value()?.check_positiveness(ac, NAME)?;
        Ok(true)
    })?;
    Ok(())
}
