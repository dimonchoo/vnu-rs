//! Port of `org.w3c.css.properties.css3.CssColumnGap`.

use crate::properties::css3::align::css_row_gap::parse_row_gap;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, ValueError};

pub const NAME: &str = "column-gap";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    expression
        .get_value()
        .ok_or_else(|| ValueError::npe_get_type("val"))?;
    if check && expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    parse_row_gap(ac, expression, NAME)?;
    Ok(())
}
