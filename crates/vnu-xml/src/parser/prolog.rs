//! The document's encoding, the XML declaration and the prolog.
//!
//! Spec: XML 1.0 [1] document, [15] Comment, [16] PI, [22] prolog, [23] XMLDecl,
//! [24] VersionInfo, [27] Misc, [32] SDDecl, [80] EncodingDecl, 4.3.3, Appendix F.

use super::{Halt, Parser, Step, is_whitespace, unit_text};
use crate::encoding::{self, Codec, Decoder};
use crate::events::XmlHandler;
use crate::messages::{self, with_found};

/// The encodings XML processors must or commonly support, for which no
/// incompatibility warning is given.
const PORTABLE_ENCODINGS: &[&str] = &[
    "utf-8",
    "utf-16",
    "utf-16be",
    "utf-16le",
    "iso-8859-1",
    "us-ascii",
];

/// The byte signatures of Appendix F that end the parse.
const UNSUPPORTED_SIGNATURES: &[(&[u8], &str)] = &[
    (&[0x00, 0x00, 0x00, 0x3C], messages::UTF32BE),
    (&[0x3C, 0x00, 0x00, 0x00], messages::UTF32LE),
    (&[0x00, 0x00, 0x3C, 0x00], messages::UTF32_OTHER),
    (&[0x00, 0x3C, 0x00, 0x00], messages::UTF32_OTHER),
    (&[0x00, 0x00, 0xFE, 0xFF], messages::UTF32),
];

impl<H: XmlHandler> Parser<'_, H> {
    /// Picks the decoder and reads the XML declaration. A transport charset
    /// (`external`) wins over the document's own declaration.
    pub(super) fn start_document(&mut self, external: Option<&str>) -> Step<()> {
        if let Some(label) = external {
            self.open_reader(label, false, label)?;
            if label.eq_ignore_ascii_case("utf-8") {
                let first = self.read_ch()?;
                if first != 0xFEFF {
                    self.unread(first)?;
                }
            }
        } else {
            self.detect_encoding()?;
        }
        self.try_encoding_decl(external)
    }

    /// Appendix F: the encoding from the first bytes.
    fn detect_encoding(&mut self) -> Step<()> {
        let mut signature = [0u8; 6];
        for (slot, byte) in signature.iter_mut().zip(self.bytes) {
            *slot = *byte;
        }
        if let Some((_, message)) = UNSUPPORTED_SIGNATURES
            .iter()
            .find(|(prefix, _)| signature.starts_with(prefix))
        {
            return Err(self.fatal((*message).to_string()));
        }
        if signature.starts_with(&[0xFE, 0xFF]) {
            self.byte_start = 2;
            return self.open_reader("UTF-16BE", false, "UTF-16");
        }
        if signature.starts_with(&[0xFF, 0xFE]) {
            self.byte_start = 2;
            return self.open_reader("UTF-16LE", false, "UTF-16");
        }
        if signature.starts_with(&[0x00, 0x3C, 0x00, 0x3F])
            || signature.starts_with(&[0x3C, 0x00, 0x3F, 0x00])
        {
            return Err(self.fatal(messages::UTF16_NO_BOM.to_string()));
        }
        if signature.starts_with(&[0x4C, 0x6F, 0xA7, 0x94]) {
            return Err(self.fatal(messages::EBCDIC.to_string()));
        }
        if signature.starts_with(b"<?xml") && is_whitespace(u16::from(signature[5])) {
            return self.prefetch_declaration();
        }
        if signature.starts_with(&[0xEF, 0xBB, 0xBF]) {
            self.byte_start = 3;
        }
        self.open_reader("UTF-8", false, "UTF-8")
    }

    /// Reads an ASCII-compatible XML declaration byte by byte, so its encoding
    /// declaration can choose the decoder for the rest.
    fn prefetch_declaration(&mut self) -> Step<()> {
        self.input.pos = 0;
        self.input.len = 0;
        loop {
            let Some(&byte) = self.bytes.get(self.input.len) else {
                let message = with_found(messages::DECL_EOF, None, Some("?>"));
                return Err(self.fatal(message));
            };
            self.input.buf[self.input.len] = u16::from(byte);
            self.input.len += 1;
            if byte == b'>' {
                self.byte_start = self.input.len;
                return Ok(());
            }
            if self.input.len == self.input.buf.len() {
                return Err(self.fatal(messages::DECL_UNFINISHED.to_string()));
            }
        }
    }

    /// Decodes the rest of the document as `label`; `actual` is the name messages use.
    fn open_reader(&mut self, label: &str, require_ascii: bool, actual: &str) -> Step<()> {
        self.encoding_name = actual.to_ascii_lowercase();
        let codec = self.check_encoding(label, require_ascii, actual)?;
        // `byte_start` counts only bytes already read from `bytes`, so it is in range.
        let rest = self.bytes.get(self.byte_start..).unwrap_or_default();
        self.decoder = Some(Decoder::new(rest, codec));
        Ok(())
    }

    /// Reports what is wrong with the encoding `label` and gives its codec. A
    /// declaration may only name an ASCII superset (`require_ascii`).
    fn check_encoding(&mut self, label: &str, require_ascii: bool, actual: &str) -> Step<Codec> {
        let label = label.to_ascii_lowercase();
        let Some(info) = encoding::lookup(&label) else {
            return Err(self.fatal(messages::unsupported_encoding(actual)));
        };
        if require_ascii && !info.ascii_superset {
            return Err(self.fatal(messages::not_ascii_superset(actual)));
        }
        if info.canonical != label {
            self.error(messages::not_preferred_name(actual, info.canonical));
        }
        if !PORTABLE_ENCODINGS.contains(&label.as_str()) {
            self.warn(messages::non_utf_encoding(actual));
        }
        if let Some(html_actual) = info.html_actual {
            self.warn(messages::often_mislabeled(html_actual, actual));
        }
        Ok(info.codec)
    }

    /// Reads the XML declaration if there is one. `<?xml` not followed by white space
    /// starts a processing instruction and is given back.
    fn try_encoding_decl(&mut self, external: Option<&str>) -> Step<()> {
        if self.try_read_str(b"<?xml")? {
            if self.try_whitespace()? {
                return self.parse_xml_decl(external);
            }
            self.push_input(None, "<?xml".encode_utf16().collect())?;
        }
        self.warn_missing_encoding_decl(external);
        Ok(())
    }

    fn warn_missing_encoding_decl(&mut self, external: Option<&str>) {
        if let Some(label) = external {
            let is_utf = label.is_empty()
                || label.eq_ignore_ascii_case("utf-8")
                || label.eq_ignore_ascii_case("utf-16");
            if !is_utf {
                self.warn(messages::no_encoding_decl(label));
            }
        }
    }

    /// [23] XMLDecl after `<?xml S`.
    fn parse_xml_decl(&mut self, external: Option<&str>) -> Step<()> {
        self.require_str("version")?;
        self.parse_eq()?;
        let version = self.read_literal(super::refs::Literal::DECLARATION)?;
        self.check_version(&version)?;
        let mut white = self.try_whitespace()?;
        let mut declared = false;
        if self.try_read_str(b"encoding")? {
            if !white {
                return Err(self.fatal(messages::WS_BEFORE_ENCODING.to_string()));
            }
            self.parse_eq()?;
            let name = self.read_literal(super::refs::Literal::DECLARATION)?;
            self.check_encoding_name(&name)?;
            if self.decoder.is_none() {
                self.open_reader(&name, true, &name)?;
            } else {
                self.check_encoding_match(external, &name)?;
            }
            declared = true;
        }
        if declared {
            white = self.try_whitespace()?;
        } else {
            if external.is_none() && self.decoder.is_none() {
                self.open_reader("UTF-8", false, "UTF-8")?;
            }
            self.warn_missing_encoding_decl(external);
        }
        if self.try_read_str(b"standalone")? {
            if !white {
                return Err(self.fatal(messages::WS_BEFORE_STANDALONE.to_string()));
            }
            self.parse_eq()?;
            let flag = self.read_literal(super::refs::Literal::DECLARATION)?;
            match flag.as_str() {
                "yes" => self.standalone = true,
                "no" => {}
                _ => return Err(self.fatal(messages::STANDALONE_FLAG.to_string())),
            }
        }
        self.skip_whitespace()?;
        self.require_str("?>")
    }

    /// [26] VersionNum: only 1.0 is supported.
    fn check_version(&mut self, version: &str) -> Step<()> {
        let legal = version
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | ':' | '-'));
        let message = if !legal {
            with_found(
                messages::ILLEGAL_VERSION_CHAR,
                Some(version),
                Some(messages::VERSION_1_0),
            )
        } else if version == messages::VERSION_1_0 {
            return Ok(());
        } else if version == "1.1" {
            messages::XML_11.to_string()
        } else {
            with_found(
                messages::ILLEGAL_VERSION,
                Some(version),
                Some(messages::VERSION_1_0),
            )
        };
        Err(self.fatal(message))
    }

    /// [81] EncName.
    fn check_encoding_name(&mut self, name: &str) -> Step<()> {
        let mut units = name.encode_utf16();
        let message = match units.next() {
            None => messages::EMPTY_ENCODING.to_string(),
            Some(first) if !is_ascii_letter(first) => messages::ENCODING_START.to_string(),
            Some(_) => match units.find(|&unit| !is_encoding_char(unit)) {
                Some(unit) => messages::illegal_encoding_char(unit),
                None => return Ok(()),
            },
        };
        Err(self.fatal(message))
    }

    /// 4.3.3: a declaration that disagrees with the transport or the byte order mark.
    fn check_encoding_match(&mut self, external: Option<&str>, declared: &str) -> Step<()> {
        match external {
            None if !self.encoding_name.eq_ignore_ascii_case(declared) => {
                let sniffed = self.encoding_name.clone();
                let message = with_found(messages::BOM_MISMATCH, Some(declared), Some(&sniffed));
                Err(self.fatal(message))
            }
            Some(used) if !used.is_empty() && !used.eq_ignore_ascii_case(declared) => {
                self.warn(messages::encoding_override(used, declared));
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// [25] Eq.
    pub(super) fn parse_eq(&mut self) -> Step<()> {
        self.skip_whitespace()?;
        self.require(b'=')?;
        self.skip_whitespace()
    }

    /// [1] document: prolog, the root element, then only Misc.
    pub(super) fn parse_document(&mut self) -> Step<()> {
        let head = self.parse_prolog().and_then(|()| {
            self.require(b'<')?;
            self.parse_root_element()
        });
        self.eof_as(head, || {
            with_found(messages::PREMATURE_EOF, Some(messages::EOF_FOUND), None)
        })?;
        match self.parse_misc().and_then(|()| self.read_ch()) {
            Ok(unit) => {
                let message = with_found(messages::TEXT_AFTER_END, Some(&unit_text(unit)), None);
                Err(self.fatal(message))
            }
            Err(Halt::Eof) => Ok(()),
            Err(halt) => Err(halt),
        }
    }

    /// [22] prolog after the XML declaration.
    fn parse_prolog(&mut self) -> Step<()> {
        self.parse_misc()?;
        if self.try_read_str(b"<!DOCTYPE")? {
            self.parse_doctype()?;
            self.parse_misc()?;
        }
        Ok(())
    }

    /// [27] Misc*.
    fn parse_misc(&mut self) -> Step<()> {
        loop {
            self.skip_whitespace()?;
            if self.try_read_str(b"<?")? {
                self.parse_pi()?;
            } else if self.try_read_str(b"<!--")? {
                self.parse_comment()?;
            } else {
                return Ok(());
            }
        }
    }

    /// [16] PI after `<?`.
    pub(super) fn parse_pi(&mut self) -> Step<()> {
        let target = self.without_pe(|parser| {
            let target = parser.read_colonless_name(messages::PI_TARGET_COLON)?;
            if target.eq_ignore_ascii_case("xml") {
                let message = with_found(messages::PI_TARGET_XML, Some(&target), None);
                return Err(parser.fatal(message));
            }
            if !parser.try_read_str(b"?>")? {
                parser.require_whitespace()?;
                parser.parse_until("?>")?;
            }
            Ok(target)
        })?;
        let data = self.take_data();
        let position = self.position();
        self.handler
            .processing_instruction(&target, &data, position);
        Ok(())
    }

    /// [15] Comment after `<!--`: `--` ends it and must be followed by `>`.
    pub(super) fn parse_comment(&mut self) -> Step<()> {
        self.without_pe(|parser| {
            parser.parse_until("--")?;
            parser.require(b'>')
        })?;
        let text = self.take_data();
        let position = self.position();
        self.handler.comment(&text, position);
        Ok(())
    }
}

fn is_ascii_letter(unit: u16) -> bool {
    u8::try_from(unit).is_ok_and(|byte| byte.is_ascii_alphabetic())
}

fn is_encoding_char(unit: u16) -> bool {
    u8::try_from(unit)
        .is_ok_and(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}
