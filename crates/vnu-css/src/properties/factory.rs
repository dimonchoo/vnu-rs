//! `CssFouffa.handleDeclaration` and `CssPropertyFactory.createProperty` for
//! the `css3svg` profile, with vendor extensions, CSS hacks and CSS variables
//! treated as warnings (which v.Nu does not report).

use super::registry;
use crate::util::{ApplContext, InvalidParam, messages};
use crate::values::{CssExpression, CssIdent, types};

/// Check the declaration `property: expression`. `lookup_prefix` is
/// `AtRule.lookupPrefix()` of the enclosing at-rule (`font-face`, `page`,
/// ...), or `None` when it is empty (style rules, `@media`, `@supports`,
/// `@layer`, `@scope`, `@keyframes`). `Ok` covers both a valid declaration
/// and one that only gets a warning.
///
/// An `Err` whose `error_type` starts with `java.` stands for a Java runtime
/// exception: `handleDeclaration` turns it into an `InvalidParamException`
/// without a message, which v.Nu drops.
pub fn handle_declaration(
    ac: &mut ApplContext,
    lookup_prefix: Option<&str>,
    property: &str,
    expression: &mut CssExpression,
) -> Result<(), InvalidParam> {
    // `CssCustomProperty` accepts any value; it is registered early in the
    // style sheet, so the `var()`s after it resolve. It takes the
    // expression: nothing reads it after a valid declaration.
    if property.starts_with("--") {
        ac.custom_properties
            .insert(property.to_string(), std::mem::take(expression));
        return Ok(());
    }
    if expression
        .get_last_value()
        .is_some_and(|v| v.has_backslash9_hack())
    {
        expression.mark_css_hack();
    }
    create_property(ac, lookup_prefix, property, expression)
}

fn create_property(
    ac: &mut ApplContext,
    lookup_prefix: Option<&str>,
    property: &str,
    expression: &mut CssExpression,
) -> Result<(), InvalidParam> {
    // `isVendorExtension`: a warning.
    if property.starts_with(['-', '_']) {
        return Ok(());
    }
    // `setClassName`: every at-rule is strict about its prefixed lookup.
    let mut catchall = false;
    let entry = match lookup_prefix {
        Some(prefix) => {
            let entry = registry::lookup(&format!("@{prefix}.{property}"));
            if entry.is_none() {
                catchall = true;
                registry::lookup(&format!("@{prefix}.*catchall*"))
            } else {
                entry
            }
        }
        None => registry::lookup(property),
    };
    let Some(parse) = entry else {
        return Err(no_existence(property));
    };
    // A vendor extension or a CSS hack in the value: a warning.
    if expression.has_vendor_extensions() || expression.has_css_hack() {
        return Ok(());
    }
    if expression.get_count() == 1
        && let Some(v) = expression.get_value()
        && v.get_raw_type() == types::CSS_IDENT
        && v.get_ident().is_ok_and(CssIdent::is_css_wide)
    {
        expression.next();
        return Ok(());
    }
    let result = if catchall {
        crate::properties::css3::fontfeaturevalues::css_catchall_property::parse_named(
            ac, property, expression, true,
        )
    } else {
        parse(ac, expression, true)
    };
    match result {
        // With a `var()` in the value the failure is a `css-variable` warning.
        Err(_) if expression.has_css_variable() => Ok(()),
        r => r,
    }
}

/// The property is not in `css3svg`: `noexistence` when another profile has
/// it, else `noexistence-at-all`.
fn no_existence(property: &str) -> InvalidParam {
    match registry::other_profiles(property) {
        Some(profiles) => {
            let spec = messages::get_string("css3svg").unwrap_or("null");
            InvalidParam::new("noexistence", &[property, spec, profiles])
        }
        None => InvalidParam::new("noexistence-at-all", &[property]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::{CssIdent, CssLength, CssValue};

    fn ident_expr(s: &str) -> CssExpression {
        let mut e = CssExpression::new();
        e.add_value(CssIdent::with_value(s));
        e
    }

    #[test]
    fn unknown_properties() {
        let mut ac = ApplContext::default();
        let err = handle_declaration(&mut ac, None, "colour", &mut ident_expr("red")).unwrap_err();
        assert_eq!(err.message, "Property \u{201c}colour\u{201d} doesn't exist");
        let err = handle_declaration(&mut ac, None, "marker-offset", &mut ident_expr("auto"))
            .unwrap_err();
        assert_eq!(
            err.message,
            "Property \u{201c}marker-offset\u{201d} doesn't exist in \u{201c}CSS Level 3 + SVG\u{201d} \
             but exists in \u{201c}[css2]\u{201d}"
        );
        let err = handle_declaration(&mut ac, Some("font-face"), "color", &mut ident_expr("red"))
            .unwrap_err();
        assert!(
            err.message.contains("[css1, css2, css21, css3]"),
            "{}",
            err.message
        );
    }

    #[test]
    fn accepted_declarations() {
        let mut ac = ApplContext::default();
        for (prefix, name) in [(None, "--x"), (None, "-webkit-foo"), (None, "color")] {
            let mut e = ident_expr("inherit");
            assert!(handle_declaration(&mut ac, prefix, name, &mut e).is_ok());
        }
        let mut e = ident_expr("inherit");
        handle_declaration(&mut ac, None, "color", &mut e).unwrap();
        assert!(e.end());
    }

    fn length(s: &str) -> CssValue {
        let mut l = CssLength::new();
        l.set(s, &ApplContext::default()).unwrap();
        l.into()
    }

    fn expr(vals: Vec<CssValue>) -> CssExpression {
        let mut e = CssExpression::new();
        for v in vals {
            e.add_value(v);
        }
        e
    }

    // Messages as the Java validator reports them.
    #[test]
    fn values_are_checked() {
        let mut ac = ApplContext::default();
        let ident = |s: &str| CssValue::from(CssIdent::with_value(s));
        let mut e = expr(vec![length("1px"), ident("foo"), ident("bar")]);
        let err = handle_declaration(&mut ac, None, "border", &mut e).unwrap_err();
        assert_eq!(
            err.message,
            "\u{201c}foo\u{201d} is not a \u{201c}color\u{201d} value"
        );
        let mut e = expr(vec![length("-1px")]);
        let err = handle_declaration(&mut ac, None, "row-gap", &mut e).unwrap_err();
        assert_eq!(
            err.message,
            "\u{201c}-1px\u{201d} negative values are not allowed"
        );
        let mut e = expr(vec![length("1px"), length("2px")]);
        let err = handle_declaration(&mut ac, None, "grid-row-gap", &mut e).unwrap_err();
        assert_eq!(err.message, "Too many values or values are not recognized");
        let mut e = expr(vec![ident("crop"), ident("crop")]);
        let err = handle_declaration(&mut ac, Some("page"), "marks", &mut e).unwrap_err();
        assert_eq!(
            err.message,
            "\u{201c}crop\u{201d} is not a \u{201c}marks\u{201d} value"
        );
    }

    // `CSS3Properties` maps it to `org.w4c...` (sic): the class never loads.
    #[test]
    fn font_width_is_a_runtime_error() {
        let mut ac = ApplContext::default();
        let mut e = ident_expr("condensed");
        let err = handle_declaration(&mut ac, None, "font-width", &mut e).unwrap_err();
        assert!(err.is_java_runtime());
    }
}
