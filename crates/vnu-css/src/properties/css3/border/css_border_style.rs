//! Port of `org.w3c.css.properties.css3.CssBorderStyle`.

use crate::properties::common::find_ident;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, CssValue, ValueError, types};

// helper ported early by batch ab
pub const ALLOWED_VALUES: &[&str] = &[
    "none", "hidden", "dotted", "dashed", "solid", "double", "groove", "ridge", "inset", "outset",
];

// helper ported early by batch ab
/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<CssIdent> {
    find_ident(ident, ALLOWED_VALUES).map(CssIdent::get_ident)
}

// helper ported early by batch ab
/// `parseBorderSideStyle(ac, expression, check, caller)`.
pub fn parse_border_side_style(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
    caller: &str,
) -> Result<CssValue, InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let val = expression
        .get_value()
        .cloned()
        .ok_or_else(|| ValueError::npe_get_type("val"))?;
    let ok = val.get_type() == types::CSS_IDENT && {
        let id = val.get_ident()?;
        CssIdent::is_css_wide(id) || get_allowed_ident(id).is_some()
    };
    if !ok {
        return Err(InvalidParam::new("value", &[&val.to_string(), caller]));
    }
    expression.next();
    Ok(val)
}

pub const NAME: &str = "border-style";

/// `new CssBorderStyle(ac, expression, check)`: one to four styles.
pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 4 {
        return Err(crate::properties::common::unrecognize());
    }
    let mut res = 0;
    let mut got_css_wide = false;
    while res < 4 && !expression.end() {
        let val = crate::properties::common::current_value(expression)?;
        let op = expression.get_operator();
        let ok = val.get_type() == types::CSS_IDENT && {
            let id = val.get_ident()?;
            if CssIdent::is_css_wide(id) {
                got_css_wide = true;
            }
            CssIdent::is_css_wide(id) || get_allowed_ident(id).is_some()
        };
        if !ok {
            return Err(crate::properties::common::value_error(&val, NAME));
        }
        res += 1;
        expression.next();
        if op != crate::values::operator::SPACE {
            return Err(crate::properties::common::operator_error(op));
        }
    }
    if (res > 1 && got_css_wide) || res == 0 {
        return Err(crate::properties::common::unrecognize());
    }
    Ok(())
}
