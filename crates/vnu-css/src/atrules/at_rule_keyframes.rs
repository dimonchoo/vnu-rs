//! `org.w3c.css.atrules.css.AtRuleKeyframes`.

use std::fmt;

use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssCheckableValue, CssValue};

/// `CssIdent.css_wide`.
const CSS_WIDE: [&str; 5] = ["inherit", "initial", "unset", "revert", "revert-layer"];

/// Idents that cannot name keyframes besides the CSS-wide ones.
const FORBIDDEN_VALUES: [&str; 1] = ["none"];

#[derive(Clone, Debug, PartialEq)]
pub struct AtRuleKeyframes {
    pub name: Option<String>,
}

impl AtRuleKeyframes {
    /// `new AtRuleKeyframes(name)`; the grammar passes `-internal-` and then
    /// calls `set_name`.
    pub fn new(name: Option<&str>) -> AtRuleKeyframes {
        AtRuleKeyframes {
            name: name.map(str::to_string),
        }
    }

    /// `setName(ac, name)`: an ident name (not a `"`-quoted string) must not
    /// be CSS-wide or `none`, any case; fails with `unrecognize`. The name is
    /// kept either way.
    pub fn set_name(&mut self, name: Option<&str>) -> Result<(), InvalidParam> {
        self.name = name.map(str::to_string);
        if let Some(name) = name
            && !name.starts_with('"')
        {
            let ident = name.to_lowercase();
            if CSS_WIDE.contains(&ident.as_str()) || FORBIDDEN_VALUES.contains(&ident.as_str()) {
                return Err(InvalidParam::new("unrecognize", &[name]));
            }
        }
        Ok(())
    }

    /// `checkSelectorValue(selector, ac)`: a keyframe selector is `from`,
    /// `to` or a percentage from 0 to 100.
    pub fn check_selector_value(
        selector: &CssValue,
        _ac: &ApplContext,
    ) -> Result<(), InvalidParam> {
        match selector {
            CssValue::Percentage(p) => {
                if !p.is_positive() || p.float_value() > 100.0 {
                    return Err(InvalidParam::new("range", &[]));
                }
                Ok(())
            }
            CssValue::Ident(id)
                if id.get().eq_ignore_ascii_case("to") || id.get().eq_ignore_ascii_case("from") =>
            {
                Ok(())
            }
            _ => Err(InvalidParam::new("selectorname", &[&selector.to_string()])),
        }
    }
}

impl fmt::Display for AtRuleKeyframes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "@keyframes {}", super::or_null(&self.name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        let mut rule = AtRuleKeyframes::new(Some("-internal-"));
        rule.set_name(Some("slide")).unwrap();
        assert_eq!(rule.to_string(), "@keyframes slide");
        rule.set_name(Some("\"none\"")).unwrap();
        for bad in ["None", "INHERIT", "revert-layer"] {
            let err = rule.set_name(Some(bad)).unwrap_err();
            assert_eq!(err.message, "Too many values or values are not recognized");
        }
        assert_eq!(rule.to_string(), "@keyframes revert-layer");
    }

    /// Oracle texts from corpus `atrule_keyframes_invalid` (the reporter adds
    /// the `CSS: ` prefix and a missing final period).
    #[test]
    fn selectors() {
        use crate::values::{CssIdent, CssPercentage};
        let ac = ApplContext::default();
        let pct = |s: &str| {
            let mut p = CssPercentage::new();
            p.set(s, &ac).unwrap();
            CssValue::from(p)
        };
        let check = |v: CssValue| AtRuleKeyframes::check_selector_value(&v, &ac);
        assert!(check(pct("0%")).is_ok());
        assert!(check(pct("100%")).is_ok());
        assert!(check(CssIdent::with_value("FROM").into()).is_ok());
        assert!(check(CssIdent::with_value("to").into()).is_ok());
        let range = "The value is out of range.This value must be between “0” and “100”'.";
        assert_eq!(check(pct("110%")).unwrap_err().message, range);
        assert_eq!(check(pct("-10%")).unwrap_err().message, range);
        assert_eq!(
            check(CssIdent::with_value("middle").into())
                .unwrap_err()
                .message,
            "Invalid selector name “middle”"
        );
    }
}
