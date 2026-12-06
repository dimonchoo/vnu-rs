//! A handler that writes events and diagnostics as short lines, for unit tests.

use crate::events::{Attribute, Diagnostic, Position, XmlHandler};

#[derive(Default)]
struct Log {
    events: Vec<String>,
    diagnostics: Vec<String>,
    marks: Vec<String>,
    source: Vec<u16>,
}

/// `{uri}local`, or `local` with no namespace.
fn expanded(ns_uri: &str, local: &str) -> String {
    if ns_uri.is_empty() {
        local.to_string()
    } else {
        format!("{{{ns_uri}}}{local}")
    }
}

impl XmlHandler for Log {
    fn start_element(
        &mut self,
        ns_uri: &str,
        local: &str,
        _qname: &str,
        attributes: &[Attribute],
        _position: Option<Position>,
    ) {
        let mut line = format!("start {}", expanded(ns_uri, local));
        for attribute in attributes {
            let name = expanded(&attribute.ns_uri, &attribute.local);
            line.push_str(&format!(" {name}={}", attribute.value));
        }
        self.events.push(line);
    }

    fn end_element(&mut self, ns_uri: &str, local: &str, _qname: &str, _: Option<Position>) {
        self.events.push(format!("end {}", expanded(ns_uri, local)));
    }

    fn characters(&mut self, text: &str, _position: Option<Position>) {
        match self.events.last_mut() {
            Some(last) if last.starts_with("text ") => last.push_str(text),
            _ => self.events.push(format!("text {text}")),
        }
    }

    fn processing_instruction(&mut self, target: &str, data: &str, _: Option<Position>) {
        self.events.push(format!("pi {target} {data}"));
    }

    fn comment(&mut self, text: &str, _position: Option<Position>) {
        self.events.push(format!("comment {text}"));
    }

    fn doctype(
        &mut self,
        name: &str,
        public_id: Option<&str>,
        system_id: Option<&str>,
        _position: Option<Position>,
    ) {
        let public_id = public_id.unwrap_or("-");
        let system_id = system_id.unwrap_or("-");
        self.events
            .push(format!("doctype {name} {public_id} {system_id}"));
    }

    fn end_doctype(&mut self, position: Option<Position>) {
        self.mark("doctype)", position);
    }

    fn start_cdata(&mut self, position: Option<Position>) {
        self.mark("cdata(", position);
    }

    fn end_cdata(&mut self, position: Option<Position>) {
        self.mark("cdata)", position);
    }

    fn start_entity(&mut self, name: &str, position: Option<Position>) {
        self.mark(&format!("entity( {name}"), position);
    }

    fn end_entity(&mut self, name: &str, position: Option<Position>) {
        self.mark(&format!("entity) {name}"), position);
    }

    fn source_text(&mut self, units: &[u16]) {
        self.source.extend_from_slice(units);
    }

    fn diagnostic(&mut self, diagnostic: Diagnostic) {
        let severity = diagnostic.severity.as_str();
        let position = diagnostic.position.map_or_else(
            || "-".to_string(),
            |position| format!("{}:{}", position.line, position.column),
        );
        self.diagnostics
            .push(format!("{severity} {position} {}", diagnostic.message));
    }
}

impl Log {
    fn mark(&mut self, name: &str, position: Option<Position>) {
        let position = position.map_or_else(
            || "-".to_string(),
            |position| format!("{}:{}", position.line, position.column),
        );
        self.marks.push(format!("{name} {position}"));
    }
}

fn run(source: &str) -> Log {
    let mut log = Log::default();
    crate::parser::parse(source.as_bytes(), None, &mut log);
    log
}

/// The events of `source`, adjacent text merged: `start a x=1`, `text t`, `end a`.
pub(crate) fn events(source: &str) -> Vec<String> {
    run(source).events
}

/// The diagnostics of `source`: `fatal 1:7 message`, `-` for no position.
pub(crate) fn diagnostics(source: &str) -> Vec<String> {
    run(source).diagnostics
}

/// The lexical marks of `source` (DTD end, CDATA, entities) with their positions, and
/// the decoded source text.
pub(crate) fn marks(source: &str) -> (Vec<String>, String) {
    let log = run(source);
    (log.marks, String::from_utf16_lossy(&log.source))
}
