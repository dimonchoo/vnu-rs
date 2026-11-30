//! Port of `org.w3c.css.properties.css3.CssOutline`.

use crate::properties::common::current_value;
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, CssValue, types};

pub const NAME: &str = "outline";

/// Runs a longhand parser on a one-value expression, like Java's
/// `new CssOutlineColor(ac, ex, check)` on a fresh `CssExpression`.
fn sub_parse(
    ac: &mut ApplContext,
    val: &CssValue,
    check: bool,
    f: fn(&mut ApplContext, &mut CssExpression, bool) -> Result<(), InvalidParam>,
) -> Result<(), InvalidParam> {
    let mut ex = CssExpression::new();
    ex.add_value(val.clone());
    f(ac, &mut ex, check)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 3 {
        return Err(unrecognize());
    }
    let (mut got_color, mut got_width, mut got_style) = (false, false, false);
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_FUNCTION | types::CSS_HASH_IDENT | types::CSS_COLOR if !got_color => {
                sub_parse(ac, &val, check, super::css_outline_color::parse)?;
                got_color = true;
            }
            types::CSS_NUMBER | types::CSS_LENGTH if !got_width => {
                sub_parse(ac, &val, check, super::css_outline_width::parse)?;
                got_width = true;
            }
            types::CSS_IDENT => {
                let ident = val.get_ident()?;
                if CssIdent::is_css_wide(ident) {
                    if expression.get_count() != 1 {
                        return Err(value_error(&val, NAME));
                    }
                } else if !got_style
                    && super::css_outline_style::get_matching_ident(ident).is_some()
                {
                    got_style = true;
                } else if !got_width
                    && crate::properties::css3::border::css_border_width::get_allowed_ident(ident)
                        .is_some()
                {
                    got_width = true;
                } else if !got_color {
                    if super::css_outline_color::get_matching_ident(ident).is_none() {
                        sub_parse(ac, &val, check, super::css_outline_color::parse)?;
                    }
                    got_color = true;
                } else {
                    return Err(value_error(&val, NAME));
                }
            }
            _ => return Err(value_error(&val, NAME)),
        }
        expression.next();
        if op != SPACE {
            return Err(operator_error(op));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::CssLength;

    fn expr(vals: Vec<CssValue>) -> CssExpression {
        let mut e = CssExpression::new();
        for v in vals {
            e.add_value(v);
        }
        e.starts();
        e
    }

    fn id(s: &str) -> CssValue {
        CssIdent::get_ident(s).into()
    }

    #[test]
    fn outline_slots() {
        let mut ac = ApplContext::default();
        let mut e = expr(vec![id("thin"), id("dotted"), id("invert")]);
        assert!(parse(&mut ac, &mut e, true).is_ok());
        let mut e = expr(vec![id("inherit"), id("dotted")]);
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "value"
        );
        let mut e = expr(vec![CssLength::new().into(), CssLength::new().into()]);
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "value"
        );
        let mut e = expr(vec![id("invert"), id("invert")]);
        assert_eq!(
            parse(&mut ac, &mut e, true).unwrap_err().error_type,
            "value"
        );
    }
}
