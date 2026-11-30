//! Port of `org.w3c.css.properties.css3.CssRubyAlign`.

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "ruby-align";

/// `CssRubyAlign.allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["start", "center", "space-between", "space-around"];

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let val = current_value(expression)?;
    if val.get_type() != types::CSS_IDENT {
        return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
    }
    let id = val.get_ident()?;
    if !CssIdent::is_css_wide(id) && find_ident(id, ALLOWED_VALUES).is_none() {
        return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
    }
    expression.next();
    Ok(())
}
