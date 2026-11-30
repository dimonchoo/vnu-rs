//! `org.w3c.css.atrules.css.supports.SupportsFeature`: one condition of
//! `@supports`.
//!
//! Java keeps the `CssProperty`, `CssSelectors`, `CssIdent` and `CssValue`;
//! here each is kept as the text Java prints for it.

use std::fmt;

use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssValue};

/// `CssSrc.allowed_font_format`.
const FONT_FORMATS: &[&str] = &[
    "woff",
    "truetype",
    "opentype",
    "woff2",
    "embedded-opentype",
    "collection",
    "svg",
];

/// `CssSrc.isSingleTech`: the font, font feature and color font
/// technologies.
const FONT_TECHS: &[&str] = &[
    "variations",
    "palettes",
    "incremental",
    "features-opentype",
    "features-aat",
    "features-graphite",
    "color-COLRv0",
    "color-COLRv1",
    "color-SVG",
    "color-sbix",
    "color-CBDT",
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SupportsFeature {
    pub and: bool,
    pub not: bool,
    pub or: bool,
    /// `(property.getPropertyName(), property.toString())`.
    pub property: Option<(String, String)>,
    /// `selectors.toString()`.
    pub selectors: Option<String>,
    /// `atrule.toString()`.
    pub atrule: Option<String>,
    /// `value.toString()`, set by `set_value`.
    pub value: Option<String>,
    pub features: Option<Vec<SupportsFeature>>,
}

impl SupportsFeature {
    pub fn new() -> SupportsFeature {
        SupportsFeature::default()
    }

    pub fn set_and(&mut self, and: bool) {
        self.and = and;
    }

    pub fn get_and(&self) -> bool {
        self.and
    }

    pub fn set_or(&mut self, or: bool) {
        self.or = or;
    }

    pub fn get_or(&self) -> bool {
        self.or
    }

    pub fn set_not(&mut self, not: bool) {
        self.not = not;
    }

    pub fn get_not(&self) -> bool {
        self.not
    }

    /// `setProperty(property)`: its name and its `toString()`.
    pub fn set_property(&mut self, name: &str, text: &str) {
        self.property = Some((name.to_string(), text.to_string()));
    }

    /// `setSelectors(selectors)`: its `toString()`.
    pub fn set_selectors(&mut self, selectors: &str) {
        self.selectors = Some(selectors.to_string());
    }

    /// `setAtRule(atrule)`: the ident's `toString()`.
    pub fn set_at_rule(&mut self, atrule: &str) {
        self.atrule = Some(atrule.to_string());
    }

    /// `setValue(ac, value)`: `font-tech(...)` or `font-format(...)`.
    pub fn set_value(&mut self, _ac: &ApplContext, value: &CssValue) -> Result<(), InvalidParam> {
        let CssValue::Function(f) = value else {
            return Err(InvalidParam::new(
                "value",
                &[&value.to_string(), &self.to_string()],
            ));
        };
        match f.get_name() {
            "font-tech" => self.parse_font_item(f.get_parameters(), FONT_TECHS, false)?,
            "font-format" => self.parse_font_item(f.get_parameters(), FONT_FORMATS, true)?,
            _ => {
                return Err(InvalidParam::new(
                    "value",
                    &[&value.to_string(), &self.to_string()],
                ));
            }
        }
        self.value = Some(value.to_string());
        Ok(())
    }

    /// `parseFontTech` and `parseFontFormat`: one ident from `allowed`, or
    /// any string for `font-format`.
    fn parse_font_item(
        &self,
        expression: &CssExpression,
        allowed: &[&str],
        allow_string: bool,
    ) -> Result<(), InvalidParam> {
        if expression.get_count() != 1 {
            return Err(InvalidParam::new("unrecognize", &[]));
        }
        let Some(val) = expression.get_value() else {
            return Err(InvalidParam::new("unrecognize", &[]));
        };
        let ok = match val {
            CssValue::String(_) => allow_string,
            CssValue::Ident(id) => allowed.iter().any(|a| id.get().eq_ignore_ascii_case(a)),
            _ => false,
        };
        if !ok {
            return Err(InvalidParam::new(
                "value",
                &[&val.to_string(), &self.to_string()],
            ));
        }
        Ok(())
    }

    pub fn add_feature(&mut self, sf: SupportsFeature) {
        self.features.get_or_insert_with(Vec::new).push(sf);
    }
}

impl fmt::Display for SupportsFeature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.and {
            f.write_str(" and ")?;
        } else if self.not {
            f.write_str(" not ")?;
        } else if self.or {
            f.write_str(" or ")?;
        }
        f.write_str("(")?;
        if let Some((name, text)) = &self.property {
            write!(f, "{name}: {text}")?;
        } else if let Some(selectors) = &self.selectors {
            write!(f, "selector({selectors})")?;
        } else if let Some(value) = &self.value {
            f.write_str(value)?;
        } else if let Some(atrule) = &self.atrule {
            write!(f, "at-rule({atrule})")?;
        } else if let Some(features) = &self.features {
            for sf in features {
                write!(f, "{sf}")?;
            }
        }
        f.write_str(")")
    }
}

#[cfg(test)]
mod tests {
    use crate::values::{CssExpression, CssFunction, CssIdent, CssString};

    fn func(name: &str, params: Vec<CssValue>) -> CssValue {
        let mut e = CssExpression::new();
        for p in params {
            e.add_value(p);
        }
        e.reset();
        CssFunction::with_name(name, e).into()
    }

    /// Oracle: `@supports font-tech(foo)` gives `“foo” is not a “()” value`.
    #[test]
    fn font_tech_and_format() {
        let ac = ApplContext::default();
        let ident = |s: &str| CssValue::from(CssIdent::with_value(s));
        let mut sf = SupportsFeature::new();
        let err = sf
            .set_value(&ac, &func("font-tech", vec![ident("foo")]))
            .unwrap_err();
        assert_eq!(err.message, "“foo” is not a “()” value");
        let err = sf
            .set_value(&ac, &func("font-format", vec![ident("bar")]))
            .unwrap_err();
        assert_eq!(err.message, "“bar” is not a “()” value");
        let two = func("font-tech", vec![ident("variations"), ident("palettes")]);
        assert_eq!(
            sf.set_value(&ac, &two).unwrap_err().message,
            "Too many values or values are not recognized"
        );
        assert!(
            sf.set_value(&ac, &func("font-tech", vec![ident("color-colrv0")]))
                .is_ok()
        );
        let mut s = CssString::new();
        s.set("\"x\"", &ac);
        assert!(
            sf.set_value(&ac, &func("font-format", vec![s.into()]))
                .is_ok()
        );
    }

    use super::*;

    #[test]
    fn display() {
        let mut outer = SupportsFeature::new();
        let mut a = SupportsFeature::new();
        a.set_property("display", "grid");
        let mut b = SupportsFeature::new();
        b.set_and(true);
        b.set_selectors("a > b");
        outer.add_feature(a);
        outer.add_feature(b);
        assert_eq!(outer.to_string(), "((display: grid) and (selector(a > b)))");
        let mut n = SupportsFeature::new();
        n.set_not(true);
        n.set_at_rule("@layer");
        assert_eq!(n.to_string(), " not (at-rule(@layer))");
        assert_eq!(SupportsFeature::new().to_string(), "()");
    }
}
