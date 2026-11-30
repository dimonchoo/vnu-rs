//! Port of `org.w3c.css.properties.css3.CssColumnRule`.

use super::{css_column_rule_color, css_column_rule_style, css_column_rule_width};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, ValueError, types};

pub const NAME: &str = "column-rule";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let nb_val = expression.get_count();
    if check && nb_val > 3 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut rule_color = false;
    let mut rule_width = false;
    let mut rule_style = false;
    while !expression.end() {
        let val = expression
            .get_value()
            .cloned()
            .ok_or_else(|| ValueError::npe_get_type("val"))?;
        let op = expression.get_operator();
        if op != SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
        match val.get_type() {
            types::CSS_HASH_IDENT | types::CSS_FUNCTION | types::CSS_COLOR => {
                if rule_color {
                    return Err(InvalidParam::new("unrecognize", &[]));
                }
                css_column_rule_color::parse(ac, expression, false)?;
                rule_color = true;
            }
            types::CSS_NUMBER | types::CSS_LENGTH => {
                if rule_width {
                    return Err(InvalidParam::new("unrecognize", &[]));
                }
                css_column_rule_width::parse(ac, expression, false)?;
                rule_width = true;
            }
            types::CSS_IDENT => {
                if CssIdent::is_css_wide(val.get_ident()?) {
                    if nb_val > 1 {
                        return Err(InvalidParam::new("unrecognize", &[]));
                    }
                    expression.next();
                    continue;
                }
                if !rule_color && css_column_rule_color::parse(ac, expression, false).is_ok() {
                    rule_color = true;
                    continue;
                }
                if !rule_width && css_column_rule_width::parse(ac, expression, false).is_ok() {
                    rule_width = true;
                    continue;
                }
                if !rule_style && css_column_rule_style::parse(ac, expression, false).is_ok() {
                    rule_style = true;
                    continue;
                }
                let cur = expression
                    .get_value()
                    .map_or("null".to_string(), |v| v.to_string());
                return Err(InvalidParam::new("value", &[&cur, NAME]));
            }
            _ => {
                let cur = expression
                    .get_value()
                    .map_or("null".to_string(), |v| v.to_string());
                return Err(InvalidParam::new("value", &[&cur, NAME]));
            }
        }
    }
    Ok(())
}
