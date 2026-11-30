//! Port of `org.w3c.css.properties.css3.CssCounterIncrement`.

use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, ValueError, types};

pub const NAME: &str = "counter-increment";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    parse_counter(ac, expression, NAME)
}

/// The constructor body shared by `CssCounterIncrement`, `CssCounterReset`
/// and `CssCounterSet` (identical in Java).
pub fn parse_counter(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<(), InvalidParam> {
    let mut intallowed = false;
    while !expression.end() {
        let val = expression
            .get_value()
            .cloned()
            .ok_or_else(|| ValueError::npe_get_type("val"))?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if CssIdent::get_ident("none") == *id || CssIdent::is_css_wide(id) {
                    if expression.get_count() > 1 {
                        return Err(InvalidParam::new("value", &[&val.to_string(), caller]));
                    }
                } else {
                    intallowed = true;
                }
            }
            types::CSS_NUMBER if intallowed => {
                intallowed = false;
                val.get_checkable_value()?.check_integer(ac, caller)?;
            }
            _ => return Err(InvalidParam::new("value", &[&val.to_string(), caller])),
        }
        if op != SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
        expression.next();
    }
    Ok(())
}
