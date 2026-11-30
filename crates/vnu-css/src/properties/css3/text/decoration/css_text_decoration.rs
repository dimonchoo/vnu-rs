//! Port of `org.w3c.css.properties.css3.CssTextDecoration`.

use super::{css_text_decoration_line, css_text_decoration_style, css_text_decoration_thickness};
use crate::properties::common::{current_value, parse_color};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, CssValue, operator, types};

pub const NAME: &str = "text-decoration";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > css_text_decoration_line::MULTIPLE_ALLOWED_VALUES.len() + 3
    {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut got_style = false;
    let mut got_color = false;
    let mut got_thickness = false;
    let mut lin_exp: Option<CssExpression> = None;
    let mut state = 0;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            match val.get_type() {
                types::CSS_NUMBER | types::CSS_PERCENTAGE | types::CSS_LENGTH => {
                    if got_thickness {
                        return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
                    }
                    // Java catches every `Exception` here.
                    let mut thi_exp = CssExpression::new();
                    thi_exp.add_value(val.clone());
                    if css_text_decoration_thickness::parse(ac, &mut thi_exp, check).is_err() {
                        return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
                    }
                    got_thickness = true;
                    expression.next();
                }
                _ => {
                    if got_color {
                        return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
                    }
                    crate::properties::css3::color::css_color::parse(ac, expression, false)?;
                    got_color = keeps_color(&val);
                }
            }
            state *= 2;
        } else {
            let ident = val.get_ident()?.clone();
            if CssIdent::is_css_wide(&ident) {
                if check && expression.get_count() != 1 {
                    return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
                }
                expression.next();
            } else {
                let mut matched = false;
                if !got_style && css_text_decoration_style::get_matching_ident(&ident).is_some() {
                    got_style = true;
                    matched = true;
                    state *= 2;
                    expression.next();
                }
                if !matched
                    && !got_thickness
                    && css_text_decoration_thickness::get_matching_ident(&ident).is_some()
                {
                    got_thickness = true;
                    matched = true;
                    state *= 2;
                    expression.next();
                }
                if !matched
                    && state <= 1
                    && css_text_decoration_line::get_allowed_value(&ident).is_some()
                {
                    state = 1;
                    matched = true;
                    lin_exp
                        .get_or_insert_with(CssExpression::new)
                        .add_value(val.clone());
                    expression.next();
                }
                if !matched && !got_color {
                    parse_color(ac, expression, false, NAME)?;
                    // An ident color always sets `colValue`.
                    got_color = true;
                    state *= 2;
                } else if !matched {
                    return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
                }
            }
        }
        if op != operator::SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
    }
    if let Some(mut lin_exp) = lin_exp {
        css_text_decoration_line::parse(ac, &mut lin_exp, check)?;
    }
    Ok(())
}

/// Whether `new CssColor(ac, expression, false).getColor()` is non-null
/// after a successful parse of the non-ident `val`: a hash color, or a
/// parsed color that is not a `var()`.
fn keeps_color(val: &CssValue) -> bool {
    match val.get_type() {
        types::CSS_HASH_IDENT => true,
        types::CSS_COLOR => val.get_raw_type() == types::CSS_COLOR,
        _ => false,
    }
}
