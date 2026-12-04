//! `SvgPathData`: the SVG 1.1 path data of the `d` attribute.
//!
//! Java reads the value one UTF-16 unit at a time, keeps the last 20 units read as
//! the error context and throws at the first error. Every token of the grammar is
//! ASCII, so the port walks bytes and builds the context only when it fails.

use super::{Html5Datatype, bad};
use vnu_relaxng::DatatypeException;

pub(super) struct SvgPathData;

const NAME: &str = "SVG path data";

/// `MAX_CONTEXT_LENGTH`.
const MAX_CONTEXT_LENGTH: usize = 20;

const XY: &[&str] = &["x coordinate", "y coordinate"];

impl Html5Datatype for SvgPathData {
    fn name(&self) -> &'static str {
        NAME
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        let mut p = PathReader { s, pos: 0 };
        loop {
            match p.current() {
                None => return Ok(()),
                Some(b' ' | b'\t' | b'\r' | b'\n' | b'z' | b'Z') => p.pos += 1,
                Some(cmd) if b"mMlLhHvVcCqQsStTaA".contains(&cmd) => p.command(cmd)?,
                Some(_) => {
                    let (found, context) = p.context();
                    let found = found.unwrap_or_default();
                    return Err(bad(
                        NAME,
                        format!("Expected command but found “{found}” (context: “{context}”)."),
                    ));
                }
            }
        }
    }
}

/// The arguments of one repetition of `cmd`; a `-flag` is a single “0” or “1”.
fn args(cmd: u8) -> &'static [&'static str] {
    match cmd.to_ascii_lowercase() {
        b'h' => &["x coordinate"],
        b'v' => &["y coordinate"],
        b'c' => &[
            "x1 coordinate",
            "y1 coordinate",
            "x2 coordinate",
            "y2 coordinate",
            "x coordinate",
            "y coordinate",
        ],
        b'q' => &[
            "x1 coordinate",
            "y1 coordinate",
            "x coordinate",
            "y coordinate",
        ],
        b's' => &[
            "x2 coordinate",
            "y2 coordinate",
            "x coordinate",
            "y coordinate",
        ],
        b'a' => &[
            "rx radius",
            "ry radius",
            "x-axis-rotation",
            "large-arc-flag",
            "sweep-flag",
            "x coordinate",
            "y coordinate",
        ],
        _ => XY,
    }
}

struct PathReader<'a> {
    s: &'a str,
    pos: usize,
}

impl PathReader<'_> {
    fn current(&self) -> Option<u8> {
        self.s.as_bytes().get(self.pos).copied()
    }

    fn is_digit(&self) -> bool {
        matches!(self.current(), Some(b'0'..=b'9'))
    }

    /// Consumes a run of digits; true when there was one.
    fn digits(&mut self) -> bool {
        let start = self.pos;
        while self.is_digit() {
            self.pos += 1;
        }
        self.pos > start
    }

    /// `skipSpaces`.
    fn skip_spaces(&mut self) {
        while matches!(self.current(), Some(b' ' | b'\t' | b'\r' | b'\n')) {
            self.pos += 1;
        }
    }

    /// `skipCommaSpaces2` (`skipCommaSpaces` ignores the result): true when there
    /// was a comma.
    fn skip_comma_spaces(&mut self) -> bool {
        self.skip_spaces();
        if self.current() != Some(b',') {
            return false;
        }
        self.pos += 1;
        self.skip_spaces();
        true
    }

    /// `checkm` … `checkA`: the command letter, then repetitions of its arguments.
    /// A moveto's first pair is required; after it, and after any repetition that
    /// ended with a comma, another repetition must follow.
    fn command(&mut self, cmd: u8) -> Result<(), DatatypeException> {
        self.pos += 1;
        self.skip_spaces();
        let mut expect_number = true;
        if matches!(cmd, b'm' | b'M') {
            expect_number = self.repetition(cmd, XY)?;
        }
        loop {
            if !matches!(self.current(), Some(b'+' | b'-' | b'.' | b'0'..=b'9')) {
                if !expect_number {
                    return Ok(());
                }
                let expected = if matches!(cmd, b'm' | b'M' | b'l' | b'L') {
                    "coordinate pair"
                } else {
                    "number"
                };
                return Err(self.unexpected(&format!("{expected} for “{}” command", cmd as char)));
            }
            expect_number = self.repetition(cmd, args(cmd))?;
        }
    }

    /// One repetition of `args`, comma-or-space separated; true when a comma
    /// followed it.
    fn repetition(&mut self, cmd: u8, args: &[&str]) -> Result<bool, DatatypeException> {
        for (i, arg) in args.iter().enumerate() {
            if i > 0 {
                self.skip_comma_spaces();
            }
            if arg.ends_with("-flag") {
                if !matches!(self.current(), Some(b'0' | b'1')) {
                    return Err(self.unexpected(&format!(
                        "“0” or “1” for {arg} for “{}” command",
                        cmd as char
                    )));
                }
                self.pos += 1;
            } else {
                self.number(cmd, arg)?;
            }
        }
        Ok(self.skip_comma_spaces())
    }

    /// `checkArg`: a number with an optional sign, fraction and exponent. As in
    /// Java, a mantissa of zeros ends at anything but a digit, “.” or an exponent,
    /// and a bare “.0…” ends before any exponent.
    fn number(&mut self, cmd: u8, arg: &str) -> Result<(), DatatypeException> {
        if matches!(self.current(), Some(b'-' | b'+')) {
            self.pos += 1;
        }
        let mut mant_read = false;
        let mut nonzero = false;
        match self.current() {
            Some(b'.') => {}
            Some(b'0'..=b'9') => {
                mant_read = true;
                while self.current() == Some(b'0') {
                    self.pos += 1;
                }
                nonzero = self.digits();
                if !nonzero && !matches!(self.current(), Some(b'.' | b'e' | b'E')) {
                    return Ok(());
                }
            }
            _ => {
                return Err(self.unexpected(&format!("{arg} for “{}” command", cmd as char)));
            }
        }
        if self.current() == Some(b'.') {
            self.pos += 1;
            let zeros = !nonzero && self.current() == Some(b'0');
            while zeros && self.current() == Some(b'0') {
                self.pos += 1;
            }
            if !self.digits() && !mant_read {
                if zeros {
                    return Ok(());
                }
                return Err(self.non_number(cmd));
            }
        }
        if matches!(self.current(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.current(), Some(b'-' | b'+')) {
                self.pos += 1;
            }
            if !self.digits() {
                return Err(self.non_number(cmd));
            }
        }
        Ok(())
    }

    /// The current character and the last 20 UTF-16 units read, as Java shows
    /// `(char) current` and `context` (`None` once the value ended). Java reads a
    /// supplementary character's high surrogate alone: it shows as U+FFFD here.
    fn context(&self) -> (Option<String>, String) {
        let mut units: Vec<u16> = self.s[..self.pos].encode_utf16().collect();
        let found = self.s[self.pos..].chars().next().map(|c| {
            let mut buf = [0u16; 2];
            let unit = c.encode_utf16(&mut buf)[0];
            units.push(unit);
            String::from_utf16_lossy(&[unit])
        });
        let start = units.len().saturating_sub(MAX_CONTEXT_LENGTH);
        (found, String::from_utf16_lossy(&units[start..]))
    }

    /// `reportUnexpected`.
    fn unexpected(&self, expected: &str) -> DatatypeException {
        let (found, context) = self.context();
        let message = match found {
            Some(c) => {
                format!("Expected {expected} but found “{c}” instead (context: “{context}”).")
            }
            None => format!("Expected {expected} but value ended (context: “{context}”)."),
        };
        bad(NAME, message)
    }

    /// `reportNonNumber`.
    fn non_number(&self, cmd: u8) -> DatatypeException {
        self.unexpected(&format!("number for “{}” command", cmd as char))
    }
}
