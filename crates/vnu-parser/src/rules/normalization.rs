//! Port of Java `nu.validator.checker.NormalizationChecker`: text runs and
//! attribute values must be in Unicode Normalization Form C.
//!
//! Java works on the UTF-16 chunks its tokenizer hands to `characters()`, which
//! end at `<` or `&`. html5ever also splits text at line feeds, so the engine
//! collects the pieces and calls [`NormalizationRule::end_chunk`] where Java's
//! chunk ends.

use crate::context::{ElementContext, ValidationContext};
use crate::rule::Rule;
use crate::rules::aria::implicit_role::is_html_element;
use unicode_normalization::char::canonical_combining_class;
use unicode_normalization::{IsNormalized, UnicodeNormalization, is_nfc_quick};
use vnu_core::VNuMessage;

#[derive(Default)]
pub struct NormalizationRule {
    /// Text of the current chunk, as html5ever delivered it.
    chunk: String,
    chunk_line: usize,
    /// The column the chunk's messages name: the XML parser's locator at the
    /// `characters()` call, 1 under the HTML parser.
    chunk_col: usize,
    /// Java's `buf`: the tail of the run that may still combine with what follows.
    buf: Vec<u16>,
    /// The UTF-16 units of the chunk `end_chunk` works on, kept for reuse.
    units: Vec<u16>,
    started_run: bool,
    complained: bool,
}

/// Java `COMPOSING_CHARACTERS`: `[[:nfc_qc=maybe:][:^ccc=0:]]`.
pub(crate) fn is_composing(c: char) -> bool {
    canonical_combining_class(c) != 0 || is_nfc_quick(std::iter::once(c)) == IsNormalized::Maybe
}

pub(crate) fn is_composing_unit(u: u16) -> bool {
    (0xD800..=0xDFFF).contains(&u) || char::from_u32(u32::from(u)).is_some_and(is_composing)
}

/// Whether `s` has a character at or above U+0300, the first one that composes
/// or is not NFC quick-check Yes. UTF-8 lead bytes below 0xCC encode only
/// characters below it.
fn may_compose(s: &str) -> bool {
    s.bytes().any(|b| b >= 0xCC)
}

fn nfc_of(units: &[u16]) -> Option<String> {
    if units.iter().all(|&u| u < 0x300) {
        return None;
    }
    let text = String::from_utf16_lossy(units);
    (is_nfc_quick(text.chars()) != IsNormalized::Yes)
        .then(|| text.nfc().collect::<String>())
        .filter(|nfc| *nfc != text)
}

/// Java's message emitter runs `scrub()` on the quoted text: a leading composing
/// character gets a space in front so it does not combine with the quote mark.
fn text_run_message(nfc: &str, line: usize, col: usize) -> VNuMessage {
    let space = if nfc.chars().next().is_some_and(is_composing) {
        " "
    } else {
        ""
    };
    let nfc = format!("{space}{nfc}").nfc().collect::<String>();
    VNuMessage::warning(
        format!(
            "Text run is not in Unicode Normalization Form C. Should instead be “{nfc}”. (Copy and paste that into your source document to replace the un-normalized text.)"
        ),
        line,
        col,
    )
}

impl NormalizationRule {
    /// Java `characters()` for the chunk collected so far.
    pub fn end_chunk(&mut self) -> Vec<VNuMessage> {
        if self.chunk.is_empty() {
            return Vec::new();
        }
        let mut ch = std::mem::take(&mut self.units);
        ch.clear();
        ch.extend(self.chunk.encode_utf16());
        self.chunk.clear();
        let msgs = self.end_units(&ch);
        self.units = ch;
        msgs
    }

    /// Java `characters()` on the UTF-16 units of one chunk.
    fn end_units(&mut self, ch: &[u16]) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        let line = self.chunk_line;
        if self.complained {
            return msgs;
        }
        if !self.started_run {
            self.started_run = true;
            let starts_composing = match char::decode_utf16(ch.iter().copied()).next() {
                Some(Ok(c)) => is_composing(c),
                _ => true,
            };
            if starts_composing {
                msgs.push(VNuMessage::warning(
                    "Text run starts with a composing character.",
                    line,
                    self.chunk_col,
                ));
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
                return msgs;
            }
            if let Some(nfc) = nfc_of(&self.buf) {
                msgs.push(text_run_message(&nfc, line, self.chunk_col));
                self.complained = true;
            }
            self.buf.clear();
        }
        let start = i;
        let mut i = stop - 1;
        while i > start && is_composing_unit(ch[i]) {
            i -= 1;
        }
        if i > start && !self.complained {
            if let Some(nfc) = nfc_of(&ch[start..i]) {
                msgs.push(text_run_message(&nfc, line, self.chunk_col));
                self.complained = true;
            }
        }
        self.buf.extend_from_slice(&ch[i..]);
        msgs
    }

    /// Java `flush()`, run on every start and end tag.
    fn flush(&mut self, line: usize, col: usize, msgs: &mut Vec<VNuMessage>) {
        if !self.complained {
            if let Some(nfc) = nfc_of(&self.buf) {
                msgs.push(text_run_message(&nfc, line, col));
            }
        }
        self.buf.clear();
        self.started_run = false;
        self.complained = false;
    }
}

impl Rule for NormalizationRule {
    fn name(&self) -> &'static str {
        "normalization"
    }

    fn reset(&mut self) {
        *self = Self::default();
    }

    fn handles_character_tokens(&self) -> bool {
        true
    }

    fn interested_in_characters(&self, _ctx: &ValidationContext) -> bool {
        true
    }

    fn end_text_chunk(&mut self) -> Vec<VNuMessage> {
        self.end_chunk()
    }

    fn on_characters(
        &mut self,
        ctx: &ValidationContext,
        text: &str,
        line: usize,
        col: usize,
    ) -> Vec<VNuMessage> {
        self.chunk.push_str(text);
        self.chunk_line = line;
        self.chunk_col = if ctx.xml_schema { col } else { 1 };
        Vec::new()
    }

    fn on_start_tag(&mut self, ctx: &ValidationContext, tag: &ElementContext) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        self.flush(tag.line, tag.col, &mut msgs);
        if !tag.attrs.iter().any(|(_, value)| may_compose(value)) {
            return msgs;
        }
        let html = is_html_element(ctx, tag);
        let element_ns = if html {
            "http://www.w3.org/1999/xhtml"
        } else if ctx
            .open_elements
            .iter()
            .rev()
            .find_map(|e| match e.name.as_str() {
                "svg" => Some(true),
                "math" => Some(false),
                _ => None,
            })
            == Some(true)
            || tag.name == "svg"
        {
            "http://www.w3.org/2000/svg"
        } else {
            "http://www.w3.org/1998/Math/MathML"
        };
        for (name, value) in tag.attrs.iter() {
            if value.is_empty() {
                continue;
            }
            let (local, ns) = match name.split_once(':') {
                _ if html => (name.as_str(), ""),
                Some(("xlink", local)) => (local, "http://www.w3.org/1999/xlink"),
                Some(("xml", local)) => (local, "http://www.w3.org/XML/1998/namespace"),
                Some(("xmlns", local)) => (local, "http://www.w3.org/2000/xmlns/"),
                _ if name == "xmlns" => (name.as_str(), "http://www.w3.org/2000/xmlns/"),
                _ => (name.as_str(), ""),
            };
            let in_ns = if ns.is_empty() {
                String::new()
            } else {
                format!(" in namespace “{ns}”")
            };
            let problem = if value.chars().next().is_some_and(is_composing) {
                "starts with a composing character"
            } else if is_nfc_quick(value.chars()) != IsNormalized::Yes
                && value.nfc().ne(value.chars())
            {
                "is not in Unicode Normalization Form C"
            } else {
                continue;
            };
            msgs.push(VNuMessage::warning(
                format!(
                    "The value of attribute “{local}”{in_ns} on element “{}” from namespace “{element_ns}” {problem}.",
                    tag.name
                ),
                tag.line,
                tag.col,
            ));
        }
        msgs
    }

    fn on_end_tag(
        &mut self,
        _ctx: &ValidationContext,
        _name: &str,
        line: usize,
        col: usize,
    ) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        self.flush(line, col, &mut msgs);
        msgs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(chunks: &[&str]) -> Vec<String> {
        let mut rule = NormalizationRule::default();
        let mut out = Vec::new();
        for chunk in chunks {
            rule.chunk.push_str(chunk);
            out.extend(rule.end_chunk());
        }
        rule.flush(1, 1, &mut out);
        out.into_iter().map(|m| m.message).collect()
    }

    #[test]
    fn java_leaves_the_last_character_for_the_next_chunk() {
        let msgs = run(&["e\u{301} Vie\u{302}t"]);
        assert_eq!(msgs.len(), 1);
        assert!(msgs[0].contains("“é Viê”"), "{msgs:?}");
    }

    #[test]
    fn composing_start_and_tail_flush() {
        let msgs = run(&["\u{301}x", "e\u{301}"]);
        assert_eq!(msgs[0], "Text run starts with a composing character.");
        assert_eq!(msgs.len(), 2, "{msgs:?}");
    }
}
