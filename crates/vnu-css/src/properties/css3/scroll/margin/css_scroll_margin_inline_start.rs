//! Port of `org.w3c.css.properties.css3.CssScrollMarginInlineStart`.

use crate::properties::common::{current_value, value_is_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, types};

pub const NAME: &str = "scroll-margin-inline-start";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let val = current_value(expression)?;
    if check && expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    match val.get_type() {
        types::CSS_NUMBER => val.get_checkable_value()?.check_equals_zero(ac, NAME)?,
        types::CSS_LENGTH => {}
        types::CSS_IDENT if value_is_ident(&val, "inherit") => {}
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
    }
    expression.next();
    Ok(())
}
