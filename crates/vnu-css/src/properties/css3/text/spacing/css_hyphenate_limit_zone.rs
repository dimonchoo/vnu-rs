//! Port of `org.w3c.css.properties.css3.CssHyphenateLimitZone`.

use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "hyphenate-limit-zone";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    match val.get_type() {
        types::CSS_IDENT if CssIdent::is_css_wide(val.get_ident()?) => {}
        types::CSS_NUMBER => val.get_checkable_value()?.check_equals_zero(ac, NAME)?,
        types::CSS_LENGTH | types::CSS_PERCENTAGE => {}
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}
