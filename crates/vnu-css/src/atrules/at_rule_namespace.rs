//! `org.w3c.css.atrules.css.AtRuleNamespace`.

use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub struct AtRuleNamespace {
    pub is_default: bool,
    pub is_url: bool,
    pub prefix: Option<String>,
    pub nsname: String,
}

impl AtRuleNamespace {
    /// `new AtRuleNamespace(prefix, nsname, is_url)`: no prefix declares the
    /// default namespace.
    pub fn new(prefix: Option<&str>, nsname: &str, is_url: bool) -> AtRuleNamespace {
        AtRuleNamespace {
            is_default: prefix.is_none(),
            is_url,
            prefix: prefix.map(str::to_string),
            nsname: nsname.to_string(),
        }
    }
}

impl fmt::Display for AtRuleNamespace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("@namespace ")?;
        if !self.is_default {
            write!(f, "{} ", super::or_null(&self.prefix))?;
        }
        if self.is_url {
            write!(f, "url(\"{}\");", self.nsname)
        } else {
            write!(f, "\"{}\";", self.nsname)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display() {
        let rule = AtRuleNamespace::new(Some("svg"), "http://www.w3.org/2000/svg", true);
        assert_eq!(
            rule.to_string(),
            "@namespace svg url(\"http://www.w3.org/2000/svg\");"
        );
        let rule = AtRuleNamespace::new(None, "x", false);
        assert_eq!(rule.to_string(), "@namespace \"x\";");
    }
}
