//! `org.w3c.css.atrules.css.AtRuleLayer`.

use std::fmt;

/// `@layer name { ... }` or the statement `@layer a, b;`, and the `layer` /
/// `layer(name)` of `@import`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AtRuleLayer {
    pub name: Option<String>,
    pub layernames: Option<Vec<String>>,
}

impl AtRuleLayer {
    pub fn new() -> AtRuleLayer {
        AtRuleLayer::default()
    }

    /// `new AtRuleLayer(name)`.
    pub fn with_name(name: Option<&str>) -> AtRuleLayer {
        AtRuleLayer {
            name: name.map(str::to_string),
            layernames: None,
        }
    }

    pub fn set_name(&mut self, name: Option<&str>) {
        self.name = name.map(str::to_string);
    }

    pub fn add_layer_name(&mut self, name: &str) {
        self.layernames
            .get_or_insert_with(Vec::new)
            .push(name.to_string());
    }

    /// `isEmpty()`: the statement form has no block.
    pub fn is_empty(&self) -> bool {
        self.layernames.is_some()
    }

    /// `getNameString()`, as `@import` prints its layer. Java returns
    /// `layer` when a name is set and `layer(null)` otherwise; kept.
    pub fn get_name_string(&self) -> String {
        match &self.name {
            Some(_) => "layer".to_string(),
            None => "layer(null)".to_string(),
        }
    }
}

impl fmt::Display for AtRuleLayer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("@layer ")?;
        if let Some(name) = &self.name {
            f.write_str(name)?;
        } else if let Some(names) = &self.layernames {
            write!(f, "{};", names.join(", "))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display() {
        assert_eq!(
            AtRuleLayer::with_name(Some("base")).to_string(),
            "@layer base"
        );
        let mut l = AtRuleLayer::new();
        assert!(!l.is_empty());
        l.add_layer_name("a");
        l.add_layer_name("b");
        assert!(l.is_empty());
        assert_eq!(l.to_string(), "@layer a, b;");
        assert_eq!(l.get_name_string(), "layer(null)");
    }
}
