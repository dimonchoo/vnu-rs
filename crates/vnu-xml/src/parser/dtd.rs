//! The document type declaration and its internal subset. External subsets and
//! external entities are never fetched: like the Java parser without a resolver for
//! them, they are skipped, and a skipped parameter entity or subset turns the
//! declarations after it off.
//!
//! Spec: XML 1.0 [28] doctypedecl, [29] markupdecl, [45]-[51] element declarations,
//! [52]-[60] attribute-list declarations, [70]-[76] entity declarations,
//! [75] ExternalID, [82] NotationDecl, WFC: PEs in Internal Subset.

use std::collections::hash_map::Entry;
use std::rc::Rc;

use super::refs::Literal;
use super::{AttributeDecl, Entity, Parser, Step, is_quote, unit_text};
use crate::events::XmlHandler;
use crate::messages::{self, with_found};

/// The attribute types of [54] StringType and [56] TokenizedType.
const NAMED_TYPES: &[&str] = &[
    "CDATA", "ID", "IDREF", "IDREFS", "ENTITY", "ENTITIES", "NMTOKEN", "NMTOKENS",
];

/// The characters [13] PubidChar allows besides ASCII letters.
const PUBID_EXTRA: &str = " \r\n0123456789-'()+,./:=?;!*#@$_%";

/// [75] ExternalID or [83] PublicID.
#[derive(Debug, Default)]
struct ExternalIds {
    public_id: Option<String>,
    system_id: Option<String>,
}

/// One content-model group being read: the input it started in and its separator.
struct Group {
    serial: u32,
    separator: Option<u16>,
}

impl<H: XmlHandler> Parser<'_, H> {
    /// [28] doctypedecl after `<!DOCTYPE`.
    pub(super) fn parse_doctype(&mut self) -> Step<()> {
        self.require_whitespace()?;
        let name = self.read_nmtoken(true)?;
        self.skip_whitespace()?;
        let ids = self.read_external_ids(false, true)?;
        let position = self.position();
        self.handler.doctype(
            &name,
            ids.public_id.as_deref(),
            ids.system_id.as_deref(),
            position,
        );
        self.skip_whitespace()?;
        if self.try_read(b'[')? {
            self.parse_internal_subset()?;
        }
        self.skip_whitespace()?;
        self.require(b'>')?;
        let position = self.position();
        self.handler.end_doctype(position);
        self.report_entities = true;
        if ids.system_id.is_some() {
            // The external subset is skipped.
            self.skipped_pe = true;
        }
        Ok(())
    }

    /// [28b] intSubset after `[`, through `]`.
    fn parse_internal_subset(&mut self) -> Step<()> {
        loop {
            self.expand_pe = true;
            self.skip_whitespace()?;
            self.expand_pe = false;
            if self.try_read(b']')? {
                return Ok(());
            }
            self.pe_is_error = true;
            self.expand_pe = true;
            self.parse_markup_decl()?;
            self.pe_is_error = false;
            self.expand_pe = false;
        }
    }

    /// [29] markupdecl. A declaration must end in the input it started in.
    fn parse_markup_decl(&mut self) -> Step<()> {
        let saved_pe = self.expand_pe;
        self.require(b'<')?;
        self.unread(u16::from(b'<'))?;
        self.expand_pe = false;
        let kind = if self.try_read_str(b"<!ELEMENT")? {
            Markup::Element
        } else if self.try_read_str(b"<!ATTLIST")? {
            Markup::Attlist
        } else if self.try_read_str(b"<!ENTITY")? {
            Markup::Entity
        } else if self.try_read_str(b"<!NOTATION")? {
            Markup::Notation
        } else if self.try_read_str(b"<?")? {
            Markup::Pi
        } else if self.try_read_str(b"<!--")? {
            Markup::Comment
        } else if self.try_read_str(b"<![")? {
            // Deviation: conditional sections from parameter entities are not read.
            return Err(self.fatal(messages::CONDITIONAL_IN_SUBSET.to_string()));
        } else {
            return Err(self.fatal(messages::MARKUP_DECL_EXPECTED.to_string()));
        };
        let serial = self.input.serial;
        self.expand_pe = saved_pe;
        match kind {
            Markup::Element => self.parse_element_decl()?,
            Markup::Attlist => self.parse_attlist_decl()?,
            Markup::Entity => self.parse_entity_decl()?,
            Markup::Notation => self.parse_notation_decl()?,
            Markup::Pi => self.parse_pi()?,
            Markup::Comment => self.parse_comment()?,
        }
        if self.input.serial != serial {
            self.error(messages::DECL_PE_NESTING.to_string());
        }
        Ok(())
    }

    /// [45] elementdecl after `<!ELEMENT`.
    fn parse_element_decl(&mut self) -> Step<()> {
        self.require_whitespace()?;
        self.read_nmtoken(true)?;
        self.require_whitespace()?;
        self.parse_content_spec()?;
        self.skip_whitespace()?;
        self.require(b'>')
    }

    /// [46] contentspec.
    fn parse_content_spec(&mut self) -> Step<()> {
        if self.try_read_str(b"EMPTY")? || self.try_read_str(b"ANY")? {
            return Ok(());
        }
        self.require(b'(')?;
        let serial = self.input.serial;
        self.skip_whitespace()?;
        if self.try_read_str(b"#PCDATA")? {
            self.parse_mixed(serial)
        } else {
            self.parse_children(serial)
        }
    }

    /// [51] Mixed after `(#PCDATA`.
    fn parse_mixed(&mut self, serial: u32) -> Step<()> {
        self.skip_whitespace()?;
        if self.try_read(b')')? {
            self.check_group_nesting(serial);
            self.try_read(b'*')?;
            return Ok(());
        }
        self.skip_whitespace()?;
        while !self.try_read(b')')? {
            self.require(b'|')?;
            self.skip_whitespace()?;
            self.read_nmtoken(true)?;
            self.skip_whitespace()?;
        }
        self.check_group_nesting(serial);
        self.require(b'*')
    }

    /// [47] children after the first `(`: [48] cp, [49] choice and [50] seq, nested
    /// groups kept on a stack.
    fn parse_children(&mut self, serial: u32) -> Step<()> {
        let mut groups = vec![Group {
            serial,
            separator: None,
        }];
        loop {
            self.skip_whitespace()?;
            if self.try_read(b'(')? {
                groups.push(Group {
                    serial: self.input.serial,
                    separator: None,
                });
                continue;
            }
            self.read_nmtoken(true)?;
            self.read_occurrence()?;
            // After a cp: a separator continues its group, `)` closes it.
            loop {
                self.skip_whitespace()?;
                let unit = self.read_ch()?;
                let Some(group) = groups.last_mut() else {
                    return Ok(());
                };
                if unit == u16::from(b')') {
                    let group_serial = group.serial;
                    groups.pop();
                    self.check_group_nesting(group_serial);
                    self.read_occurrence()?;
                    if groups.is_empty() {
                        return Ok(());
                    }
                    continue;
                }
                let is_separator = unit == u16::from(b',') || unit == u16::from(b'|');
                match group.separator {
                    None if is_separator => group.separator = Some(unit),
                    Some(separator) if separator == unit => {}
                    _ => {
                        let message =
                            with_found(messages::BAD_SEPARATOR, Some(&unit_text(unit)), None);
                        return Err(self.fatal(message));
                    }
                }
                break;
            }
        }
    }

    /// The optional `?`, `*` or `+` after a cp or group.
    fn read_occurrence(&mut self) -> Step<()> {
        let unit = self.read_ch()?;
        if !matches!(u8::try_from(unit), Ok(b'?' | b'*' | b'+')) {
            self.unread(unit)?;
        }
        Ok(())
    }

    /// Proper Group/PE Nesting: a group ends in the input it started in.
    fn check_group_nesting(&mut self, serial: u32) {
        if self.input.serial != serial {
            self.error(messages::GROUP_PE_NESTING.to_string());
        }
    }

    /// [52] AttlistDecl after `<!ATTLIST`.
    fn parse_attlist_decl(&mut self) -> Step<()> {
        self.require_whitespace()?;
        let element = self.read_nmtoken(true)?;
        let mut white = self.try_whitespace()?;
        while !self.try_read(b'>')? {
            if !white {
                return Err(self.fatal(messages::WS_BEFORE_ATTDEF.to_string()));
            }
            self.parse_att_def(&element)?;
            white = self.try_whitespace()?;
        }
        Ok(())
    }

    /// [53] AttDef.
    fn parse_att_def(&mut self, element: &str) -> Step<()> {
        let name = self.read_nmtoken(true)?;
        self.require_whitespace()?;
        let kind = self.read_att_type()?;
        self.require_whitespace()?;
        let default = self.parse_default_decl(&kind)?;
        if self.skipped_pe {
            return Ok(());
        }
        let decls = self.attribute_decls.entry(element.to_string()).or_default();
        if !decls.iter().any(|decl| decl.name == name) {
            decls.push(AttributeDecl {
                name,
                kind,
                default,
            });
        }
        Ok(())
    }

    /// [54] AttType: the type name, or the enumeration (`NOTATION (a|b)`, `(a|b)`).
    fn read_att_type(&mut self) -> Step<String> {
        if self.try_read(b'(')? {
            return self.parse_enumeration(false);
        }
        let name = self.read_nmtoken(true)?;
        if name == "NOTATION" {
            self.require_whitespace()?;
            self.require(b'(')?;
            let names = self.parse_enumeration(true)?;
            return Ok(format!("NOTATION {names}"));
        }
        if NAMED_TYPES.contains(&name.as_str()) {
            return Ok(name);
        }
        let message = with_found(messages::ILLEGAL_ATT_TYPE, Some(&name), None);
        Err(self.fatal(message))
    }

    /// [59] Enumeration or the names of [58] NotationType, after `(`.
    fn parse_enumeration(&mut self, is_names: bool) -> Step<String> {
        let mut text = String::from("(");
        self.skip_whitespace()?;
        text.push_str(&self.read_nmtoken(is_names)?);
        self.skip_whitespace()?;
        while !self.try_read(b')')? {
            self.require(b'|')?;
            text.push('|');
            self.skip_whitespace()?;
            text.push_str(&self.read_nmtoken(is_names)?);
            self.skip_whitespace()?;
        }
        text.push(')');
        Ok(text)
    }

    /// [60] DefaultDecl: the default value, if the declaration gives one.
    fn parse_default_decl(&mut self, kind: &str) -> Step<Option<String>> {
        let mut flags = Literal::ATTRIBUTE;
        if !self.skipped_pe {
            flags = flags.with(Literal::ENTITY_REF).for_attribute_type(kind);
        }
        self.without_pe(|parser| {
            if !parser.try_read(b'#')? {
                Ok(Some(parser.read_literal(flags)?))
            } else if parser.try_read_str(b"FIXED")? {
                parser.require_whitespace()?;
                Ok(Some(parser.read_literal(flags)?))
            } else if parser.try_read_str(b"REQUIRED")? || parser.try_read_str(b"IMPLIED")? {
                Ok(None)
            } else {
                Err(parser.fatal(messages::ILLEGAL_DEFAULT_KEYWORD.to_string()))
            }
        })
    }

    /// [70] EntityDecl after `<!ENTITY`. The first declaration of a name wins.
    fn parse_entity_decl(&mut self) -> Step<()> {
        self.expand_pe = false;
        self.require_whitespace()?;
        let is_parameter = self.try_read(b'%')?;
        if is_parameter {
            self.require_whitespace()?;
        }
        self.expand_pe = true;
        let name = self.read_colonless_name(messages::ENTITY_NAME_COLON)?;
        self.require_whitespace()?;
        let next = self.read_ch()?;
        self.unread(next)?;
        let entity = if is_quote(next) {
            let value = self.read_literal(Literal::ENTITY_VALUE)?;
            let units: Rc<[u16]> = value.encode_utf16().collect();
            Entity::Internal(units)
        } else {
            self.read_external_ids(false, false)?;
            let white = self.try_whitespace()?;
            if !is_parameter && self.try_read_str(b"NDATA")? {
                if !white {
                    return Err(self.fatal(messages::WS_BEFORE_NDATA.to_string()));
                }
                self.require_whitespace()?;
                self.read_nmtoken(true)?;
                Entity::Unparsed
            } else {
                Entity::External
            }
        };
        if !self.skipped_pe {
            let entities = if is_parameter {
                &mut self.parameter_entities
            } else {
                &mut self.entities
            };
            let key = if is_parameter {
                format!("%{name}")
            } else {
                name
            };
            if let Entry::Vacant(slot) = entities.entry(key) {
                slot.insert(entity);
            }
        }
        self.skip_whitespace()?;
        self.require(b'>')
    }

    /// [82] NotationDecl after `<!NOTATION`.
    fn parse_notation_decl(&mut self) -> Step<()> {
        self.require_whitespace()?;
        self.read_colonless_name(messages::NOTATION_NAME_COLON)?;
        self.require_whitespace()?;
        self.read_external_ids(true, false)?;
        self.skip_whitespace()?;
        self.require(b'>')
    }

    /// [75] ExternalID; in a notation ([83] PublicID) the system literal is optional,
    /// in the DOCTYPE (`is_doctype`) the whole identifier is.
    fn read_external_ids(&mut self, in_notation: bool, is_doctype: bool) -> Step<ExternalIds> {
        let ids = self.read_id_literals(in_notation, is_doctype)?;
        self.check_external_ids(&ids)?;
        Ok(ids)
    }

    /// The literals of an external identifier, unchecked.
    fn read_id_literals(&mut self, in_notation: bool, is_doctype: bool) -> Step<ExternalIds> {
        let mut ids = ExternalIds::default();
        if self.try_read_str(b"PUBLIC")? {
            self.require_whitespace()?;
            let public_id = self.read_literal(
                Literal::DECLARATION
                    .with(Literal::NORMALIZE)
                    .with(Literal::PUBID),
            )?;
            if in_notation {
                self.skip_whitespace()?;
                let next = self.read_ch()?;
                self.unread(next)?;
                if is_quote(next) {
                    ids.system_id = Some(self.read_literal(Literal::DECLARATION)?);
                }
            } else {
                self.require_whitespace()?;
                ids.system_id = Some(self.read_literal(Literal::DECLARATION)?);
            }
            ids.public_id = Some(public_id);
        } else if self.try_read_str(b"SYSTEM")? {
            self.require_whitespace()?;
            ids.system_id = Some(self.read_literal(Literal::DECLARATION)?);
        } else if !is_doctype {
            return Err(self.fatal(messages::EXTERNAL_ID_EXPECTED.to_string()));
        }
        Ok(ids)
    }

    /// [12] PubidLiteral holds only PubidChars (fatal); a system identifier should
    /// have no fragment (4.2.2).
    fn check_external_ids(&mut self, ids: &ExternalIds) -> Step<()> {
        let bad_unit = ids
            .public_id
            .as_deref()
            .and_then(|id| id.encode_utf16().find(|&unit| !is_pubid_char(unit)));
        if let Some(bad) = bad_unit {
            return Err(self.fatal(messages::illegal_pubid_char(bad)));
        }
        if let Some(system_id) = ids.system_id.as_deref().filter(|id| id.contains('#')) {
            self.error(messages::system_id_fragment(system_id));
        }
        Ok(())
    }
}

/// The markup declarations [29] names.
enum Markup {
    Element,
    Attlist,
    Entity,
    Notation,
    Pi,
    Comment,
}

/// [13] PubidChar.
fn is_pubid_char(unit: u16) -> bool {
    u8::try_from(unit)
        .is_ok_and(|byte| byte.is_ascii_alphabetic() || PUBID_EXTRA.as_bytes().contains(&byte))
}

#[cfg(test)]
mod tests {
    use crate::parser::test_support::{diagnostics, events};

    #[test]
    fn doctype_is_reported() {
        let log =
            events("<!DOCTYPE html PUBLIC '-//W3C//DTD XHTML 1.0 Strict//EN' 'x.dtd'><html/>");
        assert_eq!(
            log[0],
            "doctype html -//W3C//DTD XHTML 1.0 Strict//EN x.dtd"
        );
    }

    #[test]
    fn external_subset_makes_undeclared_entities_errors() {
        assert_eq!(
            diagnostics("<!DOCTYPE a SYSTEM 'a.dtd'><a>&nbsp;</a>"),
            ["error 1:36 reference to undeclared general entity nbsp"]
        );
    }

    #[test]
    fn attribute_defaults_apply() {
        let log = events("<!DOCTYPE a [<!ATTLIST a x CDATA 'd' y (p|q) #IMPLIED>]><a/>");
        assert_eq!(log[1], "start a x=d");
    }

    #[test]
    fn element_declarations_parse() {
        let source = "<!DOCTYPE a [<!ELEMENT a (b,(c|d)*,e?)+><!ELEMENT b (#PCDATA|c)*>\
                      <!ELEMENT c EMPTY><!ELEMENT d ANY><!ELEMENT e (#PCDATA)>]><a/>";
        assert_eq!(diagnostics(source), Vec::<String>::new());
        assert_eq!(
            diagnostics("<!DOCTYPE a [<!ELEMENT a (b,c|d)>]><a/>"),
            ["fatal 1:30 bad separator in content model (found \u{201c}|\u{201d})"]
        );
    }

    #[test]
    fn parameter_entity_in_declaration_is_fatal() {
        assert_eq!(
            diagnostics("<!DOCTYPE a [<!ENTITY % p 'x'><!ENTITY e '%p;'>]><a/>"),
            ["fatal 1:43 PE reference within decl in internal subset."]
        );
    }

    #[test]
    fn parameter_entities_expand_between_declarations() {
        let log = events("<!DOCTYPE a [<!ENTITY % p '<!ENTITY e \"E\">'>%p;]><a>&e;</a>");
        assert!(log.contains(&"text E".to_string()), "{log:?}");
    }

    #[test]
    fn bad_markup_declaration() {
        assert_eq!(
            diagnostics("<!DOCTYPE a [<x>]><a/>"),
            ["fatal 1:13 expected markup declaration"]
        );
    }
}
