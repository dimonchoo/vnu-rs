//! Port of `org.w3c.css.properties.css3.CssTextEmphasisPosition`.

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, operator::SPACE, types};

pub const NAME: &str = "text-emphasis-position";

pub const VERT_VALUES: &[&str] = &["over", "under"];
pub const HORI_VALUES: &[&str] = &["right", "left"];

/// `CssTextEmphasisPosition.getVerticalValues(ident)`.
pub fn get_vertical_values(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, VERT_VALUES)
}

/// `CssTextEmphasisPosition.getHorizontalValues(ident)`.
pub fn get_horizontal_values(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, HORI_VALUES)
}

/// `CssTextEmphasisPosition.getAllowedValue(ident)`.
pub fn get_allowed_value(ident: &CssIdent) -> Option<&'static str> {
    get_vertical_values(ident).or_else(|| get_horizontal_values(ident))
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
    if val.get_type() != types::CSS_IDENT {
        return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
    }
    let mut ident = val.get_ident()?.clone();
    if CssIdent::is_css_wide(&ident) {
        if check && expression.get_count() != 1 {
            return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
        }
    } else {
        let mut v_value = None;
        let mut h_value = None;
        let mut nbgot = 0;
        loop {
            let mut matched = false;
            if v_value.is_none() {
                v_value = get_vertical_values(&ident);
                matched = v_value.is_some();
            }
            if !matched && h_value.is_none() {
                h_value = get_horizontal_values(&ident);
                matched = h_value.is_some();
            }
            if !matched {
                return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
            }
            nbgot += 1;
            if expression.get_remaining_count() == 1 || (!check && nbgot == 2) {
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
        if h_value.is_none() || v_value.is_none() {
            return Err(InvalidParam::new("value", &[&expression.to_string(), NAME]));
        }
    }
    expression.next();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::CssValue;

    fn run(values: &[&str], check: bool) -> Result<(), InvalidParam> {
        let mut e = CssExpression::new();
        for v in values {
            e.add_value(CssValue::from(CssIdent::get_ident(v)));
        }
        parse(&mut ApplContext::default(), &mut e, check)
    }

    #[test]
    fn needs_both_axes() {
        assert!(run(&["over", "right"], true).is_ok());
        assert!(run(&["left", "under"], true).is_ok());
        assert!(run(&["inherit"], true).is_ok());
        assert_eq!(run(&["over"], true).unwrap_err().error_type, "value");
        assert_eq!(
            run(&["over", "under"], true).unwrap_err().error_type,
            "value"
        );
    }
}
