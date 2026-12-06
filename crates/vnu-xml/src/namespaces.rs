//! Namespaces in XML 1.0: prefix bindings in scope and the rules for declaring them.
//!
//! Spec: Namespaces in XML 1.0 (3rd ed.) 3 Declaring Namespaces, 4 Qualified Names,
//! 5 Using Qualified Names, 6 Applying Namespaces.

use crate::messages;

const XML_PREFIX: &str = "xml";
const XML_NAMESPACE: &str = "http://www.w3.org/XML/1998/namespace";
const XMLNS_PREFIX: &str = "xmlns";
const XMLNS_NAMESPACE: &str = "http://www.w3.org/2000/xmlns/";

/// The prefix bindings in scope: one context per open element.
#[derive(Debug)]
pub(crate) struct Namespaces {
    /// Prefix and namespace name, innermost last; `None` undeclares the default
    /// namespace (`xmlns=""`).
    bindings: Vec<(String, Option<String>)>,
    /// Where each open context starts in `bindings`.
    contexts: Vec<usize>,
}

impl Namespaces {
    pub(crate) fn new() -> Self {
        Namespaces {
            bindings: vec![(XML_PREFIX.to_string(), Some(XML_NAMESPACE.to_string()))],
            contexts: Vec::new(),
        }
    }

    pub(crate) fn push_context(&mut self) {
        self.contexts.push(self.bindings.len());
    }

    pub(crate) fn pop_context(&mut self) {
        if let Some(start) = self.contexts.pop() {
            self.bindings.truncate(start);
        }
    }

    /// Binds `prefix` (empty for the default namespace) in the current context.
    pub(crate) fn declare(&mut self, prefix: &str, uri: &str) {
        let uri = (!(prefix.is_empty() && uri.is_empty())).then(|| uri.to_string());
        self.bindings.push((prefix.to_string(), uri));
    }

    fn lookup(&self, prefix: &str) -> Option<&str> {
        self.bindings
            .iter()
            .rev()
            .find(|(bound, _)| bound == prefix)
            .and_then(|(_, uri)| uri.as_deref())
    }

    /// [6] Applying Namespaces: the namespace name and local part of `qname`, or `None`
    /// when its prefix is undeclared. Unprefixed attributes are in no namespace.
    pub(crate) fn resolve<'q>(
        &self,
        qname: &'q str,
        is_attribute: bool,
    ) -> Option<(String, &'q str)> {
        let Some((prefix, local)) = qname.split_once(':') else {
            let uri = if is_attribute { None } else { self.lookup("") };
            return Some((uri.unwrap_or_default().to_string(), qname));
        };
        if !is_attribute && prefix == XMLNS_PREFIX {
            return None;
        }
        self.lookup(prefix).map(|uri| (uri.to_string(), local))
    }
}

/// What a namespace declaration attribute ([1] NSAttName) declares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Declaration<'q> {
    /// `xmlns`: the default namespace.
    Default,
    /// `xmlns:prefix`; the prefix is empty for the malformed `xmlns:`.
    Prefixed(&'q str),
}

/// The declaration `qname` makes, if it is a namespace declaration attribute.
pub(crate) fn declaration(qname: &str) -> Option<Declaration<'_>> {
    if qname == XMLNS_PREFIX {
        return Some(Declaration::Default);
    }
    qname.strip_prefix("xmlns:").map(Declaration::Prefixed)
}

/// 2.2: a namespace name without a scheme is a relative URI reference.
pub(crate) fn is_relative(uri: &str) -> bool {
    !uri.is_empty() && uri.find(':').is_none_or(|colon| colon < 1)
}

/// The fatal error binding `prefix` to `uri` is, if any: a malformed URI scheme or a
/// reserved prefix or namespace name used the wrong way.
pub(crate) fn binding_error(prefix: &str, uri: &str) -> Option<String> {
    if uri
        .chars()
        .next()
        .is_some_and(|first| !first.is_ascii_alphabetic())
    {
        return Some(messages::URI_SCHEME_START.to_string());
    }
    let scheme_end = uri.chars().position(|c| c == ':').unwrap_or(0);
    let bad_scheme_char = uri
        .chars()
        .take(scheme_end)
        .enumerate()
        .skip(1)
        .find(|(_, c)| !(c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')));
    if let Some((index, _)) = bad_scheme_char {
        return Some(messages::uri_scheme_char(index));
    }
    if (prefix == XML_PREFIX) != (uri == XML_NAMESPACE) {
        return Some(messages::XML_PREFIX_BINDING.to_string());
    }
    let (is_xmlns, is_xmlns_uri) = (prefix == XMLNS_PREFIX, uri == XMLNS_NAMESPACE);
    if is_xmlns != is_xmlns_uri {
        return Some(messages::XMLNS_URI_BINDING.to_string());
    }
    is_xmlns.then(|| messages::XMLNS_DECLARED.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_prefixes_in_scope() {
        let mut namespaces = Namespaces::new();
        namespaces.push_context();
        namespaces.declare("", "urn:a");
        namespaces.declare("p", "urn:p");
        assert_eq!(
            namespaces.resolve("e", false),
            Some(("urn:a".to_string(), "e"))
        );
        assert_eq!(namespaces.resolve("e", true), Some((String::new(), "e")));
        assert_eq!(
            namespaces.resolve("p:e", true),
            Some(("urn:p".to_string(), "e"))
        );
        assert_eq!(
            namespaces.resolve("xml:lang", true),
            Some((XML_NAMESPACE.to_string(), "lang"))
        );
        assert_eq!(namespaces.resolve("q:e", false), None);
        namespaces.push_context();
        namespaces.declare("", "");
        assert_eq!(namespaces.resolve("e", false), Some((String::new(), "e")));
        assert_eq!(namespaces.resolve(":e", false), None);
        namespaces.pop_context();
        namespaces.pop_context();
        assert_eq!(namespaces.resolve("p:e", false), None);
    }

    #[test]
    fn binding_rules() {
        assert_eq!(binding_error("p", "urn:x"), None);
        assert_eq!(binding_error("xml", XML_NAMESPACE), None);
        assert_eq!(binding_error("", ""), None);
        assert_eq!(
            binding_error("p", "1:x"),
            Some(messages::URI_SCHEME_START.to_string())
        );
        assert_eq!(
            binding_error("p", "ab_c:x"),
            Some(messages::uri_scheme_char(2))
        );
        assert_eq!(
            binding_error("p", XML_NAMESPACE),
            Some(messages::XML_PREFIX_BINDING.to_string())
        );
        assert_eq!(
            binding_error("xmlns", "urn:x"),
            Some(messages::XMLNS_URI_BINDING.to_string())
        );
        assert_eq!(
            binding_error("xmlns", XMLNS_NAMESPACE),
            Some(messages::XMLNS_DECLARED.to_string())
        );
        assert!(is_relative("foo"));
        assert!(is_relative(":x"));
        assert!(!is_relative("a:x"));
        assert!(!is_relative(""));
    }

    #[test]
    fn declaration_attributes() {
        assert_eq!(declaration("xmlns"), Some(Declaration::Default));
        assert_eq!(declaration("xmlns:p"), Some(Declaration::Prefixed("p")));
        assert_eq!(declaration("xmlns:"), Some(Declaration::Prefixed("")));
        assert_eq!(declaration("xmlnsx"), None);
    }
}
