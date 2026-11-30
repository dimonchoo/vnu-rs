//! Port of `org.w3c.css.properties.css3.CssCueBefore`.

use crate::properties::css3::speech::css_cue::check_cue_value;
use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub const NAME: &str = "cue-before";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let value = check_cue_value(ac, expression, NAME)?;
    if !expression.end() {
        return Err(InvalidParam::new("value", &[&value, NAME]));
    }
    Ok(())
}
