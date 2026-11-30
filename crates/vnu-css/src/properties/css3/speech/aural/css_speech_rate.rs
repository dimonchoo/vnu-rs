//! Port of `org.w3c.css.properties.css3.CssSpeechRate` (deprecated property;
//! the warning is dropped).

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "speech-rate";

pub const ALLOWED_VALUES: &[&str] = &[
    "x-slow", "slow", "medium", "fast", "x-fast", "faster", "slower",
];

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
        types::CSS_NUMBER => val
            .get_checkable_value()?
            .check_strict_positiveness(ac, NAME)?,
        types::CSS_IDENT
            if CssIdent::is_css_wide(val.get_ident()?)
                || find_ident(val.get_ident()?, ALLOWED_VALUES).is_some() => {}
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
    }
    expression.next();
    Ok(())
}
