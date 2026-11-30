//! Port of `org.w3c.css.properties.css3.CssTextDecorationThickness`.

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

/// `getPropertyName()`. The Java class extends `CssTextDecorationStyle`, so
/// its messages say "text-decoration-style" (checked against the oracle);
/// the registry still needs the key "text-decoration-thickness".
pub const NAME: &str = "text-decoration-style";

pub const ALLOWED_VALUES: &[&str] = &["auto", "from-font"];

/// `CssTextDecorationThickness.getMatchingIdent(ident)`.
pub fn get_matching_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let val = current_value(expression)?;
    if check && expression.get_count() > 1 {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    match val.get_type() {
        types::CSS_NUMBER | types::CSS_LENGTH | types::CSS_PERCENTAGE => {
            if val.get_type() == types::CSS_NUMBER {
                val.get_number()?.get_length()?;
            }
            val.get_checkable_value()?.check_positiveness(ac, NAME)?;
        }
        types::CSS_IDENT
            if CssIdent::is_css_wide(val.get_ident()?)
                || get_matching_ident(val.get_ident()?).is_some() => {}
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
    }
    expression.next();
    Ok(())
}
