//! Port of `org.w3c.css.properties.css3.CssMarqueePlayCount`.

use crate::properties::common::{current_value, value_is_ident};
use crate::properties::common::{unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, types};

pub const NAME: &str = "marquee-play-count";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let val = current_value(expression)?;
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    match val.get_type() {
        types::CSS_NUMBER => {
            let num = val.get_checkable_value()?;
            num.check_integer(ac, NAME)?;
            num.check_positiveness(ac, NAME)?;
        }
        types::CSS_IDENT if value_is_ident(&val, "inherit") || value_is_ident(&val, "infinite") => {
        }
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}
