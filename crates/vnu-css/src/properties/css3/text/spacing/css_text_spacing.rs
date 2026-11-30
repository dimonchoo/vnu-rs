//! Port of `org.w3c.css.properties.css3.CssTextSpacing`.

use super::{css_text_autospace, css_text_spacing_trim};
use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, operator::SPACE, types};

pub const NAME: &str = "text-spacing";

pub const ALLOWED_VALUES: &[&str] = &["none", "auto"];

/// `CssTextSpacing.getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    let mut spacexp: Option<CssExpression> = None;
    let mut has_trim = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
        }
        let id = val.get_ident()?;
        if CssIdent::is_css_wide(id) || get_allowed_ident(id).is_some() {
            if expression.get_count() > 1 {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
        } else if css_text_spacing_trim::get_spacing_trim_ident(id).is_some() {
            if has_trim {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
            has_trim = true;
        } else if css_text_autospace::get_autospace_ident(id).is_some() {
            let exp = spacexp.get_or_insert_with(CssExpression::new);
            exp.add_value(val.clone());
            exp.set_operator(op);
        } else {
            return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
        }
        if op != SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string(), NAME]));
        }
        expression.next();
    }
    if let Some(mut exp) = spacexp {
        css_text_autospace::check_auto_space(ac, &mut exp, NAME)?;
    }
    Ok(())
}
