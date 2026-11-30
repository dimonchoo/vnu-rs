//! Port of `org.w3c.css.properties.css3.CssColumnRuleColor`.

use crate::properties::common::parse_color;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, ValueError, types};

pub const NAME: &str = "column-rule-color";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let val = expression
        .get_value()
        .cloned()
        .ok_or_else(|| ValueError::npe_get_type("val"))?;
    if check && expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    if val.get_type() == types::CSS_IDENT && CssIdent::is_css_wide(val.get_ident()?) {
        expression.next();
        return Ok(());
    }
    parse_color(ac, expression, check, NAME)
}
