//! Runs the XML parser and keeps its events, so that the checks run once the
//! whole source text, which the rules read, is known.

use std::ops::Range;
use vnu_xml::events::{Attribute, Diagnostic, Position, XmlHandler};

/// A (line, column) as the rules and messages take it.
pub(super) type At = (usize, usize);

pub(super) enum XmlEvent {
    Start {
        ns_uri: String,
        local: String,
        qname: String,
        attributes: Vec<Attribute>,
        at: At,
    },
    End {
        ns_uri: String,
        local: String,
        qname: String,
        at: At,
    },
    Characters {
        text: String,
        at: At,
    },
    Doctype {
        name: String,
        at: At,
    },
    /// An event that only `LocationRecorder` sees: a comment, a processing
    /// instruction, the end of the doctype, the bounds of a CDATA section or of an
    /// entity's replacement text.
    Lexical {
        at: At,
    },
    Diagnostic(Diagnostic),
    /// A piece of the decoded source, as a range of [`Collected::units`].
    SourceText(Range<usize>),
}

#[derive(Default)]
pub(crate) struct Collected {
    pub(super) events: Vec<XmlEvent>,
    /// The decoded source, line ends as written.
    pub(super) units: Vec<u16>,
}

impl Collected {
    pub(crate) fn parse(bytes: &[u8], charset: Option<&str>) -> Self {
        let mut collected = Self::default();
        vnu_xml::parse(bytes, charset, &mut collected);
        collected
    }

    /// The decoded source with its line ends normalized to `\n`, as the parser
    /// counts lines.
    pub(crate) fn text(&self) -> String {
        String::from_utf16_lossy(&self.units)
            .replace("\r\n", "\n")
            .replace('\r', "\n")
    }
}

/// Positions are known once the parser read a character, which it has by the
/// time it reports anything but a diagnostic.
fn at(position: Option<Position>) -> At {
    position.map_or((1, 1), |p| (p.line as usize, p.column as usize))
}

impl XmlHandler for Collected {
    fn start_element(
        &mut self,
        ns_uri: &str,
        local: &str,
        qname: &str,
        attributes: &[Attribute],
        position: Option<Position>,
    ) {
        self.events.push(XmlEvent::Start {
            ns_uri: ns_uri.to_string(),
            local: local.to_string(),
            qname: qname.to_string(),
            attributes: attributes.to_vec(),
            at: at(position),
        });
    }

    fn end_element(&mut self, ns_uri: &str, local: &str, qname: &str, position: Option<Position>) {
        self.events.push(XmlEvent::End {
            ns_uri: ns_uri.to_string(),
            local: local.to_string(),
            qname: qname.to_string(),
            at: at(position),
        });
    }

    fn characters(&mut self, text: &str, position: Option<Position>) {
        self.events.push(XmlEvent::Characters {
            text: text.to_string(),
            at: at(position),
        });
    }

    fn processing_instruction(&mut self, _target: &str, _data: &str, position: Option<Position>) {
        self.events.push(XmlEvent::Lexical { at: at(position) });
    }

    fn comment(&mut self, _text: &str, position: Option<Position>) {
        self.events.push(XmlEvent::Lexical { at: at(position) });
    }

    fn doctype(
        &mut self,
        name: &str,
        _public_id: Option<&str>,
        _system_id: Option<&str>,
        position: Option<Position>,
    ) {
        self.events.push(XmlEvent::Doctype {
            name: name.to_string(),
            at: at(position),
        });
    }

    fn end_doctype(&mut self, position: Option<Position>) {
        self.events.push(XmlEvent::Lexical { at: at(position) });
    }

    fn start_cdata(&mut self, position: Option<Position>) {
        self.events.push(XmlEvent::Lexical { at: at(position) });
    }

    fn end_cdata(&mut self, position: Option<Position>) {
        self.events.push(XmlEvent::Lexical { at: at(position) });
    }

    fn start_entity(&mut self, _name: &str, position: Option<Position>) {
        self.events.push(XmlEvent::Lexical { at: at(position) });
    }

    fn end_entity(&mut self, _name: &str, position: Option<Position>) {
        self.events.push(XmlEvent::Lexical { at: at(position) });
    }

    fn source_text(&mut self, units: &[u16]) {
        let start = self.units.len();
        self.units.extend_from_slice(units);
        self.events
            .push(XmlEvent::SourceText(start..self.units.len()));
    }

    fn diagnostic(&mut self, diagnostic: Diagnostic) {
        self.events.push(XmlEvent::Diagnostic(diagnostic));
    }
}
