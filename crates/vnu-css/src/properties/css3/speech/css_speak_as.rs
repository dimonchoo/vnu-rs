//! Port of `org.w3c.css.properties.css3.CssSpeakAs`.

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, operator, types};

pub const NAME: &str = "speak-as";

pub const PUNCTUATION_VALUES: &[&str] = &["literal-punctuation", "no-punctuation"];

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 3 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut spell = false;
    let mut digits = false;
    let mut punct = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        let id = match val.get_type() {
            types::CSS_IDENT => Some(val.get_ident()?.clone()),
            _ => None,
        };
        match id {
            Some(id) if CssIdent::is_css_wide(&id) || CssIdent::get_ident("normal") == id => {
                if expression.get_count() > 1 {
                    return Err(InvalidParam::new("unrecognize", &[]));
                }
            }
            Some(id) if !spell && CssIdent::get_ident("spell-out") == id => spell = true,
            Some(id) if !digits && CssIdent::get_ident("digits") == id => digits = true,
            Some(id) if !punct && find_ident(&id, PUNCTUATION_VALUES).is_some() => punct = true,
            _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
        }
        if op != operator::SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
        expression.next();
    }
    Ok(())
}
