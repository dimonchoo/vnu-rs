//! Documents Java reads with its XML parser (XHTML, SVG): the parser's events go
//! through v.Nu's XML checks (IDs, then the schema of the preset the root
//! namespace picks) and the rules, with the parser's errors among their messages.

mod collect;
mod locations;
mod source_nfc;

pub(super) use collect::Collected;

use self::collect::{At, XmlEvent};
use self::locations::{LocationRecorder, SourceLines};
use self::source_nfc::SourceNfc;
use super::append_messages;
use super::dispatch::tree_replay::{drop_duplicates, drop_suppressed_child_errors};
use crate::context::{DocumentMode, ElementContext, LineIndex, ValidationContext};
use crate::rule::Rule;
use crate::schema::relaxng::messages::push_qurly;
use crate::schema::relaxng::{MATHML_NS, Preset, SVG_NS, XHTML_NS};
use crate::schema::xml_events::{XmlAttribute, XmlContentHandler};
use crate::schema::xml_pipeline::XmlValidation;
use crate::treebuilder::Ns;
use std::ops::ControlFlow;
use std::rc::Rc;
use vnu_core::{MessageSubType, MessageType, VNuMessage};
use vnu_xml::events::{Attribute, Diagnostic, Severity};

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

/// How the document came: as XHTML (`application/xhtml+xml`) or as SVG.
#[derive(Debug, Clone, Copy)]
pub(super) struct XmlOptions {
    pub(super) xhtml: bool,
    /// See [`crate::schema::relaxng::SchemaValidator::with_html_wording`].
    pub(super) html_wording: bool,
}

pub(super) struct XmlDriver<'a, 'r> {
    ctx: ValidationContext<'a>,
    rules: &'r mut [Box<dyn Rule>],
    char_rules: &'r [usize],
    options: XmlOptions,
    lines: SourceLines,
    recorder: LocationRecorder,
    source_nfc: SourceNfc,
    columns: ColumnCursor,
    /// The checks of the preset; `None` before the root element.
    validation: Option<XmlValidation>,
    messages: Vec<VNuMessage>,
}

impl<'a, 'r> XmlDriver<'a, 'r> {
    /// `text` is [`Collected::text`], `line_index` was built from it.
    pub(super) fn new(
        text: &'a str,
        line_index: &'a LineIndex,
        rules: &'r mut [Box<dyn Rule>],
        char_rules: &'r [usize],
        options: XmlOptions,
    ) -> Self {
        let mut ctx = ValidationContext::new(text);
        ctx.line_index = Some(line_index);
        ctx.is_xhtml = options.xhtml;
        Self {
            ctx,
            rules,
            char_rules,
            options,
            lines: SourceLines::new(text, line_index),
            recorder: LocationRecorder::default(),
            source_nfc: SourceNfc::default(),
            columns: ColumnCursor::default(),
            validation: None,
            messages: Vec::new(),
        }
    }

    /// The messages of the document's events, in Java's order.
    pub(super) fn run(mut self, collected: &Collected) -> Vec<VNuMessage> {
        for event in &collected.events {
            // After the parser's fatal error, or a root namespace with no
            // preset, Java reports nothing more.
            if self.event(event, &collected.units).is_break() {
                return self.messages;
            }
        }
        self.end_document();
        self.messages
    }

    fn event(&mut self, event: &XmlEvent, units: &[u16]) -> ControlFlow<()> {
        let from = self.messages.len();
        let at = match event {
            XmlEvent::Diagnostic(diagnostic) => {
                // The parser's messages have their exact locations.
                self.messages.push(parser_message(diagnostic));
                return match diagnostic.severity {
                    Severity::Fatal => ControlFlow::Break(()),
                    Severity::Error | Severity::Warning => ControlFlow::Continue(()),
                };
            }
            XmlEvent::SourceText(range) => {
                let found = self.source_nfc.characters(&units[range.clone()]);
                self.messages.extend(found.into_iter().map(unlocated_error));
                return ControlFlow::Continue(());
            }
            XmlEvent::Start {
                ns_uri,
                local,
                qname,
                attributes,
                at,
            } => {
                self.start_element(ns_uri, local, qname, attributes, *at)?;
                *at
            }
            XmlEvent::End {
                ns_uri,
                local,
                qname,
                at,
            } => {
                self.end_element(ns_uri, local, qname, *at);
                *at
            }
            XmlEvent::Characters { text, at } => {
                self.characters(text, *at);
                *at
            }
            XmlEvent::Doctype { name, at } => {
                for rule in self.rules.iter_mut() {
                    let found = rule.on_doctype(&self.ctx, name, at.0, at.1);
                    append_messages(&mut self.messages, found);
                }
                self.ctx.doctype_seen = true;
                *at
            }
            XmlEvent::Lexical { at } => *at,
        };
        self.recorder.record(at);
        self.recorder.range(&self.lines, &mut self.messages[from..]);
        ControlFlow::Continue(())
    }

    fn start_element(
        &mut self,
        ns_uri: &str,
        local: &str,
        qname: &str,
        attributes: &[Attribute],
        at: At,
    ) -> ControlFlow<()> {
        if self.validation.is_none() {
            self.root_element(ns_uri, local, at)?;
        }
        let xml_attributes: Vec<XmlAttribute> = attributes
            .iter()
            .map(|a| XmlAttribute {
                ns_uri: a.ns_uri.clone(),
                local: a.local.clone(),
                qname: a.qname.clone(),
                value: a.value.clone(),
                declared_type: a.declared_type.clone(),
            })
            .collect();
        let schema_from = self.messages.len();
        if let Some(validation) = &mut self.validation {
            validation.clear_html_wordings();
            validation.start_element(
                ns_uri,
                local,
                qname,
                &xml_attributes,
                at,
                &mut self.messages,
            );
        }
        let elem = self.element_context(ns_uri, local, attributes, at);
        self.note_element(&elem);
        let rules_from = self.messages.len();
        let in_template = self.ctx.in_template_contents();
        for rule in self.rules.iter_mut() {
            if !rule.skipped_in(in_template) && rule.interested_in_start_tag(&elem) {
                append_messages(&mut self.messages, rule.on_start_tag(&self.ctx, &elem));
            }
        }
        self.drop_schema_echoes(schema_from, rules_from);
        self.ctx.open_elements.push(elem);
        ControlFlow::Continue(())
    }

    /// Picks the preset for the root namespace and starts its checks.
    fn root_element(&mut self, ns_uri: &str, local: &str, at: At) -> ControlFlow<()> {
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
            return ControlFlow::Break(());
        };
        // Java reports it without a location.
        self.messages.push(VNuMessage {
            msg_type: MessageType::Info,
            ..VNuMessage::non_document_error(format!(
                "Using the preset for {label} based on the root namespace."
            ))
        });
        let (content_type, expected) = if self.options.xhtml {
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
        let mut validation = XmlValidation::new(preset, self.options.html_wording);
        validation.start_document(&mut self.messages);
        self.validation = Some(validation);
        self.ctx.xml_schema = true;
        self.ctx.xml_wording = !self.options.html_wording;
        if local == "svg" {
            self.ctx.mode = DocumentMode::Svg;
        }
        ControlFlow::Continue(())
    }

    /// The element as the rules see it: its local name, its attributes by
    /// qualified name, located at the end of its start tag.
    fn element_context(
        &mut self,
        ns_uri: &str,
        local: &str,
        attributes: &[Attribute],
        (line, col): At,
    ) -> ElementContext {
        let ns = match ns_uri {
            XHTML_NS => Some(Ns::Html),
            SVG_NS => Some(Ns::Svg),
            MATHML_NS => Some(Ns::MathMl),
            _ => None,
        };
        let attrs: Vec<(String, String)> = attributes
            .iter()
            .map(|a| (a.qname.clone(), a.value.clone()))
            .collect();
        let byte_offset = self.line_offset(line);
        let content_offset = self
            .columns
            .offset_past(self.ctx.source, line, byte_offset, col);
        ElementContext {
            name: local.to_string(),
            attrs: Rc::from(attrs),
            line,
            col,
            byte_offset,
            content_offset: Some(content_offset),
            ns,
        }
    }

    fn line_offset(&self, line: usize) -> usize {
        self.ctx
            .line_index
            .map_or(0, |index| index.line_offset(line))
    }

    /// The document flags and id maps the rules read.
    fn note_element(&mut self, elem: &ElementContext) {
        match elem.name.as_str() {
            "html" => self.ctx.html_seen = true,
            "head" => self.ctx.head_seen = true,
            "body" => self.ctx.body_seen = true,
            _ => {}
        }
        if let Some(id) = elem.get_attr("id") {
            let tag = elem.name.to_ascii_lowercase();
            if !self.ctx.in_template_contents() {
                self.ctx.assertion_ids.insert(id.to_string(), tag.clone());
            }
            self.ctx.id_to_tag.insert(id.to_string(), tag);
        }
    }

    fn end_element(&mut self, ns_uri: &str, local: &str, qname: &str, (line, col): At) {
        let schema_from = self.messages.len();
        if let Some(validation) = &mut self.validation {
            validation.clear_html_wordings();
            validation.end_element(ns_uri, local, qname, (line, col), &mut self.messages);
        }
        let rules_from = self.messages.len();
        let in_template = self.ctx.in_template_contents();
        for rule in self.rules.iter_mut() {
            if !rule.skipped_in(in_template) {
                let found = rule.on_end_tag(&self.ctx, local, line, col);
                append_messages(&mut self.messages, found);
            }
        }
        self.drop_schema_echoes(schema_from, rules_from);
        self.ctx.open_elements.pop();
    }

    /// Drops the rules' messages that repeat the schema's, and those inside a
    /// subtree the schema suppresses.
    fn drop_schema_echoes(&mut self, schema_from: usize, rules_from: usize) {
        let Some(validation) = &self.validation else {
            return;
        };
        drop_duplicates(
            &mut self.messages,
            validation.html_wordings(),
            schema_from,
            rules_from,
        );
        if validation.is_suppressing() {
            drop_suppressed_child_errors(&mut self.messages, rules_from);
        }
    }

    /// One `characters()` call: the schema, then the rules that read text, each
    /// ending its chunk here.
    fn characters(&mut self, text: &str, (line, col): At) {
        if let Some(validation) = &mut self.validation {
            validation.characters(text, (line, col), &mut self.messages);
        }
        let in_template = self.ctx.in_template_contents();
        for &idx in self.char_rules {
            let rule = &mut self.rules[idx];
            if rule.skipped_in(in_template) {
                continue;
            }
            if rule.interested_in_characters(&self.ctx) {
                let found = rule.on_characters(&self.ctx, text, line, col);
                append_messages(&mut self.messages, found);
            }
            append_messages(&mut self.messages, rule.end_text_chunk());
        }
    }

    /// The end of a document the parser read to its end: the source text's last
    /// check, `endDocument` through the schema, then the rules'.
    fn end_document(&mut self) {
        if let Some(message) = self.source_nfc.end() {
            self.messages.push(unlocated_error(message));
        }
        let from = self.messages.len();
        let end = self.ctx.line_index.map_or((1, 1), |index| {
            let end = index.location(self.ctx.source.len());
            (end.line, end.col)
        });
        if let Some(validation) = &mut self.validation {
            validation.end_document(end, &mut self.messages);
        }
        for rule in self.rules.iter_mut() {
            append_messages(&mut self.messages, rule.on_finish(&self.ctx));
        }
        self.recorder.range(&self.lines, &mut self.messages[from..]);
    }
}

/// Finds byte offsets of UTF-16 columns by scanning on from the last one found:
/// start tags come in document order, so each line is scanned once.
#[derive(Debug, Default)]
struct ColumnCursor {
    line: usize,
    /// The UTF-16 units of the line before `byte`.
    col: usize,
    byte: usize,
}

impl ColumnCursor {
    /// The byte offset just past the `col` UTF-16 units of `line`, which starts
    /// at `line_start`.
    fn offset_past(&mut self, text: &str, line: usize, line_start: usize, col: usize) -> usize {
        if self.line != line || self.col > col || self.byte < line_start {
            *self = Self {
                line,
                col: 0,
                byte: line_start,
            };
        }
        for c in text.get(self.byte..).unwrap_or("").chars() {
            if self.col >= col {
                return self.byte;
            }
            self.col += c.len_utf16();
            self.byte += c.len_utf8();
        }
        text.len()
    }
}

/// A parser diagnostic as the message emitter shows it.
fn parser_message(diagnostic: &Diagnostic) -> VNuMessage {
    let mut text = String::new();
    push_qurly(&mut text, &diagnostic.message);
    let mut message = match diagnostic.position {
        Some(p) => VNuMessage::error(text, p.line as usize, p.column as usize),
        None => VNuMessage::non_document_error(text),
    };
    let (msg_type, sub_type) = match diagnostic.severity {
        Severity::Fatal => (MessageType::Error, Some(MessageSubType::Fatal)),
        Severity::Error => (MessageType::Error, None),
        Severity::Warning => (MessageType::Info, Some(MessageSubType::Warning)),
    };
    message.msg_type = msg_type;
    message.sub_type = sub_type;
    message
}

/// An error Java reports without a location.
fn unlocated_error(text: &str) -> VNuMessage {
    VNuMessage {
        msg_type: MessageType::Error,
        ..VNuMessage::non_document_error(text)
    }
}

#[cfg(test)]
mod tests {
    use super::ColumnCursor;

    #[test]
    fn column_cursor_scans_on_and_restarts() {
        let text = "<a>é<b>\n<c>";
        let mut cursor = ColumnCursor::default();
        assert_eq!(cursor.offset_past(text, 1, 0, 3), 3);
        assert_eq!(cursor.offset_past(text, 1, 0, 7), 8);
        assert_eq!(cursor.offset_past(text, 1, 0, 2), 2);
        assert_eq!(cursor.offset_past(text, 2, 9, 3), text.len());
    }
}
