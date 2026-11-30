//! Port of `org.w3c.css.properties.css3.CssLightingColor`.

use crate::properties::common::current_value;
use crate::properties::common::{parse_color, unrecognize};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "lighting-color";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    if val.get_type() == types::CSS_IDENT && CssIdent::is_css_wide(val.get_ident()?) {
        expression.next();
        return Ok(());
    }
    parse_color(ac, expression, check, NAME)
}
