//! Port of `org.w3c.css.properties.svg.colorprofile.CssRenderingIntent`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "rendering-intent";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &[
    "auto",
    "perceptual",
    "relative-colorimetric",
    "saturation",
    "absolute-colorimetric",
];

/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    let val = current_value(expression)?;
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    if val.get_type() != types::CSS_IDENT {
        return Err(value_error(&val, NAME));
    }
    let id = val.get_ident()?;
    if *id != CssIdent::get_ident("inherit") && get_allowed_ident(id).is_none() {
        return Err(value_error(&val, NAME));
    }
    expression.next();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rendering_intent_values() {
        let mut ac = ApplContext::default();
        for (s, ok) in [
            ("perceptual", true),
            ("inherit", true),
            ("initial", false),
            ("x", false),
        ] {
            let mut e = CssExpression::new();
            e.add_value(CssIdent::get_ident(s));
            assert_eq!(parse(&mut ac, &mut e, true).is_ok(), ok, "{s}");
        }
    }
}
