//! Port of `org.w3c.css.properties.css3.CssScrollbarGutter`.

use crate::properties::common::current_value;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, operator, types};

pub const NAME: &str = "scrollbar-gutter";

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let mut got_stable = false;
    let mut got_both_edges = false;
    if check && expression.get_count() > 2 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        let id = match val.get_type() {
            types::CSS_IDENT => Some(val.get_ident()?.clone()),
            _ => None,
        };
        match id {
            Some(id) if CssIdent::is_css_wide(&id) || CssIdent::get_ident("auto") == id => {
                if expression.get_count() > 1 {
                    return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
                }
            }
            Some(id) if CssIdent::get_ident("stable") == id && !got_stable => got_stable = true,
            Some(id) if CssIdent::get_ident("both-edges") == id && !got_both_edges => {
                got_both_edges = true
            }
            _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
        }
        if op != operator::SPACE {
            return Err(InvalidParam::new("operator", &[&val.to_string(), NAME]));
        }
        expression.next();
    }
    if got_both_edges && !got_stable {
        return Err(InvalidParam::new("value", &["both-edges", NAME]));
    }
    Ok(())
}
