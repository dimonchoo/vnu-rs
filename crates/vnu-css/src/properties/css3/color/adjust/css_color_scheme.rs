//! Port of `org.w3c.css.properties.css3.CssColorScheme`.

use crate::properties::common::find_ident;
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, ValueError, types};

pub const NAME: &str = "color-scheme";

const ALLOWED_VALUES: &[&str] = &["light", "dark"];

/// `getMatchingIdent(ident)`.
pub fn get_matching_ident(ident: &CssIdent) -> Option<CssIdent> {
    find_ident(ident, ALLOWED_VALUES).map(CssIdent::get_ident)
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    let mut got_light = false;
    let mut got_only = false;
    while !expression.end() {
        let val = expression
            .get_value()
            .cloned()
            .ok_or_else(|| ValueError::npe_get_type("val"))?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
        }
        let id = val.get_ident()?;
        if CssIdent::get_ident("inherit") == *id || CssIdent::get_ident("normal") == *id {
            if expression.get_count() > 1 {
                return Err(InvalidParam::new("unrecognize", &[]));
            }
        } else if CssIdent::get_ident("only") == *id {
            if got_only || expression.get_count() > 2 {
                return Err(InvalidParam::new("unrecognize", &[]));
            }
            got_only = true;
        } else if CssIdent::get_ident("light") == *id {
            got_light = true;
        }
        if op != SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
        expression.next();
    }
    if got_only && !got_light {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    Ok(())
}
