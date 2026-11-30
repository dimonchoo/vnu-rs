//! Port of `org.w3c.css.properties.css3.CssTransformOrigin`.

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, CssValue, operator::SPACE, types};

pub const NAME: &str = "transform-origin";

const ALLOWED_VALUES: &[&str] = &["top", "bottom", "left", "right", "center"];

pub fn get_matching_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

fn is_vertical_ident(ident: &CssIdent) -> bool {
    CssIdent::get_ident("top") == *ident || CssIdent::get_ident("bottom") == *ident
}

fn is_horizontal_ident(ident: &CssIdent) -> bool {
    CssIdent::get_ident("left") == *ident || CssIdent::get_ident("right") == *ident
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 3 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut values = Vec::new();
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() == types::CSS_IDENT && CssIdent::is_css_wide(val.get_ident()?) {
            if expression.get_count() > 1 {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
            expression.next();
            return Ok(());
        }
        values.push(val);
        expression.next();
        if op != SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
    }
    check_values(ac, &values)
}

fn check_values(ac: &mut ApplContext, values: &[CssValue]) -> Result<(), InvalidParam> {
    let nb_values = values.len();
    if nb_values > 3 || nb_values == 0 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut nb_keyword = 0;
    for v in values {
        match v.get_type() {
            types::CSS_NUMBER => v.get_checkable_value()?.check_equals_zero(ac, NAME)?,
            types::CSS_LENGTH | types::CSS_PERCENTAGE => {}
            types::CSS_IDENT => nb_keyword += 1,
            _ => return Err(InvalidParam::new("value", &[&v.to_string(), NAME])),
        }
    }
    if nb_keyword > 0 && nb_values >= 2 {
        let mut got_horizontal = false;
        let mut got_vertical = false;
        let v = &values[0];
        if v.get_type() == types::CSS_IDENT {
            let id = v.get_ident()?;
            got_horizontal = is_horizontal_ident(id);
            if !got_horizontal {
                got_vertical = is_vertical_ident(id);
            }
        }
        let v = &values[1];
        if v.get_type() == types::CSS_IDENT {
            let id = v.get_ident()?;
            if (got_horizontal && is_horizontal_ident(id))
                || (got_vertical && is_vertical_ident(id))
            {
                return Err(InvalidParam::new("value", &[&id.to_string(), NAME]));
            }
        } else if got_vertical {
            return Err(InvalidParam::new("value", &[&v.to_string(), NAME]));
        }
    }
    if nb_values == 3 {
        let v = &values[2];
        if v.get_type() != types::CSS_LENGTH && v.get_type() != types::CSS_NUMBER {
            return Err(InvalidParam::new("value", &[&v.to_string(), NAME]));
        }
    }
    Ok(())
}
