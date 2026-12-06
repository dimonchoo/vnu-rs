//! The parser: one state machine over UTF-16 units, split by production into the
//! submodules. Positions follow the Java locator, so the state that drives them (chunked
//! input, entity frames, unread) is kept as that locator sees it.

mod content;
mod dtd;
mod input;
mod prolog;
mod refs;

use std::collections::HashMap;
use std::rc::Rc;

use crate::encoding::Decoder;
use crate::events::{Attribute, Diagnostic, Position, Severity, XmlHandler};
use crate::namespaces::Namespaces;

use input::Input;

/// Why parsing stopped early. A fatal error is reported when it is raised.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Halt {
    /// The document's input ran out.
    Eof,
    /// A fatal error was reported.
    Fatal,
}

pub(crate) type Step<T> = Result<T, Halt>;

/// A general or parameter entity of the internal subset.
#[derive(Debug, Clone)]
enum Entity {
    /// The replacement text, character references expanded.
    Internal(Rc<[u16]>),
    /// An external parsed entity: never fetched.
    External,
    /// An unparsed entity (`NDATA`).
    Unparsed,
}

/// One `ATTLIST` attribute definition.
#[derive(Debug, Clone)]
struct AttributeDecl {
    name: String,
    /// `CDATA`, `ID`, ..., or an enumeration such as `(a|b)`.
    kind: String,
    /// The default value, for `#FIXED` and plain defaults.
    default: Option<String>,
}

pub(crate) struct Parser<'a, H: XmlHandler> {
    handler: &'a mut H,
    bytes: &'a [u8],
    /// Where the decoder starts in `bytes`: after a byte order mark or a sniffed
    /// XML declaration.
    byte_start: usize,
    decoder: Option<Decoder<'a>>,
    /// The lowercase name of the encoding in use, as messages print it.
    encoding_name: String,
    input: Input,
    /// The inputs suspended under `input`, innermost last.
    suspended: Vec<Input>,
    /// The entity each open input belongs to (`None` for re-read text).
    entity_names: Vec<Option<Rc<str>>>,
    /// The units all pushed inputs held, checked against the expansion limit.
    expanded_units: usize,
    next_serial: u32,
    /// Whether `%` starts a parameter-entity reference here.
    expand_pe: bool,
    /// Whether a parameter-entity reference here is the internal-subset error.
    pe_is_error: bool,
    in_literal: bool,
    /// Whether an external parameter entity was skipped: later declarations are
    /// ignored and undeclared entities are no longer fatal.
    skipped_pe: bool,
    standalone: bool,
    /// Whether internal entities in content are reported: like the Java parser, only
    /// once a document type declaration has been read.
    report_entities: bool,
    warned_private_use: bool,
    entities: HashMap<String, Entity>,
    parameter_entities: HashMap<String, Entity>,
    attribute_decls: HashMap<String, Vec<AttributeDecl>>,
    /// The text a literal, comment, PI or CDATA section collects.
    data: Vec<u16>,
    name_buf: Vec<u16>,
    /// The attributes of the start tag being read, kept to reuse its allocation.
    attributes: Vec<Attribute>,
    namespaces: Namespaces,
}

/// Parses `bytes` as an XML document. `external_encoding` is the charset the transport
/// declared, if any. Events and diagnostics go to `handler`; the first fatal error ends
/// the parse.
pub fn parse<H: XmlHandler>(bytes: &[u8], external_encoding: Option<&str>, handler: &mut H) {
    let mut parser = Parser::new(bytes, handler);
    parser.run(external_encoding);
}

impl<'a, H: XmlHandler> Parser<'a, H> {
    fn new(bytes: &'a [u8], handler: &'a mut H) -> Self {
        let mut entities = HashMap::new();
        for (name, value) in [
            ("amp", "&#38;"),
            ("lt", "&#60;"),
            ("gt", "&#62;"),
            ("apos", "&#39;"),
            ("quot", "&#34;"),
        ] {
            let units: Rc<[u16]> = value.encode_utf16().collect();
            entities.insert(name.to_string(), Entity::Internal(units));
        }
        Parser {
            handler,
            bytes,
            byte_start: 0,
            decoder: None,
            encoding_name: String::new(),
            input: Input::document(),
            suspended: Vec::new(),
            entity_names: vec![Some(Rc::from("[document]"))],
            expanded_units: 0,
            next_serial: 1,
            expand_pe: false,
            pe_is_error: false,
            in_literal: false,
            skipped_pe: false,
            standalone: false,
            report_entities: false,
            warned_private_use: false,
            entities,
            parameter_entities: HashMap::new(),
            attribute_decls: HashMap::new(),
            data: Vec::new(),
            name_buf: Vec::new(),
            attributes: Vec::new(),
            namespaces: Namespaces::new(),
        }
    }

    fn run(&mut self, external_encoding: Option<&str>) {
        let result = self
            .start_document(external_encoding)
            .and_then(|()| self.parse_document());
        if result == Err(Halt::Eof) {
            self.report(Severity::Fatal, crate::messages::EMPTY_DOCUMENT.to_string());
        }
    }

    /// The locator's position: the last character consumed, `None` before the first.
    fn position(&self) -> Option<Position> {
        let loc = &self.input.loc;
        (loc.line > 0).then_some(Position {
            line: loc.line,
            column: loc.column,
        })
    }

    fn report(&mut self, severity: Severity, message: String) {
        let position = self.position();
        self.handler.diagnostic(Diagnostic {
            severity,
            message,
            position,
        });
    }

    /// Reports a fatal error; the caller returns the `Halt` it gives.
    fn fatal(&mut self, message: String) -> Halt {
        self.report(Severity::Fatal, message);
        Halt::Fatal
    }

    /// Runs `read` with `%name;` read as plain text, then restores whether parameter
    /// entity references are expanded.
    fn without_pe<T>(&mut self, read: impl FnOnce(&mut Self) -> Step<T>) -> Step<T> {
        let saved = self.expand_pe;
        self.expand_pe = false;
        let result = read(self);
        self.expand_pe = saved;
        result
    }

    /// Takes the text collected in `data`, leaving it empty.
    fn take_data(&mut self) -> String {
        let text = units_text(&self.data);
        self.data.clear();
        text
    }

    fn error(&mut self, message: String) {
        self.report(Severity::Error, message);
    }

    fn warn(&mut self, message: String) {
        self.report(Severity::Warning, message);
    }

    /// Turns running out of input in `result` into the fatal error `message` names.
    fn eof_as<T>(&mut self, result: Step<T>, message: impl FnOnce() -> String) -> Step<T> {
        match result {
            Err(Halt::Eof) => Err(self.fatal(message())),
            other => other,
        }
    }
}

/// A UTF-16 unit as message text.
fn unit_text(unit: u16) -> String {
    String::from_utf16_lossy(&[unit])
}

/// The collected UTF-16 text as a string.
fn units_text(units: &[u16]) -> String {
    String::from_utf16_lossy(units)
}

/// [3] S.
fn is_whitespace(unit: u16) -> bool {
    matches!(unit, 0x20 | 0x0A | 0x09 | 0x0D)
}

/// A literal's delimiter: `"` or `'`.
fn is_quote(unit: u16) -> bool {
    unit == u16::from(b'"') || unit == u16::from(b'\'')
}

#[cfg(test)]
pub(crate) mod test_support;
