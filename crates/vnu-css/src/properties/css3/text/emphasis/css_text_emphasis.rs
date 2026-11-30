//! Port of `org.w3c.css.properties.css3.CssTextEmphasis`.

use crate::properties::common::current_value;
use crate::properties::css3::{css_color, css_text_emphasis_style};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, CssValue, operator::SPACE, types};

pub const NAME: &str = "text-emphasis";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 3 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut got_color = false;
    let mut style_exp: Option<CssExpression> = None;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        let mut style = val.get_type() == types::CSS_STRING;
        if val.get_type() == types::CSS_IDENT {
            let ident = val.get_ident()?;
            if CssIdent::is_css_wide(ident) {
                if expression.get_count() > 1 {
                    return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
                }
                expression.next();
                return Ok(());
            }
            style = css_text_emphasis_style::get_allowed_value(ident).is_some();
        }
        if style {
            style_exp
                .get_or_insert_with(CssExpression::new)
                .add_value(val);
            expression.next();
        } else {
            if got_color {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
            css_color::parse(ac, expression, false)?;
            got_color = gets_color(&val);
            if style_exp.is_some() && expression.get_remaining_count() != 0 && got_color {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
        }
        if op != SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
    }
    if let Some(mut style_exp) = style_exp {
        css_text_emphasis_style::parse(ac, &mut style_exp, check)?;
    }
    Ok(())
}

/// Whether `new CssColor(ac, expression, false).getColor()` is non-null
/// after a successful parse of `val`, a value that is not a CSS-wide
/// keyword: a hash or named color, or a parsed color that is not a `var()`.
fn gets_color(val: &CssValue) -> bool {
    match val.get_type() {
        types::CSS_HASH_IDENT | types::CSS_IDENT => true,
        types::CSS_COLOR => val.get_raw_type() == types::CSS_COLOR,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::CssString;

    fn id(s: &str) -> CssValue {
        CssIdent::get_ident(s).into()
    }

    fn run(values: Vec<CssValue>) -> Result<(), InvalidParam> {
        let mut e = CssExpression::new();
        for v in values {
            e.add_value(v);
        }
        parse(&mut ApplContext::default(), &mut e, true)
    }

    #[test]
    fn style_then_color() {
        assert!(run(vec![id("filled"), id("dot"), id("red")]).is_ok());
        assert!(run(vec![CssString::with_value("\"x\"").into(), id("red")]).is_ok());
        assert!(run(vec![id("inherit")]).is_ok());
        // A color before the end of the style.
        assert!(run(vec![id("filled"), id("red"), id("dot")]).is_err());
        assert!(run(vec![id("inherit"), id("dot")]).is_err());
    }
}
