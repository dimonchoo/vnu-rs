//! The events an XML parser reports for a namespace-aware document, independent of
//! the parser that produces them: the SAX `ContentHandler` calls v.Nu's XML
//! pipeline works on.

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
    /// The type the internal subset declared, `CDATA` when undeclared.
    pub declared_type: String,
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
