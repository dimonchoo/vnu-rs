//! Port of `org.w3c.css.properties.css3.CssTextDecorationSkipInk`.

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "text-decoration-skip-ink";

pub const ALLOWED_VALUES: &[&str] = &["auto", "none", "all"];

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let val = current_value(expression)?;
    if check && expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    match val.get_type() {
        types::CSS_IDENT
            if CssIdent::is_css_wide(val.get_ident()?)
                || find_ident(val.get_ident()?, ALLOWED_VALUES).is_some() => {}
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
    }
    expression.next();
    Ok(())
}
