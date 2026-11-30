//! `org.w3c.css.atrules.css.AtRulePage` with its `css3` subclass folded in.

use std::fmt;

use crate::util::InvalidParam;

/// CSS3 page pseudo-classes.
const PSEUDO: [&str; 4] = [":left", ":right", ":first", ":blank"];

/// `@page`, and the margin boxes (`@top-left` ...) inside it, which reuse
/// the rule with another keyword.
#[derive(Clone, Debug, PartialEq)]
pub struct AtRulePage {
    pub names: Option<Vec<Option<String>>>,
    pub pseudos: Option<Vec<Option<Vec<String>>>>,
    keyword: String,
}

impl Default for AtRulePage {
    fn default() -> AtRulePage {
        AtRulePage {
            names: None,
            pseudos: None,
            keyword: "page".to_string(),
        }
    }
}

impl AtRulePage {
    pub fn new() -> AtRulePage {
        AtRulePage::default()
    }

    /// `addSelector(name, pseudo, ac)`: one page selector, e.g. `name:first`.
    /// Pseudos are with their `:`. An unknown pseudo fails with
    /// `unrecognize` after the name is added (as in Java).
    pub fn add_selector(
        &mut self,
        name: Option<&str>,
        pseudo: Option<Vec<String>>,
    ) -> Result<(), InvalidParam> {
        self.names
            .get_or_insert_with(Vec::new)
            .push(name.map(str::to_string));
        let pseudos = self.pseudos.get_or_insert_with(Vec::new);
        if let Some(p) = pseudo
            .iter()
            .flatten()
            .find(|p| !PSEUDO.contains(&p.as_str()))
        {
            return Err(InvalidParam::new("unrecognize", &[p]));
        }
        pseudos.push(pseudo);
        Ok(())
    }

    /// `setKeyword(k)`: a margin box keyword without `@`.
    pub fn set_keyword(&mut self, keyword: &str) {
        self.keyword = keyword.to_string();
    }

    /// `effectiveKeyword()`: `page` or the margin box keyword.
    pub fn effective_keyword(&self) -> &str {
        &self.keyword
    }
}

impl fmt::Display for AtRulePage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "@{}", self.keyword)?;
        for (i, name) in self.names.iter().flatten().enumerate() {
            if i != 0 {
                f.write_str(",")?;
            }
            f.write_str(" ")?;
            if let Some(name) = name {
                f.write_str(name)?;
            }
            let pseudo = self.pseudos.as_ref().and_then(|p| p.get(i));
            for p in pseudo.into_iter().flatten().flatten() {
                f.write_str(p)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selectors() {
        let mut page = AtRulePage::new();
        assert_eq!(page.to_string(), "@page");
        page.add_selector(Some("toc"), Some(vec![":first".into()]))
            .unwrap();
        page.add_selector(None, Some(vec![":left".into(), ":blank".into()]))
            .unwrap();
        assert_eq!(page.to_string(), "@page toc:first, :left:blank");
    }

    #[test]
    fn unknown_pseudo() {
        let mut page = AtRulePage::new();
        let err = page
            .add_selector(None, Some(vec![":middle".into()]))
            .unwrap_err();
        assert_eq!(err.message, "Too many values or values are not recognized");
    }

    #[test]
    fn margin_box() {
        let mut page = AtRulePage::new();
        page.set_keyword("top-left");
        assert_eq!(page.effective_keyword(), "top-left");
        assert_eq!(page.to_string(), "@top-left");
    }
}
