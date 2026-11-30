//! Port of `org.w3c.css.properties.css3.CssTransitionDuration`.

use crate::properties::common::current_value;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, operator::COMMA, types};

pub const NAME: &str = "transition-duration";

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    let mut nb_values = 0;
    let mut got_inherit = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            // `warnPositiveness` only warns.
            types::CSS_TIME => {}
            types::CSS_IDENT if CssIdent::is_css_wide(val.get_ident()?) => got_inherit = true,
            _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
        }
        nb_values += 1;
        expression.next();
        if !expression.end() && op != COMMA {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
    }
    if got_inherit && nb_values > 1 {
        return Err(InvalidParam::new("value", &["inherit", NAME]));
    }
    Ok(())
}
