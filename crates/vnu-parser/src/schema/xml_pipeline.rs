//! The checks v.Nu runs on the events of an XML parser, in its order: `IdFilter`
//! wraps the parser, the preset's schema behind its wrappers comes next, then the
//! checkers.

use super::foreign_namespaces::ForeignNamespaceWarner;
use super::id_filter::IdFilter;
use super::relaxng::{Preset, SchemaValidator};
use super::xml_events::{XmlAttribute, XmlContentHandler};
use vnu_core::VNuMessage;

pub struct XmlValidation {
    ids: IdFilter,
    schema: SchemaValidator,
    foreign: ForeignNamespaceWarner,
}

impl XmlValidation {
    /// `preset` is [`Preset::Xhtml`] or [`Preset::Svg`], picked by the root namespace.
    /// `html_wording`: see [`SchemaValidator::with_html_wording`].
    pub fn new(preset: Preset, html_wording: bool) -> Self {
        Self {
            ids: IdFilter::default(),
            schema: SchemaValidator::new(preset).with_html_wording(html_wording),
            foreign: ForeignNamespaceWarner::default(),
        }
    }

    /// Whether the schema reports nothing in the current element's subtree.
    pub fn is_suppressing(&self) -> bool {
        self.schema.is_suppressing()
    }

    /// See [`SchemaValidator::html_wordings`].
    pub fn html_wordings(&self) -> &[String] {
        self.schema.html_wordings()
    }

    pub fn clear_html_wordings(&mut self) {
        self.schema.clear_html_wordings();
    }
}

impl XmlContentHandler for XmlValidation {
    fn start_document(&mut self, _out: &mut Vec<VNuMessage>) {
        self.ids.reset();
        self.schema.reset();
        self.foreign.reset();
    }

    fn start_element(
        &mut self,
        ns_uri: &str,
        local: &str,
        _qname: &str,
        attributes: &[XmlAttribute],
        at: (usize, usize),
        out: &mut Vec<VNuMessage>,
    ) {
        self.ids.start_element(ns_uri, attributes, at, out);
        self.schema
            .start_xml_element(ns_uri, local, attributes, at, out);
        self.foreign.start_element(ns_uri, attributes, at, out);
    }

    fn end_element(
        &mut self,
        ns_uri: &str,
        local: &str,
        _qname: &str,
        at: (usize, usize),
        out: &mut Vec<VNuMessage>,
    ) {
        self.schema.end_xml_element(ns_uri, local, at, out);
    }

    /// Jing checks every `characters` call of the XML parser on its own, at its
    /// position, where the HTML tree builder first joins a run of text.
    fn characters(&mut self, text: &str, (line, col): (usize, usize), out: &mut Vec<VNuMessage>) {
        self.schema.characters(text, line, col);
        self.schema.flush_characters(out);
    }

    fn end_document(&mut self, _at: (usize, usize), out: &mut Vec<VNuMessage>) {
        self.schema.flush_characters(out);
        self.ids.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::relaxng::XHTML_NS;

    fn attr(local: &str, value: &str) -> XmlAttribute {
        XmlAttribute {
            ns_uri: String::new(),
            local: local.to_string(),
            qname: local.to_string(),
            value: value.to_string(),
            declared_type: "CDATA".to_string(),
        }
    }

    #[test]
    fn duplicate_id_comes_before_schema_errors() {
        let mut v = XmlValidation::new(Preset::Xhtml, false);
        let mut out = Vec::new();
        v.start_document(&mut out);
        let mut start = |v: &mut XmlValidation, name: &str, attrs: &[XmlAttribute], at| {
            v.start_element(XHTML_NS, name, name, attrs, at, &mut out);
        };
        start(&mut v, "html", &[], (1, 1));
        start(&mut v, "head", &[], (2, 1));
        start(&mut v, "title", &[], (3, 1));
        v.characters("t", (3, 8), &mut Vec::new());
        v.end_element(XHTML_NS, "title", "title", (3, 9), &mut Vec::new());
        v.end_element(XHTML_NS, "head", "head", (4, 1), &mut Vec::new());
        let mut out = Vec::new();
        v.start_element(XHTML_NS, "body", "body", &[], (5, 1), &mut out);
        v.start_element(XHTML_NS, "p", "p", &[attr("id", "a")], (6, 1), &mut out);
        v.end_element(XHTML_NS, "p", "p", (6, 10), &mut out);
        v.start_element(
            XHTML_NS,
            "p",
            "p",
            &[attr("id", "a"), attr("height", "1")],
            (7, 1),
            &mut out,
        );
        let texts: Vec<&str> = out.iter().map(|m| m.message.as_str()).collect();
        assert_eq!(
            texts,
            vec![
                "Attribute “id” declares a duplicate ID value “a”.",
                "The first occurrence of the ID value “a” was here.",
                "Attribute “height” not allowed on XHTML element “p” at this point.",
            ]
        );
    }
}
