//! XHTML and SVG documents, which Java reads with an XML parser, through v.Nu's XML
//! checks. Until an XML parser reports these events, html5ever's tokens stand in
//! for them, with an element stack of their own.

use super::StreamingValidator;
use crate::schema::relaxng::{MATHML_NS, Preset, SVG_NS, XHTML_NS};
use crate::schema::xml_events::{NamespaceResolver, XmlContentHandler};
use crate::schema::xml_pipeline::XmlValidation;
use crate::treebuilder::Ns;
use vnu_core::{MessageSubType, MessageType, VNuMessage};

#[derive(Default)]
pub(super) struct XmlFeed {
    resolver: NamespaceResolver,
    /// Open elements: namespace, local name and qualified name.
    open: Vec<(String, String, String)>,
    root_seen: bool,
    /// The checks of the preset the root namespace picked.
    validation: Option<XmlValidation>,
    /// Where checking stopped because no preset matches the root namespace.
    pub(super) stopped_at: Option<(usize, usize)>,
    /// Reports the schema's messages in HTML wording, see
    /// [`crate::schema::relaxng::SchemaValidator::with_html_wording`].
    pub(super) html_wording: bool,
}

impl XmlFeed {
    pub(super) fn is_suppressing(&self) -> bool {
        self.validation
            .as_ref()
            .is_some_and(XmlValidation::is_suppressing)
    }

    /// The HTML wording of the schema messages of the current start or end tag that
    /// are in XML wording.
    pub(super) fn html_wordings(&self) -> &[String] {
        self.validation
            .as_ref()
            .map_or(&[], XmlValidation::html_wordings)
    }

    /// Starts the schema messages of a start or end tag.
    fn begin_tag(&mut self) {
        if let Some(validation) = &mut self.validation {
            validation.clear_html_wordings();
        }
    }
}

/// `VerifierServletTransaction.rootNamespace`'s presets: the namespace, the preset
/// and its label.
const PRESETS: &[(&str, Preset, &str)] = &[
    (
        XHTML_NS,
        Preset::Xhtml,
        "HTML (parsed with an XML parser) + SVG + MathML + RDFa",
    ),
    (SVG_NS, Preset::Svg, "SVG + URL + HTML + MathML"),
];

impl StreamingValidator<'_> {
    /// A start tag as the XML parser's `startElement`, followed by `endElement`
    /// when it closes itself. html5ever lowercases names: the source gives them back.
    /// Returns the element's namespace and local name, for the rules.
    pub(super) fn xml_start_element(
        &mut self,
        name: &str,
        attrs: &[(String, String)],
        (line, col): (usize, usize),
    ) -> Option<(Ns, String)> {
        self.xml.begin_tag();
        if self.xml.stopped_at.is_some() {
            return None;
        }
        let (qname, attrs) = match self.tags.source_names(line, col) {
            Some((source_name, names))
                if source_name.eq_ignore_ascii_case(name)
                    && names.len() == attrs.len()
                    && names
                        .iter()
                        .zip(attrs)
                        .all(|(n, (a, _))| n.eq_ignore_ascii_case(a)) =>
            {
                let attrs = names
                    .into_iter()
                    .zip(attrs)
                    .map(|(n, (_, v))| (n, v.clone()))
                    .collect();
                (source_name, attrs)
            }
            _ => (name.to_string(), attrs.to_vec()),
        };
        let element = self.xml.resolver.start_element(&qname, &attrs);
        if !self.xml.root_seen {
            self.xml.root_seen = true;
            if !self.root_namespace(&element.ns_uri, (line, col)) {
                return None;
            }
        }
        if let Some(validation) = &mut self.xml.validation {
            validation.start_element(
                &element.ns_uri,
                &element.local,
                &qname,
                &element.attributes,
                (line, col),
                &mut self.messages,
            );
        }
        let ns = match element.ns_uri.as_str() {
            XHTML_NS => Some(Ns::Html),
            SVG_NS => Some(Ns::Svg),
            MATHML_NS => Some(Ns::MathMl),
            _ => None,
        };
        let named = ns.map(|ns| (ns, element.local.clone()));
        self.xml.open.push((element.ns_uri, element.local, qname));
        named
    }

    /// Picks the preset for the root namespace, or stops checking when none
    /// matches. Returns whether checking goes on.
    fn root_namespace(&mut self, ns_uri: &str, at: (usize, usize)) -> bool {
        let Some(&(_, preset, label)) = PRESETS.iter().find(|(ns, _, _)| *ns == ns_uri) else {
            let message = if ns_uri.is_empty() {
                "XML document with no namespace; cannot determine any schema to use for validation."
                    .to_string()
            } else {
                format!("Cannot find preset schema for namespace: “{ns_uri}”.")
            };
            self.messages.push(VNuMessage {
                sub_type: Some(MessageSubType::Schema),
                ..VNuMessage::non_document_error(message)
            });
            self.xml.stopped_at = Some(at);
            return false;
        };
        // Java reports it without a location.
        self.messages.push(VNuMessage {
            msg_type: MessageType::Info,
            ..VNuMessage::non_document_error(format!(
                "Using the preset for {label} based on the root namespace."
            ))
        });
        let (content_type, expected) = if self.ctx.is_xhtml {
            ("application/xhtml+xml", XHTML_NS)
        } else {
            ("image/svg+xml", SVG_NS)
        };
        if ns_uri != expected {
            self.messages.push(VNuMessage::warning(
                format!(
                    "“{content_type}” is not an appropriate Content-Type for a document whose root namespace is “{ns_uri}”."
                ),
                at.0,
                at.1,
            ));
        }
        let mut validation = XmlValidation::new(preset, self.xml.html_wording);
        validation.start_document(&mut self.messages);
        self.xml.validation = Some(validation);
        self.ctx.xml_schema = true;
        true
    }

    /// An end tag as `endElement` for each element it closes: the XML parser would
    /// stop at a mismatch, this stand-in closes the elements up to its match.
    pub(super) fn xml_end_element(&mut self, name: &str, at: (usize, usize)) {
        self.xml.begin_tag();
        let Some(depth) = self
            .xml
            .open
            .iter()
            .rposition(|(_, _, qname)| qname.eq_ignore_ascii_case(name))
        else {
            return;
        };
        while self.xml.open.len() > depth {
            let Some((ns_uri, local, qname)) = self.xml.open.pop() else {
                break;
            };
            self.xml.resolver.end_element();
            if let Some(validation) = &mut self.xml.validation {
                validation.end_element(&ns_uri, &local, &qname, at, &mut self.messages);
            }
        }
    }

    /// Text inside the root element; an XML parser reports none outside it.
    pub(super) fn xml_characters(&mut self, text: &str, line: usize) {
        if self.xml.open.is_empty() {
            return;
        }
        if let Some(validation) = &mut self.xml.validation {
            validation.characters(text, (line, 1), &mut self.messages);
        }
    }

    pub(super) fn xml_comment(&mut self) {
        if let Some(validation) = &mut self.xml.validation {
            validation.flush_characters(&mut self.messages);
        }
    }

    /// `endDocument`, which an XML parser reports only when every element is closed.
    pub(super) fn xml_end_document(&mut self, at: (usize, usize)) {
        if !self.xml.open.is_empty() {
            return;
        }
        if let Some(validation) = &mut self.xml.validation {
            validation.end_document(at, &mut self.messages);
        }
    }
}
