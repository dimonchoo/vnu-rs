//! Port of `org.w3c.css.properties.css3.CssTransitionTimingFunction`.

use crate::properties::common::{find_ident, parse_comma_list};
use crate::properties::css3::animation::css_animation_timing_function::{
    self, TimingOwner, parse_timing_function,
};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, CssValue, types};

pub const NAME: &str = "transition-timing-function";

pub const ALLOWED_VALUES: &[&str] = css_animation_timing_function::ALLOWED_VALUES;

pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    parse_comma_list(expression, NAME, |val| match val.get_type() {
        types::CSS_FUNCTION => {
            parse_function_values(ac, val, NAME)?;
            Ok(true)
        }
        types::CSS_IDENT => Ok(get_allowed_ident(val.get_ident()?).is_some()),
        _ => Ok(false),
    })?;
    Ok(())
}

/// `parseFunctionValues`: checks a `steps()` or `cubic-bezier()` value.
pub fn parse_function_values(
    ac: &ApplContext,
    func: &CssValue,
    caller: &str,
) -> Result<CssValue, InvalidParam> {
    parse_timing_function(ac, func, caller, TimingOwner::Transition)
}
