//! Port of `org.w3c.css.properties.css3.CssBackgroundColor`.

use crate::properties::common::current_value;
use crate::properties::common::{parse_color, unrecognize};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "background-color";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let val = current_value(expression)?;
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    if val.get_type() == types::CSS_IDENT && CssIdent::is_css_wide(val.get_ident()?) {
        expression.next();
        return Ok(());
    }
    parse_color(ac, expression, check, NAME)
}
