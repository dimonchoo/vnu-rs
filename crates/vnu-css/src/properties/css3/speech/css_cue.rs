//! Port of `org.w3c.css.properties.css3.CssCue`.

use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, ValueError, types};

pub const NAME: &str = "cue";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 4 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    check_cue_value(ac, expression, NAME)?;
    if expression.end() {
        return Ok(());
    }
    let op = expression.get_operator();
    if op != SPACE {
        return Err(InvalidParam::new("operator", &[&op.to_string()]));
    }
    let after = check_cue_value(ac, expression, NAME)?;
    // Java's `value == inherit` test cannot fire: `check_cue_value` already
    // rejects a CSS-wide keyword among several values.
    if !expression.end() {
        return Err(InvalidParam::new("value", &[&after, NAME]));
    }
    Ok(())
}

/// `checkCueValue(ac, expression, caller)`. Returns the parsed value's
/// string form (`url volume` for a pair), which callers print in errors.
pub fn check_cue_value(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<String, InvalidParam> {
    let val = expression
        .get_value()
        .cloned()
        .ok_or_else(|| ValueError::npe_get_type("val"))?;
    let op = expression.get_operator();
    match val.get_type() {
        types::CSS_URL => {
            if expression.get_remaining_count() > 1 {
                let vnext = expression
                    .get_next_value()
                    .cloned()
                    .ok_or_else(|| ValueError::npe_get_type("vnext"))?;
                if vnext.get_type() == types::CSS_VOLUME {
                    if op != SPACE {
                        return Err(InvalidParam::new("operator", &[&op.to_string()]));
                    }
                    expression.next();
                    expression.next();
                    return Ok(format!("{val} {vnext}"));
                }
            }
            expression.next();
            Ok(val.to_string())
        }
        types::CSS_IDENT if CssIdent::is_css_wide(val.get_ident()?) => {
            if expression.get_count() > 1 {
                return Err(InvalidParam::new("value", &[&val.to_string(), caller]));
            }
            expression.next();
            Ok(val.to_string())
        }
        types::CSS_IDENT if CssIdent::get_ident("none") == *val.get_ident()? => {
            expression.next();
            Ok(val.to_string())
        }
        _ => Err(InvalidParam::new("value", &[&val.to_string(), caller])),
    }
}
