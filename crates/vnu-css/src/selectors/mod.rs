//! `org.w3c.css.selectors` and `org.w3c.css.parser.CssSelectors`: the simple
//! selectors a rule's selector is made of, and the checks that turn unknown
//! pseudo-classes, pseudo-elements and bad pseudo-function arguments into
//! errors. Warnings (vendor extensions, incompatible attributes) are dropped,
//! because v.Nu reports errors only.

mod lang;
mod pseudo;

use std::fmt;

use crate::util::InvalidParam;
use crate::values::CssExpression;

pub use pseudo::{is_pseudo_function, pseudo_element_exceptions};

/// The combinators, `org.w3c.css.selectors.combinators.*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Combinator {
    Descendant,
    Child,
    NextSibling,
    SubsequentSibling,
    Column,
}

impl Combinator {
    fn as_str(self) -> &'static str {
        match self {
            Combinator::Descendant => " ",
            Combinator::Child => " > ",
            Combinator::NextSibling => " + ",
            Combinator::SubsequentSibling => " ~ ",
            Combinator::Column => " || ",
        }
    }
}

/// The attribute selector kinds, `org.w3c.css.selectors.attributes.*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttributeMatch {
    /// `[att]`
    Any,
    /// `[att=val]`
    Exact,
    /// `[att~=val]`
    OneOf,
    /// `[att|=val]`
    Begin,
    /// `[att^=val]`
    Start,
    /// `[att*=val]`
    Substr,
    /// `[att$=val]`
    Suffix,
}

/// `AttributeSelector`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttributeSelector {
    pub name: String,
    pub prefix: Option<String>,
    pub modifier: Option<String>,
    pub kind: AttributeMatch,
    /// The value as written (unused for `Any`).
    pub value: String,
}

impl AttributeSelector {
    pub fn new(kind: AttributeMatch, name: &str, prefix: Option<&str>, value: &str) -> Self {
        AttributeSelector {
            name: name.to_string(),
            prefix: prefix.map(str::to_string),
            modifier: None,
            kind,
            value: value.to_string(),
        }
    }

    /// `getPrefixedName`.
    pub fn prefixed_name(&self) -> String {
        match &self.prefix {
            Some(p) => format!("{p}|{}", self.name),
            None => self.name.clone(),
        }
    }

    /// `setModifier`: only `i` and `s` are allowed.
    pub fn set_modifier(&mut self, modifier: &str) -> Result<(), InvalidParam> {
        if modifier != "i" && modifier != "s" {
            return Err(InvalidParam::new(
                "value",
                &[modifier, &self.prefixed_name()],
            ));
        }
        self.modifier = Some(modifier.to_string());
        Ok(())
    }
}

impl fmt::Display for AttributeSelector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}", self.prefixed_name())?;
        let op = match self.kind {
            AttributeMatch::Any => None,
            AttributeMatch::Exact => Some("="),
            AttributeMatch::OneOf => Some("~="),
            AttributeMatch::Begin => Some("|="),
            AttributeMatch::Start => Some("^="),
            AttributeMatch::Substr => Some("*="),
            AttributeMatch::Suffix => Some("$="),
        };
        if let Some(op) = op {
            write!(f, "{op}\"{}\"", self.value)?;
        }
        match &self.modifier {
            Some(m) => write!(f, " {m}]"),
            None => f.write_str("]"),
        }
    }
}

/// `PseudoFunctionSelector`: `:name(param)` or `::name(param)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PseudoFunctionSelector {
    pub name: String,
    pub param: String,
    pub is_element: bool,
}

impl fmt::Display for PseudoFunctionSelector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let colons = if self.is_element { "::" } else { ":" };
        write!(f, "{colons}{}({})", self.name, self.param)
    }
}

/// `Selector`: one simple selector or combinator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Selector {
    Type {
        prefix: Option<String>,
        name: String,
    },
    Universal {
        prefix: Option<String>,
    },
    Class(String),
    Id(String),
    Attribute(AttributeSelector),
    PseudoClass(String),
    PseudoElement(String),
    PseudoFunction(PseudoFunctionSelector),
    Nesting,
    Combinator(Combinator),
}

impl fmt::Display for Selector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Selector::Type { prefix, name } => match prefix {
                Some(p) => write!(f, "{p}|{name}"),
                None => f.write_str(name),
            },
            Selector::Universal { prefix } => match prefix {
                Some(p) => write!(f, "{p}|*"),
                None => f.write_str("*"),
            },
            Selector::Class(n) => write!(f, ".{n}"),
            Selector::Id(n) => write!(f, "#{n}"),
            Selector::Attribute(a) => a.fmt(f),
            Selector::PseudoClass(n) => write!(f, ":{n}"),
            Selector::PseudoElement(n) => write!(f, "::{n}"),
            Selector::PseudoFunction(p) => p.fmt(f),
            Selector::Nesting => f.write_str("&"),
            Selector::Combinator(c) => f.write_str(c.as_str()),
        }
    }
}

/// `CssSelectors`: a compound selector and the combinator after it, linked to
/// the compound selectors before it through `next` (in reverse order, as in
/// Java).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CssSelectors {
    pub next: Option<Box<CssSelectors>>,
    pub selectors: Vec<Selector>,
}

impl CssSelectors {
    pub fn new() -> Self {
        CssSelectors::default()
    }

    /// `new CssSelectors(ac, next)`.
    pub fn with_next(next: CssSelectors) -> Self {
        CssSelectors {
            next: Some(Box::new(next)),
            selectors: Vec::new(),
        }
    }

    pub fn size(&self) -> usize {
        self.selectors.len()
    }

    pub fn add_selector(&mut self, selector: Selector) {
        self.selectors.push(selector);
    }

    pub fn add_combinator(&mut self, combinator: Combinator) {
        self.selectors.push(Selector::Combinator(combinator));
    }

    /// `addPseudoClass(String)`.
    pub fn add_pseudo_class(&mut self, pseudo: &str) -> Result<(), InvalidParam> {
        if pseudo.starts_with('-')
            || pseudo::PSEUDO_CLASSES.contains(&pseudo)
            || pseudo_element_exceptions().contains(&pseudo)
        {
            self.selectors
                .push(Selector::PseudoClass(pseudo.to_string()));
            return Ok(());
        }
        Err(InvalidParam::new("pseudo", &[&format!(":{pseudo}")]))
    }

    /// `addPseudoElement(String)`.
    pub fn add_pseudo_element(&mut self, pseudo: &str) -> Result<(), InvalidParam> {
        if pseudo.starts_with('-') || pseudo::PSEUDO_ELEMENTS.contains(&pseudo) {
            self.selectors
                .push(Selector::PseudoElement(pseudo.to_string()));
            return Ok(());
        }
        Err(InvalidParam::new("pseudo", &[&format!("::{pseudo}")]))
    }

    /// `setPseudoElementFun`: a functional pseudo-element whose argument is
    /// not a selector, `param` as written.
    pub fn set_pseudo_element_fun(
        &mut self,
        pseudo: &str,
        param: &str,
    ) -> Result<(), InvalidParam> {
        let f = if pseudo.starts_with('-') {
            PseudoFunctionSelector {
                name: pseudo.to_string(),
                param: crate::values::string_utils::java_trim(param).to_string(),
                is_element: true,
            }
        } else {
            pseudo::new_pseudo_element_function(pseudo, param)?
        };
        self.selectors.push(Selector::PseudoFunction(f));
        Ok(())
    }

    /// `setPseudoFun(ac, pseudo, String)`.
    pub fn set_pseudo_fun_string(&mut self, pseudo: &str, param: &str) -> Result<(), InvalidParam> {
        let f = pseudo::new_pseudo_function_string(pseudo, param)?;
        self.selectors.push(Selector::PseudoFunction(f));
        Ok(())
    }

    /// `setPseudoFun(ac, pseudo, ArrayList<CssSelectors>)`.
    pub fn set_pseudo_fun_list(
        &mut self,
        pseudo: &str,
        list: &[CssSelectors],
    ) -> Result<(), InvalidParam> {
        let f = pseudo::new_pseudo_function_list(pseudo, list)?;
        self.selectors.push(Selector::PseudoFunction(f));
        Ok(())
    }

    /// `setPseudoFun(ac, pseudo, CssExpression)`.
    pub fn set_pseudo_fun_expression(
        &mut self,
        pseudo: &str,
        expression: &mut CssExpression,
    ) -> Result<(), InvalidParam> {
        let f = pseudo::new_pseudo_function_expression(pseudo, expression)?;
        self.selectors.push(Selector::PseudoFunction(f));
        Ok(())
    }

    /// `setPseudoFun(ac, pseudo, CssExpression, ArrayList<CssSelectors>)`.
    pub fn set_pseudo_fun_nth(
        &mut self,
        pseudo: &str,
        expression: Option<&mut CssExpression>,
        list: Option<&[CssSelectors]>,
    ) -> Result<(), InvalidParam> {
        let f = pseudo::new_pseudo_function_nth(pseudo, expression, list)?;
        self.selectors.push(Selector::PseudoFunction(f));
        Ok(())
    }

    /// `containsNesting`: whether `&` appears in this compound selector or
    /// any before it.
    pub fn contains_nesting(&self) -> bool {
        self.selectors.contains(&Selector::Nesting)
            || self.next.as_ref().is_some_and(|n| n.contains_nesting())
    }
}

impl fmt::Display for CssSelectors {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(next) = &self.next {
            next.fmt(f)?;
        }
        for s in &self.selectors {
            s.fmt(f)?;
        }
        Ok(())
    }
}

/// `CssSelectors.toArrayString`.
pub fn to_array_string(list: &[CssSelectors]) -> String {
    list.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displays_like_java() {
        let mut first = CssSelectors::new();
        first.add_selector(Selector::Type {
            prefix: None,
            name: "a".into(),
        });
        first.add_combinator(Combinator::Child);
        let mut s = CssSelectors::with_next(first);
        s.add_selector(Selector::Class("b".into()));
        let mut a = AttributeSelector::new(AttributeMatch::Exact, "x", Some("ns"), "v");
        a.set_modifier("i").unwrap();
        s.add_selector(Selector::Attribute(a));
        assert_eq!(s.to_string(), "a > .b[ns|x=\"v\" i]");
        let mut a = AttributeSelector::new(AttributeMatch::Any, "x", None, "");
        assert_eq!(
            a.set_modifier("q").unwrap_err().message,
            "\u{201c}q\u{201d} is not a \u{201c}x\u{201d} value"
        );
    }

    #[test]
    fn rejects_unknown_pseudos() {
        let mut s = CssSelectors::new();
        assert!(s.add_pseudo_class("hover").is_ok());
        assert!(s.add_pseudo_class("before").is_ok());
        assert!(s.add_pseudo_class("-moz-foo").is_ok());
        assert_eq!(
            s.add_pseudo_class("hoverx").unwrap_err().message,
            "Unknown pseudo-element or pseudo-class \u{201c}:hoverx\u{201d}"
        );
        assert_eq!(
            s.add_pseudo_element("hover").unwrap_err().message,
            "Unknown pseudo-element or pseudo-class \u{201c}::hover\u{201d}"
        );
        assert_eq!(s.to_string(), ":hover:before:-moz-foo");
    }
}
