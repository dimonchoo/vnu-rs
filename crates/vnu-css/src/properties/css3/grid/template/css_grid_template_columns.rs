//! Port of `org.w3c.css.properties.css3.CssGridTemplateColumns`.

use super::css_grid_template::parse_template_rows;
use crate::properties::common::{current_value, unrecognize};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "grid-template-columns";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    let val = current_value(expression)?;
    if val.get_type() == types::CSS_IDENT && CssIdent::is_css_wide(val.get_ident()?) {
        if expression.get_count() > 1 {
            return Err(unrecognize());
        }
        expression.next();
        return Ok(());
    }
    parse_template_rows(ac, expression, NAME)
}
