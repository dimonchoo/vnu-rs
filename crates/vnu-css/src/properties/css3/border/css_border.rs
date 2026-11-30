//! Port of `org.w3c.css.properties.css3.CssBorder`.

use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, CssValue, types};

pub const NAME: &str = "border";

/// `CssBorder.SideValues`: what one `border-*` shorthand sets.
#[derive(Debug, Clone, Default)]
pub struct SideValues {
    pub width: Option<CssValue>,
    pub style: Option<CssValue>,
    pub color: Option<CssValue>,
}

/// `new CssBorder(ac, expression, check)`.
pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    parse_border_side(ac, expression, check, NAME)?;
    Ok(())
}

/// `new CssColor(ac, nex, false)` on a one-value expression.
fn parse_single_color(ac: &mut ApplContext, val: &CssValue) -> Result<(), InvalidParam> {
    let mut nex = CssExpression::new();
    nex.add_value(val.clone());
    crate::properties::css3::color::css_color::parse(ac, &mut nex, false)
}

/// `parseBorderSide(ac, expression, check, caller)`: `<line-width> ||
/// <line-style> || <color>`, shared by `border` and the side shorthands.
pub fn parse_border_side(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
    caller: &str,
) -> Result<SideValues, InvalidParam> {
    if check && expression.get_count() > 3 {
        return Err(unrecognize());
    }
    let mut values = SideValues::default();
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_NUMBER => {
                val.get_checkable_value()?.check_equals_zero(ac, caller)?;
                values.width = Some(val);
            }
            types::CSS_LENGTH => {
                val.get_checkable_value()?.check_positiveness(ac, caller)?;
                values.width = Some(val);
            }
            types::CSS_HASH_IDENT => {
                // `new CssColor().setShortRGBColor(ac, hash)`.
                parse_single_color(ac, &val)?;
                values.color = Some(val);
            }
            types::CSS_COLOR => values.color = Some(val),
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if CssIdent::get_ident("transparent") == *id {
                    values.color = Some(val);
                } else if CssIdent::is_css_wide(id) {
                    if expression.get_count() > 1 {
                        return Err(unrecognize());
                    }
                    values.width = Some(val.clone());
                    values.style = Some(val.clone());
                    values.color = Some(val);
                } else if super::css_border_width::get_allowed_ident(id).is_some() {
                    values.width = Some(val);
                } else if super::css_border_style::get_allowed_ident(id).is_some() {
                    values.style = Some(val);
                } else {
                    parse_single_color(ac, &val)?;
                    values.color = Some(val);
                }
            }
            types::CSS_FUNCTION => {
                parse_single_color(ac, &val)?;
                values.color = Some(val);
            }
            _ => return Err(value_error(&val, caller)),
        }
        expression.next();
        if op != SPACE {
            return Err(operator_error(op));
        }
    }
    Ok(values)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::{CssLength, CssNumber};

    fn ident(s: &str) -> CssValue {
        CssIdent::get_ident(s).into()
    }

    #[test]
    fn width_style_color() {
        let mut ac = ApplContext::default();
        let mut exp = CssExpression::new();
        exp.add_value(CssNumber::new());
        exp.add_value(ident("solid"));
        exp.add_value(ident("red"));
        let v = parse_border_side(&mut ac, &mut exp, true, NAME).unwrap();
        assert!(v.width.is_some() && v.style.is_some() && v.color.is_some());
    }

    #[test]
    fn too_many_values() {
        let mut ac = ApplContext::default();
        let mut exp = CssExpression::new();
        for _ in 0..4 {
            exp.add_value(CssLength::new());
        }
        assert_eq!(
            parse(&mut ac, &mut exp, true).unwrap_err().error_type,
            "unrecognize"
        );
    }

    #[test]
    fn css_wide_with_others() {
        let mut ac = ApplContext::default();
        let mut exp = CssExpression::new();
        exp.add_value(ident("inherit"));
        exp.add_value(ident("solid"));
        assert_eq!(
            parse(&mut ac, &mut exp, true).unwrap_err().error_type,
            "unrecognize"
        );
    }
}
