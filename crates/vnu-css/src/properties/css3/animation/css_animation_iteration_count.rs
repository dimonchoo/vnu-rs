//! Port of `org.w3c.css.properties.css3.CssAnimationIterationCount`.

use crate::properties::common::parse_comma_list;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "animation-iteration-count";

pub const INFINITE: &str = "infinite";

pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    (CssIdent::get_ident(INFINITE) == *ident).then_some(INFINITE)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    parse_comma_list(expression, NAME, |val| match val.get_type() {
        types::CSS_NUMBER => {
            val.get_checkable_value()?.check_positiveness(ac, NAME)?;
            Ok(true)
        }
        types::CSS_IDENT => Ok(get_allowed_ident(val.get_ident()?).is_some()),
        _ => Ok(false),
    })?;
    Ok(())
}
