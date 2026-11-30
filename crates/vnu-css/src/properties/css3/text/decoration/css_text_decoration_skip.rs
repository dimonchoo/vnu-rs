//! Port of `org.w3c.css.properties.css3.CssTextDecorationSkip`.

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, operator, types};

pub const NAME: &str = "text-decoration-skip";

pub const ALLOWED_VALUES: &[&str] = &["edges", "spaces", "ink", "objects"];

/// `CssTextDecorationSkip.getAllowedValue(ident)`.
pub fn get_allowed_value(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 4 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut val = current_value(expression)?;
    let mut op = expression.get_operator();
    if val.get_type() != types::CSS_IDENT {
        return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
    }
    let mut ident = val.get_ident()?.clone();
    if CssIdent::is_css_wide(&ident) || CssIdent::get_ident("none") == ident {
        if check && expression.get_count() != 1 {
            return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
        }
    } else {
        // Which of edges, spaces, ink and objects were seen.
        let mut got = [false; 4];
        let mut nbgot = 0;
        loop {
            match ALLOWED_VALUES
                .iter()
                .position(|s| CssIdent::get_ident(s) == ident)
            {
                Some(i) if !got[i] => got[i] = true,
                _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
            }
            nbgot += 1;
            if expression.get_remaining_count() == 1 || (!check && nbgot == 4) {
                break;
            }
            if op != operator::SPACE {
                return Err(InvalidParam::new("operator", &[&op.to_string()]));
            }
            expression.next();
            val = current_value(expression)?;
            op = expression.get_operator();
            if val.get_type() != types::CSS_IDENT {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
            ident = val.get_ident()?.clone();
            if expression.end() {
                break;
            }
        }
    }
    expression.next();
    Ok(())
}
