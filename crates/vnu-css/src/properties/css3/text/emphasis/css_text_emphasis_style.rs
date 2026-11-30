//! Port of `org.w3c.css.properties.css3.CssTextEmphasisStyle`.

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, operator::SPACE, types};

pub const NAME: &str = "text-emphasis-style";

pub const SHAPE_STYLE: &[&str] = &["filled", "open"];
pub const SHAPE_FORM: &[&str] = &["dot", "circle", "double-circle", "triangle", "sesame"];

/// `CssTextEmphasisStyle.getShapeStyle(ident)`.
pub fn get_shape_style(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, SHAPE_STYLE)
}

/// `CssTextEmphasisStyle.getShapeForm(ident)`.
pub fn get_shape_form(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, SHAPE_FORM)
}

/// `CssTextEmphasisStyle.getAllowedValue(ident)`: `none`, a shape style or
/// a shape form.
pub fn get_allowed_value(ident: &CssIdent) -> Option<&'static str> {
    if CssIdent::get_ident("none") == *ident {
        return Some("none");
    }
    get_shape_style(ident).or_else(|| get_shape_form(ident))
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let mut val = current_value(expression)?;
    let mut op = expression.get_operator();
    match val.get_type() {
        types::CSS_STRING => {
            // `s.toString()` keeps the quotes: one character plus two quotes.
            let s = val.get_string()?.to_string();
            if s.encode_utf16().count() != 3 {
                return Err(InvalidParam::new("value", &[&s, NAME]));
            }
            if check && expression.get_count() != 1 {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
        }
        types::CSS_IDENT => {
            let mut ident = val.get_ident()?.clone();
            if CssIdent::is_css_wide(&ident) || CssIdent::get_ident("none") == ident {
                if check && expression.get_count() != 1 {
                    return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
                }
            } else {
                let mut got_style = false;
                let mut got_form = false;
                let mut nbgot = 0;
                loop {
                    let mut matched = false;
                    if !got_style {
                        matched = get_shape_style(&ident).is_some();
                        got_style = matched;
                    }
                    if !matched && !got_form {
                        matched = get_shape_form(&ident).is_some();
                        got_form = matched;
                    }
                    if !matched {
                        return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
                    }
                    nbgot += 1;
                    if expression.get_remaining_count() == 1 || nbgot == 2 {
                        break;
                    }
                    if op != SPACE {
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
        }
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
    }
    expression.next();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::{CssString, CssValue};

    fn run(values: Vec<CssValue>, check: bool) -> Result<(), InvalidParam> {
        let mut e = CssExpression::new();
        for v in values {
            e.add_value(v);
        }
        parse(&mut ApplContext::default(), &mut e, check)
    }

    fn id(s: &str) -> CssValue {
        CssIdent::get_ident(s).into()
    }

    #[test]
    fn style_and_form() {
        assert!(run(vec![id("filled"), id("dot")], true).is_ok());
        assert!(run(vec![id("sesame"), id("open")], true).is_ok());
        assert!(run(vec![id("none")], true).is_ok());
        let e = run(vec![id("dot"), id("circle")], true).unwrap_err();
        assert_eq!(e.error_type, "value");
        assert!(run(vec![id("filled"), id("dot"), id("open")], true).is_err());
    }

    #[test]
    fn string_must_be_one_char() {
        assert!(run(vec![CssString::with_value("\"x\"").into()], true).is_ok());
        assert!(run(vec![CssString::with_value("\"xy\"").into()], true).is_err());
    }
}
