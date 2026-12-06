//! Literals and references: quoted values, character references, general and
//! parameter entity references.
//!
//! Spec: XML 1.0 [9] EntityValue, [10] AttValue, [11] SystemLiteral, [12] PubidLiteral,
//! [66] CharRef, [68] EntityRef, [69] PEReference, 3.3.3 Attribute-Value Normalization,
//! 4.4 XML Processor Treatment of Entities.

use std::rc::Rc;

use super::{Entity, Parser, Step, is_quote, unit_text};
use crate::events::XmlHandler;
use crate::messages::{self, with_found};

const SPACE: u16 = 0x20;
const AMPERSAND: u16 = b'&' as u16;
/// The attribute type whose values are not normalized further.
pub(super) const CDATA_TYPE: &str = "CDATA";

/// How `read_literal` treats the characters of a quoted value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Literal(u16);

impl Literal {
    /// Expand general entity references (attribute values).
    pub(super) const ENTITY_REF: Literal = Literal(1);
    /// Trim and collapse spaces (tokenized attribute types, public ids).
    pub(super) const NORMALIZE: Literal = Literal(1 << 1);
    /// White space becomes spaces and `<` is an error ([10] AttValue).
    pub(super) const ATTRIBUTE: Literal = Literal(1 << 2);
    /// `%` is plain text.
    pub(super) const DISABLE_PE: Literal = Literal(1 << 3);
    /// `&#` is plain text.
    pub(super) const DISABLE_CREF: Literal = Literal(1 << 4);
    /// `&name;` is plain text.
    pub(super) const DISABLE_EREF: Literal = Literal(1 << 5);
    /// Line ends become spaces ([12] PubidLiteral).
    pub(super) const PUBID: Literal = Literal(1 << 6);
    /// No references at all: the XML declaration and external identifiers.
    pub(super) const DECLARATION: Literal =
        Literal(Self::DISABLE_CREF.0 | Self::DISABLE_PE.0 | Self::DISABLE_EREF.0);
    /// An entity value ([9]): character references expanded, `&name;` kept.
    pub(super) const ENTITY_VALUE: Literal = Literal(0);

    pub(super) const fn with(self, other: Literal) -> Literal {
        Literal(self.0 | other.0)
    }

    /// Adds `NORMALIZE` for an attribute of a declared type other than CDATA (3.3.3).
    pub(super) fn for_attribute_type(self, kind: &str) -> Literal {
        if kind == CDATA_TYPE {
            self
        } else {
            self.with(Literal::NORMALIZE)
        }
    }

    fn has(self, other: Literal) -> bool {
        self.0 & other.0 != 0
    }
}

impl<H: XmlHandler> Parser<'_, H> {
    /// Reads a quoted value. It ends at its quote only in the input it started in,
    /// so a quote from an entity's replacement text does not end it.
    pub(super) fn read_literal(&mut self, flags: Literal) -> Step<String> {
        let start_line = self.input.loc.line;
        let saved = self.expand_pe;
        let delimiter = self.read_ch()?;
        if !is_quote(delimiter) {
            let message = with_found(messages::QUOTE_EXPECTED, Some(&unit_text(delimiter)), None);
            return Err(self.fatal(message));
        }
        self.in_literal = true;
        if flags.has(Literal::DISABLE_PE) {
            self.expand_pe = false;
        }
        let body = self.literal_body(delimiter, flags);
        self.eof_as(body, || {
            let delimiter = unit_text(delimiter);
            with_found(&messages::unterminated(start_line), None, Some(&delimiter))
        })?;
        self.in_literal = false;
        self.expand_pe = saved;
        if flags.has(Literal::NORMALIZE) {
            normalize_spaces(&mut self.data);
        }
        Ok(self.take_data())
    }

    fn literal_body(&mut self, delimiter: u16, flags: Literal) -> Step<()> {
        let serial = self.input.serial;
        let mut unit = self.read_ch()?;
        while unit != delimiter || self.input.serial != serial {
            match unit {
                0x0A | 0x0D if flags.has(Literal::ATTRIBUTE.with(Literal::PUBID)) => unit = SPACE,
                0x09 if flags.has(Literal::ATTRIBUTE) => unit = SPACE,
                AMPERSAND => {
                    let next = self.read_ch()?;
                    if next == u16::from(b'#') && flags.has(Literal::DISABLE_CREF) {
                        self.data.push(AMPERSAND);
                        unit = next;
                    } else {
                        self.literal_reference(next, flags)?;
                        unit = self.read_ch()?;
                        continue;
                    }
                }
                0x3C if flags.has(Literal::ATTRIBUTE) => {
                    return Err(self.fatal(messages::LT_IN_ATTRIBUTE.to_string()));
                }
                _ => {}
            }
            self.data.push(unit);
            unit = self.read_ch()?;
        }
        Ok(())
    }

    /// A reference in a literal; `next` is the character after `&`.
    fn literal_reference(&mut self, next: u16, flags: Literal) -> Step<()> {
        if next == u16::from(b'#') {
            return self.parse_char_ref();
        }
        self.unread(next)?;
        if flags.has(Literal::ENTITY_REF) {
            self.parse_entity_ref(false)
        } else if flags.has(Literal::DISABLE_EREF) {
            self.data.push(AMPERSAND);
            Ok(())
        } else {
            let name = self.read_nmtoken(true)?;
            self.require(b';')?;
            self.data.push(AMPERSAND);
            self.data.extend(name.encode_utf16());
            self.data.push(u16::from(b';'));
            Ok(())
        }
    }

    /// [66] CharRef after `&#`: appends the character to `data`.
    pub(super) fn parse_char_ref(&mut self) -> Step<()> {
        let c = self.read_char_ref()?;
        let mut units = [0; 2];
        self.data.extend_from_slice(c.encode_utf16(&mut units));
        Ok(())
    }

    /// Reads a character reference after `&#` and checks it against [2] Char.
    fn read_char_ref(&mut self) -> Step<char> {
        let value = self.read_char_ref_value()?;
        self.check_char_ref(value)
    }

    /// Reads the digits of a character reference after `&#` up to `;`.
    fn read_char_ref_value(&mut self) -> Step<i32> {
        let radix = if self.try_read(b'x')? { 16 } else { 10 };
        let mut value: i32 = 0;
        loop {
            let unit = self.read_ch()?;
            if unit == u16::from(b';') {
                break;
            }
            let digit = char::from_u32(u32::from(unit)).and_then(|c| c.to_digit(radix));
            let Some(digit) = digit else {
                let message = with_found(
                    messages::ILLEGAL_CHAR_REF_CHAR,
                    Some(&unit_text(unit)),
                    None,
                );
                return Err(self.fatal(message));
            };
            // Java parity: the value wraps like a Java int.
            value = value.wrapping_mul(radix as i32).wrapping_add(digit as i32);
        }
        Ok(value)
    }

    /// The character a reference's `value` names: fatal unless it is a [2] Char,
    /// with warnings for C1 controls and private use.
    fn check_char_ref(&mut self, value: i32) -> Step<char> {
        let legal = u32::try_from(value)
            .ok()
            .filter(|_| !is_illegal_char_ref(value))
            .and_then(char::from_u32);
        let Some(c) = legal else {
            return Err(self.fatal(messages::illegal_char_ref(value)));
        };
        if (0x7F..=0x9F).contains(&value) {
            self.warn(messages::char_ref_control(value));
        }
        if is_private_use(value) {
            self.warn_private_use();
        }
        Ok(c)
    }

    /// [68] EntityRef after `&`. In content (`external_allowed`) an external entity is
    /// skipped; in an attribute value it is an error.
    pub(super) fn parse_entity_ref(&mut self, external_allowed: bool) -> Step<()> {
        let name = self.read_nmtoken(true)?;
        self.require(b';')?;
        match self.entities.get(&name).cloned() {
            None => {
                let message = messages::undeclared_entity(&name);
                if self.skipped_pe && !self.standalone {
                    self.error(message);
                    Ok(())
                } else {
                    Err(self.fatal(message))
                }
            }
            Some(Entity::Internal(text)) => self.push_entity(&name, &text, external_allowed),
            Some(Entity::External) if external_allowed => Ok(()),
            Some(Entity::Unparsed) if external_allowed => {
                let message = with_found(messages::UNPARSED_IN_CONTENT, Some(&name), None);
                Err(self.fatal(message))
            }
            Some(Entity::External | Entity::Unparsed) => {
                let message = with_found(messages::EXTERNAL_IN_ATTRIBUTE, Some(&name), None);
                Err(self.fatal(message))
            }
        }
    }

    /// Reads an internal entity's replacement text next. Like the Java parser, the text
    /// is first scanned for malformed references, which moves the locator of the
    /// entity's input; the scan then starts over from the text's start. An entity in
    /// content (`in_content`) is reported to the handler once a document type
    /// declaration has been read.
    fn push_entity(&mut self, name: &str, text: &[u16], in_content: bool) -> Step<()> {
        self.push_input(Some(Rc::from(name)), text.to_vec())?;
        if in_content && self.report_entities {
            self.input.reported = true;
            let position = self.position();
            self.handler.start_entity(name, position);
        }
        let first = self.read_ch()?;
        self.unread(first)?;
        let serial = self.input.serial;
        let mark = self.input.pos;
        let end = mark + text.len();
        let mut index = mark;
        while index < end {
            index += 1;
            if self.read_ch()? != AMPERSAND {
                continue;
            }
            let after = self.read_ch()?;
            if after == u16::from(b'#') {
                self.read_char_ref()?;
            } else if char::from_u32(u32::from(after)).is_some_and(char::is_alphabetic) {
                self.unread(after)?;
                self.read_nmtoken(true)?;
                self.require(b';')?;
            } else {
                return Err(self.fatal(messages::MALFORMED_ENTITY_REF.to_string()));
            }
            if self.input.serial != serial || self.input.pos >= end {
                break;
            }
            index = self.input.pos + 1;
        }
        if self.input.serial == serial {
            self.input.pos = mark;
        }
        Ok(())
    }

    /// [69] PEReference after `%`. Outside a literal the replacement text is padded
    /// with spaces; an external parameter entity is skipped, which turns later
    /// declarations off.
    pub(super) fn parse_pe_reference(&mut self) -> Step<()> {
        let name = format!("%{}", self.read_nmtoken(true)?);
        self.require(b';')?;
        match self.parameter_entities.get(&name).cloned() {
            None => {
                self.error(messages::undeclared_pe(&name));
                Ok(())
            }
            Some(Entity::Internal(text)) => {
                let mut units = Vec::with_capacity(text.len() + 2);
                if !self.in_literal {
                    units.push(SPACE);
                }
                units.extend_from_slice(&text);
                if !self.in_literal {
                    units.push(SPACE);
                }
                self.push_input(Some(Rc::from(name.as_str())), units)
            }
            Some(Entity::External | Entity::Unparsed) => {
                self.skipped_pe = true;
                if self.in_literal {
                    Ok(())
                } else {
                    self.push_input(None, vec![SPACE, SPACE])
                }
            }
        }
    }
}

/// [2] Char for a character reference's value.
fn is_illegal_char_ref(value: i32) -> bool {
    (value < 0x20 && !matches!(value, 0x09 | 0x0A | 0x0D))
        || (0xD800..=0xDFFF).contains(&value)
        || value == 0xFFFE
        || value == 0xFFFF
        || value > 0x10FFFF
}

fn is_private_use(value: i32) -> bool {
    (0xE000..=0xF8FF).contains(&value)
        || (0xF0000..=0xFFFFD).contains(&value)
        || (0x100000..=0x10FFFD).contains(&value)
}

/// 3.3.3: trims spaces and collapses each run of them to one.
fn normalize_spaces(units: &mut Vec<u16>) {
    let mut kept = 0;
    let mut pending_space = false;
    for index in 0..units.len() {
        let unit = units[index];
        if unit == SPACE {
            pending_space = kept > 0;
            continue;
        }
        if pending_space {
            units[kept] = SPACE;
            kept += 1;
            pending_space = false;
        }
        units[kept] = unit;
        kept += 1;
    }
    units.truncate(kept);
}

#[cfg(test)]
mod tests {
    use super::normalize_spaces;
    use crate::parser::test_support::{diagnostics, events};

    #[test]
    fn normalize_trims_and_collapses() {
        let mut units: Vec<u16> = "  a   b c  ".encode_utf16().collect();
        normalize_spaces(&mut units);
        assert_eq!(String::from_utf16_lossy(&units), "a b c");
    }

    #[test]
    fn char_refs_expand_in_content_and_attributes() {
        let log = events("<a b='&#x41;&#66;'>&#67;&#x1F600;</a>");
        assert!(log.contains(&"start a b=AB".to_string()), "{log:?}");
        assert!(log.contains(&"text C\u{1F600}".to_string()), "{log:?}");
    }

    #[test]
    fn illegal_char_refs_are_fatal() {
        assert_eq!(
            diagnostics("<a>&#1;</a>"),
            ["fatal 1:7 illegal XML character reference U+1"]
        );
        assert_eq!(
            diagnostics("<a>&#xZ;</a>"),
            ["fatal 1:7 illegal character in character reference (found \u{201c}Z\u{201d})"]
        );
    }

    #[test]
    fn predefined_entities_expand() {
        let log = events("<a b='&lt;&amp;'>&gt;&quot;&apos;</a>");
        assert!(log.contains(&"start a b=<&".to_string()), "{log:?}");
        assert!(log.contains(&"text >\"'".to_string()), "{log:?}");
    }

    #[test]
    fn undeclared_entity_is_fatal() {
        assert_eq!(
            diagnostics("<a>&nbsp;</a>"),
            ["fatal 1:9 reference to undeclared general entity nbsp"]
        );
    }

    #[test]
    fn internal_entities_nest_and_recursion_is_fatal() {
        let log = events("<!DOCTYPE a [<!ENTITY x 'X&y;'><!ENTITY y 'Y'>]><a>&x;</a>");
        assert!(log.contains(&"text XY".to_string()), "{log:?}");
        let found = diagnostics("<!DOCTYPE a [<!ENTITY x '&y;'><!ENTITY y '&x;'>]><a>&x;</a>");
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].contains("recursive reference to entity"),
            "{found:?}"
        );
    }

    /// Builds a DTD where each entity references the one before it `fanout` times.
    fn nested_entities(levels: usize, fanout: usize, seed: &str) -> String {
        let mut doc = format!("<!DOCTYPE a [<!ENTITY e0 '{seed}'>");
        for level in 1..levels {
            let refs = format!("&e{};", level - 1).repeat(fanout);
            doc.push_str(&format!("<!ENTITY e{level} '{refs}'>"));
        }
        doc.push_str(&format!("]><a>&e{};</a>", levels - 1));
        doc
    }

    const EXPANSION_FATAL: &str =
        "Entity expansion too large. Stopping to protect against denial of service attacks.";

    #[test]
    fn billion_laughs_is_fatal() {
        let found = diagnostics(&nested_entities(10, 10, "lol"));
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].ends_with(EXPANSION_FATAL), "{found:?}");
    }

    #[test]
    fn quadratic_blowup_is_fatal() {
        let big = "x".repeat(50_000);
        let refs = "&big;".repeat(50_000);
        let doc = format!("<!DOCTYPE a [<!ENTITY big '{big}'>]><a b='{refs}'/>");
        let found = diagnostics(&doc);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].ends_with(EXPANSION_FATAL), "{found:?}");
    }

    #[test]
    fn modest_expansion_is_allowed() {
        assert!(diagnostics(&nested_entities(4, 10, "lol")).is_empty());
        let doc = format!("<a>{}</a>", "&amp;".repeat(100_000));
        assert!(diagnostics(&doc).is_empty());
    }

    #[test]
    fn lt_in_attribute_is_fatal() {
        assert_eq!(
            diagnostics("<a b='<'/>"),
            ["fatal 1:7 attribute values may not contain '<'"]
        );
    }

    #[test]
    fn unterminated_literal() {
        assert_eq!(
            diagnostics("<a b='x"),
            [
                "fatal 1:7 end of input while looking for delimiter (started on line 1) (expected \u{201c}'\u{201d})"
            ]
        );
    }
}
