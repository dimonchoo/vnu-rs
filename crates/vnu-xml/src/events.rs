//! The SAX-like events and diagnostics the parser reports.

/// A 1-based line and column, columns counted in UTF-16 units, as the Java locator gives
/// them: the location of the last character the parser consumed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub line: u32,
    pub column: u32,
}

/// How bad a diagnostic is. A `Fatal` one ends the parse; nothing follows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Fatal,
    Error,
    Warning,
}

impl Severity {
    /// The lowercase name: `fatal`, `error` or `warning`.
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Fatal => "fatal",
            Severity::Error => "error",
            Severity::Warning => "warning",
        }
    }
}

/// A parser message. `position` is `None` before the first character was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub message: String,
    pub position: Option<Position>,
}

/// An attribute of a start tag. Namespace declarations (`xmlns`, `xmlns:*`) are not
/// reported as attributes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribute {
    /// The namespace name, empty for no namespace.
    pub ns_uri: String,
    pub local: String,
    pub qname: String,
    pub value: String,
    /// The type the internal subset declared (`CDATA`, `ID`, `NMTOKEN`, an enumeration
    /// such as `(a|b)`), `CDATA` when undeclared.
    pub declared_type: String,
    /// False for a default value the internal subset added.
    pub specified: bool,
}

/// Receives the document's events in order. Every method has an empty default.
pub trait XmlHandler {
    fn start_element(
        &mut self,
        _ns_uri: &str,
        _local: &str,
        _qname: &str,
        _attributes: &[Attribute],
        _position: Option<Position>,
    ) {
    }

    fn end_element(
        &mut self,
        _ns_uri: &str,
        _local: &str,
        _qname: &str,
        _position: Option<Position>,
    ) {
    }

    /// Character data, CDATA sections included. A run of text may arrive in pieces.
    fn characters(&mut self, _text: &str, _position: Option<Position>) {}

    /// A processing instruction other than the XML declaration (`xml-stylesheet`
    /// included).
    fn processing_instruction(&mut self, _target: &str, _data: &str, _position: Option<Position>) {}

    fn comment(&mut self, _text: &str, _position: Option<Position>) {}

    /// The document type declaration, reported before its internal subset is read.
    fn doctype(
        &mut self,
        _name: &str,
        _public_id: Option<&str>,
        _system_id: Option<&str>,
        _position: Option<Position>,
    ) {
    }

    /// The end of the document type declaration, after its `>`.
    fn end_doctype(&mut self, _position: Option<Position>) {}

    /// The start of a CDATA section, after `<![CDATA[`.
    fn start_cdata(&mut self, _position: Option<Position>) {}

    /// The end of a CDATA section, after `]]>` and the section's text.
    fn end_cdata(&mut self, _position: Option<Position>) {}

    /// A reference to an internal general entity in content, after its `;`: the
    /// entity's replacement text is read next. Predefined entities are reported too.
    fn start_entity(&mut self, _name: &str, _position: Option<Position>) {}

    /// The end of the replacement text `start_entity` announced; the position is the
    /// replacement text's last character.
    fn end_entity(&mut self, _name: &str, _position: Option<Position>) {}

    /// The document's text as it is decoded, in order and before line ends are
    /// normalized.
    fn source_text(&mut self, _units: &[u16]) {}

    fn diagnostic(&mut self, _diagnostic: Diagnostic) {}
}
