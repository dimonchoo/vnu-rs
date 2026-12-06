//! `SchemaValidator`: the tree builder's events through the schema wrappers into
//! Jing's `PatternValidator`.

use super::attributes::{filter_attributes, permute_attributes, sax_attribute};
use super::{
    CUSTOM_ELEMENTS_NS, XHTML_NS, datatypes, html5_schema, messages, ns_uri, svg_schema,
    xhtml5_schema,
};
use crate::schema::xml_events::XmlAttribute;
use crate::treebuilder::Ns;
use vnu_core::VNuMessage;
use vnu_relaxng::{Attribute, PatternValidator, ValidationError};

/// The v.Nu preset that validates a document: its schema, the wrappers
/// `VerifierServletTransaction` puts around it, and the wording of its messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    /// `html5.rnc` behind the HTML parser.
    Html,
    /// `xhtml5-all.rnc` behind the XML parser, with the same wrappers as HTML.
    Xhtml,
    /// `svg-xhtml5-rdf-mathml.rnc`, wrapped by the role filter only.
    Svg,
}

pub struct SchemaValidator {
    /// `None` when the embedded schema cannot be loaded.
    validator: Option<PatternValidator>,
    preset: Preset,
    /// `TemplateElementDroppingContentHandlerWrapper.numberOfTemplatesDeep`.
    templates_deep: usize,
    errors: Vec<ValidationError>,
    /// Text not yet given to the validator, and where it starts. nu htmlparser's
    /// tree builder buffers text the same way and flushes it before the next tag,
    /// comment or the end of the document.
    pending_text: String,
    pending_at: (usize, usize),
    /// Reports in HTML wording whatever the preset, as upstream's TestRunner reads
    /// messages (`getDisplayMessage` names no namespaces).
    html_wording: bool,
    /// The HTML wording of each message reported in XML wording since the last
    /// [`Self::clear_html_wordings`], for the rules that repeat one in HTML wording.
    html_wordings: Vec<String>,
}

impl Default for SchemaValidator {
    fn default() -> Self {
        Self::new(Preset::Html)
    }
}

impl SchemaValidator {
    pub fn new(preset: Preset) -> Self {
        let schema = match preset {
            Preset::Html => html5_schema(),
            Preset::Xhtml => xhtml5_schema(),
            Preset::Svg => svg_schema(),
        };
        Self {
            validator: schema.map(|schema| {
                PatternValidator::new(schema, &datatypes::Html5DatatypeLibraryFactory)
            }),
            preset,
            templates_deep: 0,
            errors: Vec::new(),
            pending_text: String::new(),
            pending_at: (1, 1),
            html_wording: false,
            html_wordings: Vec::new(),
        }
    }

    /// Reports every message in HTML wording, as upstream's TestRunner reads them.
    pub fn with_html_wording(mut self, html_wording: bool) -> Self {
        self.html_wording = html_wording;
        self
    }

    /// The HTML wording of the messages reported in XML wording since the last
    /// [`Self::clear_html_wordings`].
    pub fn html_wordings(&self) -> &[String] {
        &self.html_wordings
    }

    pub fn clear_html_wordings(&mut self) {
        self.html_wordings.clear();
    }

    pub fn preset(&self) -> Preset {
        self.preset
    }

    /// `startDocument`.
    pub fn reset(&mut self) {
        if let Some(v) = &mut self.validator {
            v.reset();
            v.start_document();
        }
        self.templates_deep = 0;
        self.pending_text.clear();
    }

    /// `TreeBuilder.flushCharacters`: hands the buffered text to the validator.
    pub fn flush_characters(&mut self, out: &mut Vec<VNuMessage>) {
        if self.pending_text.is_empty() {
            return;
        }
        if let Some(v) = &mut self.validator {
            v.characters(&self.pending_text);
        }
        self.pending_text.clear();
        let (line, col) = self.pending_at;
        self.report(line, col, out);
    }

    /// An element from the HTML tree builder, named as nu htmlparser reports it.
    pub fn start_element(
        &mut self,
        ns: Ns,
        name: &str,
        attrs: &[(String, String)],
        valueless: &[String],
        at: (usize, usize),
        out: &mut Vec<VNuMessage>,
    ) {
        let atts = attrs
            .iter()
            .filter_map(|(attr_name, value)| sax_attribute(ns, attr_name, value))
            .collect();
        self.start(ns_uri(ns), name, atts, valueless, at, out);
    }

    /// An element from the XML parser, its names already resolved.
    pub fn start_xml_element(
        &mut self,
        ns_uri: &str,
        local: &str,
        attrs: &[XmlAttribute],
        at: (usize, usize),
        out: &mut Vec<VNuMessage>,
    ) {
        let atts = attrs
            .iter()
            .map(|a| Attribute {
                namespace_uri: &a.ns_uri,
                local_name: &a.local,
                value: &a.value,
            })
            .collect();
        self.start(ns_uri, local, atts, &[], at, out);
    }

    fn start(
        &mut self,
        uri: &str,
        name: &str,
        mut atts: Vec<Attribute<'_>>,
        valueless: &[String],
        (line, col): (usize, usize),
        out: &mut Vec<VNuMessage>,
    ) {
        self.flush_characters(out);
        if self.validator.is_none() {
            return;
        }
        let html_wrappers = self.preset != Preset::Svg;
        let mut uri = uri;
        if html_wrappers {
            // NamespaceChangingContentHandlerWrapper
            if uri == XHTML_NS && name.contains('-') {
                uri = CUSTOM_ELEMENTS_NS;
            }
            if self.drops_start(uri, name) {
                return;
            }
        }
        permute_attributes(uri, name, &mut atts);
        filter_attributes(uri, &mut atts, valueless, html_wrappers, line, col, out);
        if let Some(v) = &mut self.validator {
            v.start_element(uri, name, &atts);
        }
        self.report(line, col, out);
    }

    /// `TemplateElementDroppingContentHandlerWrapper.startElement`: true when the
    /// element is a nested `template` or inside one.
    fn drops_start(&mut self, uri: &str, name: &str) -> bool {
        if uri == XHTML_NS && name == "template" {
            self.templates_deep += 1;
            self.templates_deep != 1
        } else {
            self.templates_deep > 0
        }
    }

    /// `TemplateElementDroppingContentHandlerWrapper.endElement`.
    fn drops_end(&mut self, uri: &str, name: &str) -> bool {
        if uri == XHTML_NS && name == "template" {
            self.templates_deep = self.templates_deep.saturating_sub(1);
            self.templates_deep != 0
        } else {
            self.templates_deep > 0
        }
    }

    /// Whether the schema reports nothing in the current element's subtree.
    pub fn is_suppressing(&self) -> bool {
        self.validator.as_ref().is_some_and(|v| v.is_suppressing())
    }

    pub fn end_element(
        &mut self,
        ns: Ns,
        name: &str,
        line: usize,
        col: usize,
        out: &mut Vec<VNuMessage>,
    ) {
        self.end_xml_element(ns_uri(ns), name, (line, col), out);
    }

    pub fn end_xml_element(
        &mut self,
        uri: &str,
        local: &str,
        (line, col): (usize, usize),
        out: &mut Vec<VNuMessage>,
    ) {
        self.flush_characters(out);
        if self.preset != Preset::Svg && self.drops_end(uri, local) {
            return;
        }
        if let Some(v) = &mut self.validator {
            v.end_element();
        }
        self.report(line, col, out);
    }

    /// Text of the current node. Like Java, text inside a dropped `template`
    /// subtree still goes to the validator: `TemplateElementDroppingContentHandlerWrapper`
    /// drops elements only.
    pub fn characters(&mut self, text: &str, line: usize, col: usize) {
        if self.pending_text.is_empty() {
            self.pending_at = (line, col);
        }
        self.pending_text.push_str(text);
    }

    fn report(&mut self, line: usize, col: usize, out: &mut Vec<VNuMessage>) {
        let Some(v) = &mut self.validator else {
            return;
        };
        if !v.has_errors() {
            return;
        }
        v.take_errors(&mut self.errors);
        for e in self.errors.drain(..) {
            let html = self.preset == Preset::Html || self.html_wording;
            let text = messages::message_text(v, &e, html);
            if !html {
                self.html_wordings.push(messages::message_text(v, &e, true));
            }
            let warning = messages::is_role_directory_warning(v, &e) || messages::is_warning(&e);
            out.push(if messages::is_typo_info(&e) {
                VNuMessage::info(text, line, col)
            } else if warning {
                VNuMessage::warning(text, line, col)
            } else {
                VNuMessage::error(text, line, col)
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(events: &[(&str, &str)]) -> Vec<String> {
        let mut v = SchemaValidator::default();
        v.reset();
        feed(&mut v, events)
    }

    fn feed(v: &mut SchemaValidator, events: &[(&str, &str)]) -> Vec<String> {
        let mut out = Vec::new();
        for (kind, arg) in events {
            match *kind {
                "start" => v.start_element(Ns::Html, arg, &[], &[], (1, 1), &mut out),
                "end" => v.end_element(Ns::Html, arg, 1, 1, &mut out),
                _ => v.characters(arg, 1, 1),
            }
        }
        out.into_iter().map(|m| m.message).collect()
    }

    fn page(body: &[(&'static str, &'static str)]) -> Vec<(&'static str, &'static str)> {
        let mut e = vec![
            ("start", "html"),
            ("start", "head"),
            ("start", "title"),
            ("text", "t"),
            ("end", "title"),
            ("end", "head"),
            ("start", "body"),
        ];
        e.extend_from_slice(body);
        e.push(("end", "body"));
        e.push(("end", "html"));
        e
    }

    #[test]
    fn valid_page_has_no_errors() {
        assert_eq!(
            run(&page(&[("start", "p"), ("text", "x"), ("end", "p")])),
            Vec::<String>::new()
        );
    }

    #[test]
    fn div_in_ul() {
        let msgs = run(&page(&[
            ("start", "ul"),
            ("start", "div"),
            ("end", "div"),
            ("end", "ul"),
        ]));
        assert_eq!(
            msgs,
            vec![
                "Element “div” not allowed as child of element “ul” in this context. (Suppressing further errors from this subtree.)"
            ]
        );
    }

    #[test]
    fn text_in_ul() {
        let msgs = run(&page(&[
            ("start", "ul"),
            ("text", "x"),
            ("start", "li"),
            ("end", "li"),
            ("end", "ul"),
        ]));
        assert_eq!(
            msgs,
            vec!["Text not allowed in element “ul” in this context."]
        );
    }

    #[test]
    fn pattern_validator_reset_ends_subtree_suppression() {
        let mut v = SchemaValidator::default();
        v.reset();
        // Document A stops inside a suppressed subtree: a div in a ul, never closed.
        let mut doc_a = page(&[]);
        doc_a.truncate(doc_a.len() - 2);
        doc_a.extend_from_slice(&[("start", "ul"), ("start", "div"), ("start", "span")]);
        assert_eq!(feed(&mut v, &doc_a).len(), 1);

        // Only the pattern validator is reset, without startDocument.
        v.validator.as_mut().expect("html5 schema").reset();
        let doc_b = page(&[
            ("start", "ul"),
            ("start", "div"),
            ("end", "div"),
            ("end", "ul"),
        ]);
        assert_eq!(
            feed(&mut v, &doc_b),
            vec![
                "Element “div” not allowed as child of element “ul” in this context. (Suppressing further errors from this subtree.)"
            ]
        );
    }
}
