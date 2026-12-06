//! Elements and their content, with namespace processing of the tags.
//!
//! Spec: XML 1.0 [14] CharData, [18] CDSect, [39] element, [40] STag, [41] Attribute,
//! [42] ETag, [43] content, [44] EmptyElemTag, WFC: Unique Att Spec, WFC: Element Type
//! Match; Namespaces in XML 1.0 [1] NSAttName, NSC: Prefix Declared.

use super::refs::{CDATA_TYPE, Literal};
use super::{Parser, Step, unit_text, units_text};
use crate::events::{Attribute, Position, XmlHandler};
use crate::messages::{self, with_found};
use crate::namespaces::{self, Declaration};

/// Why a run of character data ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TextEnd {
    /// At `&` or `<`, which come next.
    Markup,
    /// At `]]>`.
    CdataEnd,
    /// At the end of the input's buffer.
    Buffer,
}

impl<H: XmlHandler> Parser<'_, H> {
    /// [39] element for the root, after its `<`. Open elements are kept on a stack, so
    /// nesting depth costs no recursion.
    pub(super) fn parse_root_element(&mut self) -> Step<()> {
        let mut open: Vec<String> = Vec::new();
        self.parse_start_tag(&mut open)?;
        while !open.is_empty() {
            self.parse_char_data()?;
            let unit = self.read_ch()?;
            if unit == u16::from(b'&') {
                self.parse_content_reference()?;
            } else if unit == u16::from(b'<') {
                self.flush_data();
                let next = self.read_ch()?;
                match u8::try_from(next) {
                    Ok(b'!') => self.parse_comment_or_cdata()?,
                    Ok(b'?') => self.parse_pi()?,
                    Ok(b'/') => {
                        // The loop runs only while an element is open.
                        let Some(qname) = open.pop() else { break };
                        self.parse_end_tag(&qname)?;
                    }
                    _ => {
                        self.unread(next)?;
                        self.parse_start_tag(&mut open)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// A reference in content, after `&`.
    fn parse_content_reference(&mut self) -> Step<()> {
        let next = self.read_ch()?;
        if next == u16::from(b'#') {
            self.parse_char_ref()?;
            self.flush_data();
            return Ok(());
        }
        self.unread(next)?;
        self.parse_entity_ref(true)
    }

    /// After `<!` in content: [15] Comment or [18] CDSect.
    fn parse_comment_or_cdata(&mut self) -> Step<()> {
        let unit = self.read_ch()?;
        if unit == u16::from(b'-') {
            self.require(b'-')?;
            return self.parse_comment();
        }
        if unit == u16::from(b'[') {
            self.require_str("CDATA[")?;
            let position = self.position();
            self.handler.start_cdata(position);
            self.parse_until("]]>")?;
            self.flush_data();
            let position = self.position();
            self.handler.end_cdata(position);
            return Ok(());
        }
        let message = with_found(
            messages::COMMENT_OR_CDATA_EXPECTED,
            Some(&unit_text(unit)),
            None,
        );
        Err(self.fatal(message))
    }

    /// [40] STag or [44] EmptyElemTag after `<`. A start tag with content goes on
    /// `open`; an empty element is reported as started and ended.
    fn parse_start_tag(&mut self, open: &mut Vec<String>) -> Step<()> {
        let qname = self.read_nmtoken(true)?;
        self.namespaces.push_context();
        let mut attributes = std::mem::take(&mut self.attributes);
        attributes.clear();
        let mut white = self.try_whitespace()?;
        let mut unit = self.read_ch()?;
        while unit != u16::from(b'/') && unit != u16::from(b'>') {
            self.unread(unit)?;
            if !white {
                return Err(self.fatal(messages::WS_BETWEEN_ATTRIBUTES.to_string()));
            }
            let attribute = self.parse_attribute(&qname, &attributes)?;
            self.declare_namespace(&attribute)?;
            attributes.push(attribute);
            white = self.try_whitespace()?;
            unit = self.read_ch()?;
        }
        self.add_default_attributes(&qname, &mut attributes)?;
        let is_empty = unit == u16::from(b'/');
        if is_empty {
            self.require(b'>')?;
        }
        self.report_start_element(&qname, &mut attributes)?;
        self.attributes = attributes;
        if is_empty {
            self.report_end_element(&qname)?;
        } else {
            open.push(qname);
        }
        Ok(())
    }

    /// [41] Attribute. Values of attributes declared with a type other than CDATA are
    /// normalized further (3.3.3).
    fn parse_attribute(&mut self, element: &str, earlier: &[Attribute]) -> Step<Attribute> {
        let qname = self.read_nmtoken(true)?;
        let declared_type = self
            .attribute_decl(element, &qname)
            .map_or(CDATA_TYPE, |decl| decl.kind.as_str())
            .to_string();
        self.parse_eq()?;
        let flags = Literal::ATTRIBUTE
            .with(Literal::ENTITY_REF)
            .for_attribute_type(&declared_type);
        let value = self.read_literal(flags)?;
        if earlier.iter().any(|attribute| attribute.qname == qname) {
            let message = with_found(messages::DUPLICATE_ATTRIBUTE, Some(&qname), None);
            return Err(self.fatal(message));
        }
        Ok(unresolved_attribute(qname, value, declared_type, true))
    }

    /// Adds the declared defaults of attributes the tag did not specify.
    fn add_default_attributes(
        &mut self,
        element: &str,
        attributes: &mut Vec<Attribute>,
    ) -> Step<()> {
        let Some(decls) = self.attribute_decls.get(element) else {
            return Ok(());
        };
        let defaults: Vec<Attribute> = decls
            .iter()
            .filter(|decl| {
                !attributes
                    .iter()
                    .any(|attribute| attribute.qname == decl.name)
            })
            .filter_map(|decl| {
                decl.default.as_ref().map(|value| {
                    unresolved_attribute(decl.name.clone(), value.clone(), decl.kind.clone(), false)
                })
            })
            .collect();
        for attribute in defaults {
            self.declare_namespace(&attribute)?;
            attributes.push(attribute);
        }
        Ok(())
    }

    fn attribute_decl(&self, element: &str, name: &str) -> Option<&super::AttributeDecl> {
        self.attribute_decls
            .get(element)?
            .iter()
            .find(|decl| decl.name == name)
    }

    /// Binds the prefix a namespace declaration attribute declares.
    fn declare_namespace(&mut self, attribute: &Attribute) -> Step<()> {
        match namespaces::declaration(&attribute.qname) {
            None => Ok(()),
            Some(Declaration::Default) => self.bind_prefix("", &attribute.value),
            Some(Declaration::Prefixed("")) => {
                Err(self.fatal(messages::MISSING_NS_PREFIX.to_string()))
            }
            Some(Declaration::Prefixed(_)) if attribute.value.is_empty() => {
                self.error(messages::missing_ns_uri(&attribute.qname));
                Ok(())
            }
            Some(Declaration::Prefixed(prefix)) => self.bind_prefix(prefix, &attribute.value),
        }
    }

    fn bind_prefix(&mut self, prefix: &str, uri: &str) -> Step<()> {
        if namespaces::is_relative(uri) {
            self.warn(messages::relative_ns_uri(uri));
        }
        if let Some(message) = namespaces::binding_error(prefix, uri) {
            return Err(self.fatal(message));
        }
        self.namespaces.declare(prefix, uri);
        Ok(())
    }

    /// Resolves the names of the tag and reports it. Namespace declarations are not
    /// passed on as attributes.
    fn report_start_element(&mut self, qname: &str, attributes: &mut Vec<Attribute>) -> Step<()> {
        attributes.retain(|attribute| namespaces::declaration(&attribute.qname).is_none());
        for attribute in attributes.iter_mut() {
            if attribute.qname == ":" {
                return Err(self.fatal(messages::SINGLE_COLON_NAME.to_string()));
            }
            let Some((uri, local)) = self.namespaces.resolve(&attribute.qname, true) else {
                return Err(self.fatal(messages::undeclared_attribute_prefix(&attribute.qname)));
            };
            attribute.local = local.to_string();
            attribute.ns_uri = uri;
        }
        let (uri, local) = self.resolve_element(qname)?;
        let position = self.position();
        self.handler
            .start_element(&uri, local, qname, attributes, position);
        Ok(())
    }

    /// The namespace URI and local name of an element; an undeclared prefix is fatal.
    fn resolve_element<'q>(&mut self, qname: &'q str) -> Step<(String, &'q str)> {
        match self.namespaces.resolve(qname, false) {
            Some(resolved) => Ok(resolved),
            None => Err(self.fatal(messages::undeclared_element_prefix(qname))),
        }
    }

    fn report_end_element(&mut self, qname: &str) -> Step<()> {
        let (uri, local) = self.resolve_element(qname)?;
        let position = self.position();
        self.handler.end_element(&uri, local, qname, position);
        self.namespaces.pop_context();
        Ok(())
    }

    /// [42] ETag after `</`: the name must be the open element's.
    fn parse_end_tag(&mut self, qname: &str) -> Step<()> {
        self.require_str(qname)?;
        self.skip_whitespace()?;
        self.require(b'>')?;
        self.report_end_element(qname)
    }

    /// [14] CharData: reported straight from the input's buffer, up to the next `&` or
    /// `<`, which is left unread.
    fn parse_char_data(&mut self) -> Step<()> {
        loop {
            let (end, index) = self.scan_text()?;
            self.report_text(index);
            match end {
                TextEnd::Markup => return Ok(()),
                TextEnd::CdataEnd => {
                    return Err(self.fatal(messages::CDATA_END_IN_TEXT.to_string()));
                }
                TextEnd::Buffer => {
                    let unit = self.read_ch()?;
                    self.unread(unit)?;
                }
            }
        }
    }

    /// Scans the buffer from its position and gives where the text ends and why.
    fn scan_text(&mut self) -> Step<(TextEnd, usize)> {
        let mut index = self.input.pos;
        while index < self.input.len {
            self.input.loc.advance();
            let unit = self.input.buf[index];
            match unit {
                0x0A => self.input.loc.newline_next = true,
                0x09 | 0x0D | 0x20 => {}
                0x26 | 0x3C => {
                    self.input.loc.rollback();
                    return Ok((TextEnd::Markup, index));
                }
                0x5D if self.input.carried.is_none() => {
                    // Java parity: near the window's end the text so far is reported
                    // and the `]` is carried, which turns the check off for the rest
                    // of the window; the units looked at past the end are stale.
                    if index + 2 >= self.input.len {
                        self.report_text(index);
                        self.input.carried = Some(u16::from(b']'));
                    }
                    if starts_cdata_end(&self.input.buf, index) {
                        self.input.loc.rollback();
                        return Ok((TextEnd::CdataEnd, index));
                    }
                }
                0x5D => {}
                _ => self.check_char(unit)?,
            }
            index += 1;
        }
        Ok((TextEnd::Buffer, index))
    }

    /// Reports the buffer's text from its position up to `end`.
    fn report_text(&mut self, end: usize) {
        if end == self.input.pos {
            return;
        }
        let text = units_text(&self.input.buf[self.input.pos..end]);
        let position = self.text_position();
        self.handler.characters(&text, position);
        self.input.pos = end;
    }

    /// Reports the text collected in `data` (a CDATA section or character reference).
    fn flush_data(&mut self) {
        if self.data.is_empty() {
            return;
        }
        let text = self.take_data();
        let position = self.text_position();
        self.handler.characters(&text, position);
    }

    /// Text events are placed at the character before the last one read.
    fn text_position(&self) -> Option<Position> {
        let (line, column) = self.input.loc.previous();
        (line > 0).then_some(Position { line, column })
    }
}

/// Whether the `]` at `index` starts `]]>`.
fn starts_cdata_end(buf: &[u16], index: usize) -> bool {
    buf.get(index + 1) == Some(&u16::from(b']')) && buf.get(index + 2) == Some(&u16::from(b'>'))
}

/// An attribute whose namespace is not resolved yet.
fn unresolved_attribute(
    qname: String,
    value: String,
    declared_type: String,
    specified: bool,
) -> Attribute {
    Attribute {
        ns_uri: String::new(),
        local: String::new(),
        qname,
        value,
        declared_type,
        specified,
    }
}

#[cfg(test)]
mod tests {
    use crate::parser::test_support::{diagnostics, events, marks};

    #[test]
    fn lexical_marks_and_source_text() {
        let source = "<!DOCTYPE a [<!ENTITY e 'xy'>]>\r\n<a>&e;<![CDATA[c]]>&#65;</a>";
        let (log, text) = marks(source);
        assert_eq!(
            log,
            [
                "doctype) 1:31",
                "entity( e 2:6",
                // The replacement text is scanned twice, as in Java.
                "entity) e 2:10",
                "cdata( 2:15",
                "cdata) 2:19",
            ]
        );
        assert_eq!(text, source);
    }

    #[test]
    fn entities_are_reported_only_after_a_doctype() {
        let (log, _) = marks("<a>&amp;</a>");
        assert!(log.is_empty(), "{log:?}");
    }

    #[test]
    fn elements_attributes_and_text() {
        let log = events("<a x='1'><b/>t<![CDATA[<c>]]><!--n--><?p d?></a>");
        assert_eq!(
            log,
            [
                "start a x=1",
                "start b",
                "end b",
                "text t<c>",
                "comment n",
                "pi p d",
                "end a",
            ]
        );
    }

    #[test]
    fn namespaces_resolve() {
        let log = events("<a xmlns='urn:a' xmlns:p='urn:p' p:x='1'><p:b/></a>");
        assert_eq!(log[0], "start {urn:a}a {urn:p}x=1");
        assert_eq!(log[1], "start {urn:p}b");
    }

    #[test]
    fn undeclared_prefixes_are_fatal() {
        assert_eq!(
            diagnostics("<p:a/>"),
            ["fatal 1:6 undeclared element prefix in: p:a"]
        );
        assert_eq!(
            diagnostics("<a p:x='1'/>"),
            ["fatal 1:12 undeclared attribute prefix in: p:x"]
        );
    }

    #[test]
    fn duplicate_attribute_is_fatal() {
        assert_eq!(
            diagnostics("<a x='1' x='2'/>"),
            ["fatal 1:14 duplicate attribute (found \u{201c}x\u{201d})"]
        );
    }

    #[test]
    fn mismatched_end_tag_is_fatal() {
        assert_eq!(
            diagnostics("<a></b>"),
            ["fatal 1:6 required character (found \u{201c}b\u{201d}) (expected \u{201c}a\u{201d})"]
        );
    }

    #[test]
    fn cdata_end_in_text_is_fatal() {
        assert_eq!(
            diagnostics("<a>x]]>y</a>"),
            ["fatal 1:4 character data may not contain ']]>'"]
        );
    }

    #[test]
    fn attributes_need_whitespace_and_quotes() {
        assert_eq!(
            diagnostics("<a x='1'y='2'/>"),
            ["fatal 1:8 need whitespace between attributes"]
        );
        assert_eq!(
            diagnostics("<a x=1/>"),
            ["fatal 1:6 expected '\"' or \"'\" (found \u{201c}1\u{201d})"]
        );
    }

    #[test]
    fn text_after_root_and_missing_root() {
        assert_eq!(
            diagnostics("<a/>x"),
            ["fatal 1:5 unexpected characters after document end (found \u{201c}x\u{201d})"]
        );
        assert_eq!(
            diagnostics(""),
            ["fatal - Empty document, with no root element."]
        );
    }
}
