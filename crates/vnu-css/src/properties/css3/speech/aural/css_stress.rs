//! Port of `org.w3c.css.properties.css3.CssStress` (deprecated property; the
//! warning is dropped).

use crate::properties::common::current_value;
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssCheckableValue, CssExpression, CssIdent, types};

pub const NAME: &str = "stress";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    let val = current_value(expression)?;
    match val.get_type() {
        types::CSS_NUMBER => {
            let n = val.get_number()?;
            n.check_positiveness(ac, NAME)?;
            n.check_lower_equal_than(ac, 100.0)?;
        }
        types::CSS_IDENT if CssIdent::is_css_wide(val.get_ident()?) => {}
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
    }
    expression.next();
    Ok(())
}
