//! The events an XML parser reports for a namespace-aware document, independent of
//! the parser that produces them: the SAX `ContentHandler` calls v.Nu's XML
//! pipeline works on. [`NamespaceResolver`] turns the qualified names and `xmlns`
//! attributes of a start tag into those events' names, following Namespaces in XML.

use vnu_core::VNuMessage;

pub const XML_NS: &str = "http://www.w3.org/XML/1998/namespace";

/// An attribute as a namespace-aware SAX parser reports it. `xmlns` and `xmlns:*`
/// declarations are not reported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XmlAttribute {
    pub ns_uri: String,
    pub local: String,
    pub qname: String,
    pub value: String,
}

/// A consumer of XML document events, like a SAX `ContentHandler`. Positions are
/// the (line, column) of the markup that caused the event; messages go to `out`.
pub trait XmlContentHandler {
    fn start_document(&mut self, out: &mut Vec<VNuMessage>);

    fn start_element(
        &mut self,
        ns_uri: &str,
        local: &str,
        qname: &str,
        attributes: &[XmlAttribute],
        at: (usize, usize),
        out: &mut Vec<VNuMessage>,
    );

    fn end_element(
        &mut self,
        ns_uri: &str,
        local: &str,
        qname: &str,
        at: (usize, usize),
        out: &mut Vec<VNuMessage>,
    );

    fn characters(&mut self, text: &str, at: (usize, usize), out: &mut Vec<VNuMessage>);

    fn end_document(&mut self, at: (usize, usize), out: &mut Vec<VNuMessage>);
}

/// A start tag's names resolved against the namespace declarations in scope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedElement {
    pub ns_uri: String,
    pub local: String,
    pub attributes: Vec<XmlAttribute>,
}

/// The namespace declarations in scope, one scope per open element.
#[derive(Debug, Default)]
pub struct NamespaceResolver {
    /// (prefix, namespace) bindings each open element declares; the prefix of a
    /// default namespace declaration is "".
    scopes: Vec<Vec<(String, String)>>,
}

impl NamespaceResolver {
    pub fn reset(&mut self) {
        self.scopes.clear();
    }

    /// Opens the element's scope with its `xmlns` declarations and resolves its
    /// names. The default namespace applies to the element, never to unprefixed
    /// attributes; `xmlns=""` undeclares it. A name whose prefix is not bound keeps
    /// its qualified name as local name, in no namespace (an XML parser would stop
    /// with a fatal error there).
    pub fn start_element(
        &mut self,
        qname: &str,
        attributes: &[(String, String)],
    ) -> ResolvedElement {
        let mut scope = Vec::new();
        for (name, value) in attributes {
            if name == "xmlns" {
                scope.push((String::new(), value.clone()));
            } else if let Some(prefix) = name.strip_prefix("xmlns:") {
                scope.push((prefix.to_string(), value.clone()));
            }
        }
        self.scopes.push(scope);
        let (ns_uri, local) = self.resolve(qname, true);
        let attributes = attributes
            .iter()
            .filter(|(name, _)| name != "xmlns" && !name.starts_with("xmlns:"))
            .map(|(name, value)| {
                let (ns_uri, local) = self.resolve(name, false);
                XmlAttribute {
                    ns_uri,
                    local,
                    qname: name.clone(),
                    value: value.clone(),
                }
            })
            .collect();
        ResolvedElement {
            ns_uri,
            local,
            attributes,
        }
    }

    /// Closes the innermost element's scope.
    pub fn end_element(&mut self) {
        self.scopes.pop();
    }

    fn resolve(&self, qname: &str, element: bool) -> (String, String) {
        match qname.split_once(':') {
            Some(("xml", local)) => (XML_NS.to_string(), local.to_string()),
            Some((prefix, local)) => match self.lookup(prefix) {
                Some(ns) if !ns.is_empty() => (ns.to_string(), local.to_string()),
                _ => (String::new(), qname.to_string()),
            },
            None if element => (
                self.lookup("").unwrap_or_default().to_string(),
                qname.to_string(),
            ),
            None => (String::new(), qname.to_string()),
        }
    }

    fn lookup(&self, prefix: &str) -> Option<&str> {
        self.scopes
            .iter()
            .rev()
            .flat_map(|scope| scope.iter().rev())
            .find(|(p, _)| p == prefix)
            .map(|(_, ns)| ns.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn atts(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn default_namespace_applies_to_elements_only() {
        let mut r = NamespaceResolver::default();
        let html = r.start_element(
            "html",
            &atts(&[("xmlns", "http://www.w3.org/1999/xhtml"), ("lang", "en")]),
        );
        assert_eq!(html.ns_uri, "http://www.w3.org/1999/xhtml");
        assert_eq!(html.attributes.len(), 1);
        assert_eq!(html.attributes[0].ns_uri, "");
        let p = r.start_element("p", &[]);
        assert_eq!(p.ns_uri, "http://www.w3.org/1999/xhtml");
    }

    #[test]
    fn prefixes_and_scopes() {
        let mut r = NamespaceResolver::default();
        r.start_element(
            "svg",
            &atts(&[
                ("xmlns", "http://www.w3.org/2000/svg"),
                ("xmlns:xlink", "http://www.w3.org/1999/xlink"),
            ]),
        );
        let a = r.start_element("a", &atts(&[("xlink:href", "#x"), ("xml:lang", "en")]));
        assert_eq!(a.attributes[0].ns_uri, "http://www.w3.org/1999/xlink");
        assert_eq!(a.attributes[0].local, "href");
        assert_eq!(a.attributes[1].ns_uri, XML_NS);
        r.end_element();
        let undeclared = r.start_element("g", &atts(&[("xmlns", "")]));
        assert_eq!(undeclared.ns_uri, "");
        r.end_element();
        r.end_element();
        let unbound = r.start_element("foo:bar", &[]);
        assert_eq!(
            (unbound.ns_uri.as_str(), unbound.local.as_str()),
            ("", "foo:bar")
        );
    }
}
