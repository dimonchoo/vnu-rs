//! Port of `org.w3c.css.properties.css3.CssScrollbarColor`.

use crate::properties::common::{current_value, find_ident, parse_color};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssColor, CssExpression, CssIdent, CssValue, operator, types};

pub const NAME: &str = "scrollbar-color";

pub const ALLOWED_VALUES: &[&str] = &["auto"];

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let val = current_value(expression)?;
    let op = expression.get_operator();
    // Number of colors kept in Java's `values` list.
    let mut values = 0;
    match val.get_type() {
        types::CSS_IDENT
            if CssIdent::is_css_wide(val.get_ident()?)
                || find_ident(val.get_ident()?, ALLOWED_VALUES).is_some() =>
        {
            if expression.get_count() != 1 {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
        }
        types::CSS_IDENT | types::CSS_HASH_IDENT | types::CSS_COLOR => {
            check_color(ac, &val)?;
            values += 1;
        }
        types::CSS_FUNCTION => parse_color(ac, expression, check, NAME)?,
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
    }
    expression.next();
    if !expression.end() {
        if op != operator::SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
        let val = current_value(expression)?;
        match val.get_type() {
            types::CSS_IDENT
                if CssIdent::is_css_wide(val.get_ident()?)
                    || find_ident(val.get_ident()?, ALLOWED_VALUES).is_some() =>
            {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
            types::CSS_IDENT | types::CSS_HASH_IDENT | types::CSS_COLOR => check_color(ac, &val)?,
            types::CSS_FUNCTION => parse_color(ac, expression, check, NAME)?,
            _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
        }
        expression.next();
    } else if values != 0 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    Ok(())
}

/// A color of the list: Java checks a name with `new CssColor(ac, name)`,
/// whose error it reports as a value error, and a hash with
/// `setShortRGBColor`.
fn check_color(ac: &ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
    match val.get_type() {
        types::CSS_IDENT => CssColor::with_ident(&val.get_ident()?.to_string(), ac)
            .map(|_| ())
            .map_err(|_| InvalidParam::new("value", &[&val.to_string(), NAME])),
        types::CSS_HASH_IDENT => {
            CssColor::new().set_short_rgb_color(&val.get_hash_ident()?.to_string(), ac)
        }
        _ => Ok(()),
    }
}
