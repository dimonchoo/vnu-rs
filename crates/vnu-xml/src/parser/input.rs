//! Reading characters: the document is decoded in windows of `CHUNK` units with line
//! ends normalized per window (2.11), entity replacement texts are read from frames
//! stacked over it, and every character read moves the locator.
//!
//! Spec: XML 1.0 2.2 Characters ([2] Char), 2.11 End-of-Line Handling, [3] S, [5] Name,
//! [7] Nmtoken.

use std::rc::Rc;

use super::{Halt, Parser, Step, is_whitespace, unit_text};
use crate::events::XmlHandler;
use crate::messages::{self, with_found};

/// The units one window of the document holds. Positions depend on it: a CR ending a
/// window is held back, and an undecodable byte is reported at the window's start.
pub(super) const CHUNK: usize = 60;

/// The room of the document's window buffer.
const WINDOW_ROOM: usize = CHUNK + 4;

/// The units entity expansion may add to any document (CWE-776, Billion Laughs).
const EXPANSION_FLOOR: usize = 1 << 23;
/// The units entity expansion may add per byte of a document larger than that.
const EXPANSION_PER_BYTE: usize = 8;

/// The locator: the last character read and the one before it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Loc {
    pub(super) line: u32,
    pub(super) column: u32,
    line_prev: u32,
    column_prev: u32,
    /// Whether the next character starts a line.
    pub(super) newline_next: bool,
}

impl Loc {
    fn start() -> Self {
        Loc {
            line: 0,
            column: 1,
            line_prev: 0,
            column_prev: 1,
            newline_next: true,
        }
    }

    pub(super) fn advance(&mut self) {
        self.line_prev = self.line;
        self.column_prev = self.column;
        if self.newline_next {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }
        self.newline_next = false;
    }

    pub(super) fn rollback(&mut self) {
        self.newline_next = self.column == 1;
        self.line = self.line_prev;
        self.column = self.column_prev;
    }

    /// The position before the last character, where text runs are reported.
    pub(super) fn previous(&self) -> (u32, u32) {
        (self.line_prev, self.column_prev)
    }
}

/// One source of characters: the document's current window, or a frame of text.
#[derive(Debug)]
pub(super) struct Input {
    pub(super) buf: Vec<u16>,
    pub(super) pos: usize,
    pub(super) len: usize,
    /// Whether this is the document, refilled from the decoder.
    from_document: bool,
    /// A unit carried to the start of the next window, where it is skipped.
    pub(super) carried: Option<u16>,
    /// The last low surrogate read.
    prev_low_surrogate: u16,
    pub(super) loc: Loc,
    /// Tells frames apart: a literal ends only in the frame it started in.
    pub(super) serial: u32,
    /// Whether the handler was told this frame's entity started, so it is told the end.
    pub(super) reported: bool,
}

impl Input {
    pub(super) fn document() -> Self {
        Input {
            buf: vec![0; WINDOW_ROOM],
            pos: 0,
            len: 0,
            from_document: true,
            carried: None,
            prev_low_surrogate: 0,
            loc: Loc::start(),
            serial: 0,
            reported: false,
        }
    }
}

impl<H: XmlHandler> Parser<'_, H> {
    /// Reads one unit and checks it against [2] Char. With `expand_pe` set, a `%`
    /// is replaced by the parameter entity it starts.
    pub(super) fn read_ch(&mut self) -> Step<u16> {
        self.fill_buffer()?;
        let unit = self.input.buf[self.input.pos];
        self.input.pos += 1;
        self.input.loc.advance();
        if unit & 0xFC00 == 0xDC00 {
            // Java parity: only low surrogates are remembered, so the second
            // supplementary character read here is reported as unmatched.
            if self.input.prev_low_surrogate != 0 {
                return Err(self.fatal(messages::UNMATCHED_LOW_SURROGATE.to_string()));
            }
            self.input.prev_low_surrogate = unit;
        }
        if unit == u16::from(b'\n') {
            self.input.loc.newline_next = true;
            return Ok(unit);
        }
        if unit != u16::from(b'<') {
            self.check_char(unit)?;
        }
        if (0xE000..=0xF8FF).contains(&unit) {
            self.warn_private_use();
        } else if unit == u16::from(b'%') && self.expand_pe {
            if self.pe_is_error {
                return Err(self.fatal(messages::PE_IN_DECL.to_string()));
            }
            self.parse_pe_reference()?;
            return self.read_ch();
        }
        Ok(unit)
    }

    /// [2] Char for a unit other than LF: fatal outside it, a warning for C1 controls.
    pub(super) fn check_char(&mut self, unit: u16) -> Step<()> {
        if (unit < 0x20 && unit != 0x09 && unit != 0x0D) || unit > 0xFFFD {
            return Err(self.fatal(messages::illegal_char(unit)));
        }
        if (0x7F..=0x9F).contains(&unit) {
            self.warn(messages::control_char(unit));
        }
        Ok(())
    }

    pub(super) fn warn_private_use(&mut self) {
        if !self.warned_private_use {
            self.warned_private_use = true;
            self.warn(messages::PRIVATE_USE.to_string());
        }
    }

    /// Moves to the next input with characters left: the next window of the document
    /// or the input under an exhausted frame.
    pub(super) fn fill_buffer(&mut self) -> Step<()> {
        while self.input.pos >= self.input.len {
            if self.input.from_document {
                self.read_window()?;
                if self.input.len == 0 {
                    self.pop_input()?;
                }
            } else {
                self.pop_input()?;
            }
        }
        Ok(())
    }

    /// Decodes the next window into the document's buffer and normalizes its line ends.
    fn read_window(&mut self) -> Step<()> {
        let start = match self.input.carried.take() {
            Some(unit) => {
                self.input.buf[0] = unit;
                1
            }
            None => 0,
        };
        self.input.pos = start;
        self.input.len = start;
        let Some(decoder) = self.decoder.as_mut() else {
            return Ok(());
        };
        let more_data = match decoder.read(&mut self.input.buf[start..CHUNK]) {
            Ok(Some(count)) => {
                self.input.len = start + count;
                self.handler
                    .source_text(&self.input.buf[start..start + count]);
                true
            }
            Ok(None) => false,
            Err(_) => {
                let message = messages::not_conforming(&self.encoding_name);
                return Err(self.fatal(message));
            }
        };
        if self.input.len > 0 {
            self.normalize_line_ends(more_data);
        }
        Ok(())
    }

    /// 2.11: CR LF and lone CR become LF. A CR ending a window that more data follows is
    /// carried to the next window's skipped first slot, so it is dropped there.
    fn normalize_line_ends(&mut self, more_data: bool) {
        let input = &mut self.input;
        input.carried = None;
        let (mut to, mut from) = (input.pos, input.pos);
        while from < input.len {
            let unit = input.buf[from];
            if unit == u16::from(b'\r') {
                if from == input.len - 1 {
                    if more_data {
                        input.carried = Some(unit);
                    } else {
                        input.buf[to] = u16::from(b'\n');
                        to += 1;
                    }
                    break;
                }
                if input.buf[from + 1] == u16::from(b'\n') {
                    from += 1;
                }
                input.buf[to] = u16::from(b'\n');
            } else {
                input.buf[to] = unit;
            }
            to += 1;
            from += 1;
        }
        input.len = to;
    }

    /// Reads `units` next, as the replacement text of entity `name` or (with `None`)
    /// as text given back to the input.
    pub(super) fn push_input(&mut self, name: Option<Rc<str>>, units: Vec<u16>) -> Step<()> {
        if self.entity_names.len() > 16 {
            return Err(self.fatal(messages::ENTITY_TOO_DEEP.to_string()));
        }
        // Not in the Java parser, which bounds only the nesting depth: the total text
        // that expansion adds is capped too, against exponential and quadratic blowup.
        self.expanded_units = self.expanded_units.saturating_add(units.len());
        let limit = EXPANSION_FLOOR.max(self.bytes.len().saturating_mul(EXPANSION_PER_BYTE));
        if self.expanded_units > limit {
            return Err(self.fatal(messages::ENTITY_EXPANSION_LIMIT.to_string()));
        }
        if let Some(name) = &name {
            if self.entity_names.iter().flatten().any(|open| open == name) {
                let message = with_found(messages::RECURSIVE_ENTITY, Some(name), None);
                return Err(self.fatal(message));
            }
        }
        self.entity_names.push(name);
        let serial = self.next_serial;
        self.next_serial += 1;
        let frame = Input {
            len: units.len(),
            buf: units,
            pos: 0,
            from_document: false,
            carried: None,
            prev_low_surrogate: self.input.prev_low_surrogate,
            loc: self.input.loc,
            serial,
            reported: false,
        };
        let outer = std::mem::replace(&mut self.input, frame);
        self.suspended.push(outer);
        Ok(())
    }

    fn pop_input(&mut self) -> Step<()> {
        let name = self.entity_names.pop().flatten();
        if let Some(name) = name.filter(|_| self.input.reported) {
            let position = self.position();
            self.handler.end_entity(&name, position);
        }
        let outer = self.suspended.pop().ok_or(Halt::Eof)?;
        self.input = outer;
        Ok(())
    }

    /// Gives back the unit just read.
    pub(super) fn unread(&mut self, unit: u16) -> Step<()> {
        self.input.loc.rollback();
        if self.input.pos > 0 {
            self.input.pos -= 1;
            self.input.buf[self.input.pos] = unit;
            Ok(())
        } else {
            self.push_input(None, vec![unit])
        }
    }

    /// Gives back the matched start of a failed `try_read_str`.
    fn unread_prefix(&mut self, prefix: &[u8]) -> Step<()> {
        if prefix.len() < self.input.pos {
            self.input.pos -= prefix.len();
            Ok(())
        } else {
            self.push_input(None, prefix.iter().map(|&b| u16::from(b)).collect())
        }
    }

    /// Consumes `expected` if it comes next.
    pub(super) fn try_read(&mut self, expected: u8) -> Step<bool> {
        let unit = self.read_ch()?;
        if unit == u16::from(expected) {
            return Ok(true);
        }
        self.unread(unit)?;
        Ok(false)
    }

    /// Consumes the ASCII `expected` if it comes next; otherwise leaves input and
    /// locator as they were.
    pub(super) fn try_read_str(&mut self, expected: &[u8]) -> Step<bool> {
        let saved = self.input.loc;
        for (index, &byte) in expected.iter().enumerate() {
            let unit = self.read_ch()?;
            if unit != u16::from(byte) {
                self.unread(unit)?;
                if index != 0 {
                    self.unread_prefix(&expected[..index])?;
                }
                self.input.loc = saved;
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub(super) fn require(&mut self, expected: u8) -> Step<()> {
        self.require_unit(u16::from(expected))
    }

    pub(super) fn require_str(&mut self, expected: &str) -> Step<()> {
        for unit in expected.encode_utf16() {
            self.require_unit(unit)?;
        }
        Ok(())
    }

    fn require_unit(&mut self, expected: u16) -> Step<()> {
        let found = self.read_ch()?;
        if found == expected {
            return Ok(());
        }
        let message = with_found(
            messages::REQUIRED_CHAR,
            Some(&unit_text(found)),
            Some(&unit_text(expected)),
        );
        Err(self.fatal(message))
    }

    pub(super) fn skip_whitespace(&mut self) -> Step<()> {
        let mut unit = self.read_ch()?;
        while is_whitespace(unit) {
            unit = self.read_ch()?;
        }
        self.unread(unit)
    }

    /// Skips white space and tells whether there was any.
    pub(super) fn try_whitespace(&mut self) -> Step<bool> {
        let unit = self.read_ch()?;
        if is_whitespace(unit) {
            self.skip_whitespace()?;
            return Ok(true);
        }
        self.unread(unit)?;
        Ok(false)
    }

    pub(super) fn require_whitespace(&mut self) -> Step<()> {
        let unit = self.read_ch()?;
        if is_whitespace(unit) {
            return self.skip_whitespace();
        }
        let message = with_found(messages::WHITESPACE_REQUIRED, Some(&unit_text(unit)), None);
        Err(self.fatal(message))
    }

    /// A [5] Name that may hold no colon (Namespaces 7); `message` names the construct.
    pub(super) fn read_colonless_name(&mut self, message: &str) -> Step<String> {
        let name = self.read_nmtoken(true)?;
        if name.contains(':') {
            let message = with_found(message, Some(&name), None);
            return Err(self.fatal(message));
        }
        Ok(name)
    }

    /// [5] Name (`is_name`) or [7] Nmtoken, Namespaces style: colons allowed anywhere
    /// but a name must start with an NCName start character.
    pub(super) fn read_nmtoken(&mut self, is_name: bool) -> Step<String> {
        self.name_buf.clear();
        loop {
            let unit = self.read_ch()?;
            if is_name_delimiter(unit) {
                self.unread(unit)?;
                if self.name_buf.is_empty() {
                    return Err(self.fatal(messages::NAME_EXPECTED.to_string()));
                }
                return Ok(String::from_utf16_lossy(&self.name_buf));
            }
            let as_char = char::from_u32(u32::from(unit));
            if is_name
                && self.name_buf.is_empty()
                && !as_char.is_some_and(crate::names::is_ncname_start)
            {
                return Err(self.fatal(messages::not_name_start(unit)));
            }
            if !as_char.is_some_and(|c| c == ':' || crate::names::is_ncname_char(c)) {
                return Err(self.fatal(messages::not_name_char(unit)));
            }
            self.name_buf.push(unit);
        }
    }

    /// Collects characters into `data` up to the ASCII `delimiter`, which is consumed.
    pub(super) fn parse_until(&mut self, delimiter: &str) -> Step<()> {
        let start_line = self.input.loc.line;
        let result = self.collect_until(delimiter.as_bytes());
        self.eof_as(result, || {
            with_found(&messages::unterminated(start_line), None, Some(delimiter))
        })
    }

    fn collect_until(&mut self, delimiter: &[u8]) -> Step<()> {
        while !self.try_read_str(delimiter)? {
            let unit = self.read_ch()?;
            self.data.push(unit);
        }
        Ok(())
    }
}

/// The characters that end a name without being part of it.
fn is_name_delimiter(unit: u16) -> bool {
    matches!(
        u8::try_from(unit),
        Ok(b'%'
            | b'<'
            | b'>'
            | b'&'
            | b','
            | b'|'
            | b'*'
            | b'+'
            | b'?'
            | b')'
            | b'='
            | b'\''
            | b'"'
            | b'['
            | b' '
            | b'\t'
            | b'\n'
            | b'\r'
            | b';'
            | b'/')
    )
}
