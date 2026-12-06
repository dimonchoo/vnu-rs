//! htmlparser's `NormalizationChecker` on the source text of a document Java reads
//! with its XML parser: the text as decoded, markup included, in the read
//! buffers' pieces.

use crate::rules::normalization::{is_composing, is_composing_unit};
use unicode_normalization::is_nfc;

pub(super) const NOT_NFC: &str = "Source text is not in Unicode Normalization Form C.";
pub(super) const COMPOSING_START: &str = "Text run starts with a composing character.";

#[derive(Debug)]
pub(super) struct SourceNfc {
    at_start_of_run: bool,
    already_complained: bool,
    /// The units that may still compose with the next piece.
    buf: Vec<u16>,
}

impl Default for SourceNfc {
    fn default() -> Self {
        Self {
            at_start_of_run: true,
            already_complained: false,
            buf: Vec::new(),
        }
    }
}

impl SourceNfc {
    /// The next piece of the source text. Returns the messages it causes, in order.
    pub(super) fn characters(&mut self, ch: &[u16]) -> Vec<&'static str> {
        let mut found = Vec::new();
        if self.already_complained || ch.is_empty() {
            return found;
        }
        if self.at_start_of_run {
            let c = ch[0];
            if self.buf.len() == 1 {
                // A single high surrogate waits in `buf`.
                if composing_pair(self.buf[0], c) {
                    found.push(COMPOSING_START);
                }
                self.at_start_of_run = false;
            } else if ch.len() == 1 && is_high_surrogate(c) {
                self.buf.push(c);
                return found;
            } else {
                let composing = if is_high_surrogate(c) {
                    ch.get(1).is_some_and(|&low| composing_pair(c, low))
                } else {
                    is_composing_unit(c)
                };
                if composing {
                    found.push(COMPOSING_START);
                }
                self.at_start_of_run = false;
            }
        }
        let stop = ch.len();
        let mut i = 0;
        if !self.buf.is_empty() {
            while i < stop && is_composing_unit(ch[i]) {
                i += 1;
            }
            self.buf.extend_from_slice(&ch[..i]);
            if i == stop {
                return found;
            }
            if !is_nfc_units(&self.buf) {
                self.complain(&mut found);
            }
            self.buf.clear();
        }
        if i < stop {
            let start = i;
            i = stop - 1;
            while i > start && is_composing_unit(ch[i]) {
                i -= 1;
            }
            if i > start && !is_nfc_units(&ch[start..i]) {
                self.complain(&mut found);
            }
            self.buf.extend_from_slice(&ch[i..]);
        }
        found
    }

    /// The end of the source text, after the document parsed without a fatal error.
    pub(super) fn end(&mut self) -> Option<&'static str> {
        (!self.already_complained && !is_nfc_units(&self.buf)).then_some(NOT_NFC)
    }

    fn complain(&mut self, found: &mut Vec<&'static str>) {
        found.push(NOT_NFC);
        self.already_complained = true;
    }
}

fn is_high_surrogate(u: u16) -> bool {
    (0xD800..=0xDBFF).contains(&u)
}

/// Java's `isComposingChar(Character.toCodePoint(high, low))`.
fn composing_pair(high: u16, low: u16) -> bool {
    let code = 0x10000 + ((u32::from(high) - 0xD800) << 10) + u32::from(low).wrapping_sub(0xDC00);
    char::from_u32(code).is_some_and(is_composing)
}

fn is_nfc_units(units: &[u16]) -> bool {
    is_nfc(&String::from_utf16_lossy(units))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(pieces: &[&str]) -> Vec<&'static str> {
        let mut checker = SourceNfc::default();
        let mut found = Vec::new();
        for piece in pieces {
            let units: Vec<u16> = piece.encode_utf16().collect();
            found.extend(checker.characters(&units));
        }
        found.extend(checker.end());
        found
    }

    #[test]
    fn nfc_text_passes() {
        assert!(run(&["<a>caf\u{e9}</a>"]).is_empty());
    }

    #[test]
    fn decomposed_text_is_reported_once() {
        assert_eq!(run(&["<a>cafe\u{301}</a>", "e\u{301}"]), [NOT_NFC]);
    }

    #[test]
    fn a_composing_character_across_pieces_is_checked_at_the_end() {
        assert_eq!(run(&["<a>e", "\u{301}"]), [NOT_NFC]);
    }

    #[test]
    fn a_leading_composing_character_is_reported() {
        assert_eq!(run(&["\u{301}<a/>"]), [COMPOSING_START]);
    }
}
