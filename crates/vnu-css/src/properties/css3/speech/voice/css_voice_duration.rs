//! Port of `org.w3c.css.properties.css3.CssVoiceDuration`.

use crate::properties::common::current_value;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "voice-duration";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let val = current_value(expression)?;
    match val.get_type() {
        types::CSS_TIME => val.get_checkable_value()?.check_positiveness(ac, NAME)?,
        types::CSS_IDENT
            if {
                let id = val.get_ident()?;
                CssIdent::is_css_wide(id) || CssIdent::get_ident("auto") == *id
            } => {}
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
    }
    expression.next();
    Ok(())
}
