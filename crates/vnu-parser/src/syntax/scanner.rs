use super::charrefs;
use super::comments;
use super::doctypes;
use super::eof;
use super::tag_report::placed;
use super::tags;
use crate::context::LineIndex;
use vnu_core::VNuMessage;

/// Gives `msgs[*stamped..]` the location of `offset` and marks them stamped.
fn stamp(msgs: &mut [VNuMessage], stamped: &mut usize, line_index: &LineIndex, offset: usize) {
    if *stamped < msgs.len() {
        let loc = line_index.location(offset);
        // A message with no first position was placed where it was found.
        for m in msgs[*stamped..]
            .iter_mut()
            .filter(|m| m.first_line.is_some())
        {
            m.first_line = Some(loc.line);
            m.last_line = Some(loc.line);
            m.first_column = Some(loc.col);
            m.last_column = Some(loc.col);
        }
        *stamped = msgs.len();
    }
}

/// Reports Java's tokenizer errors for `src`. Each message gets the location of the
/// construct that caused it, so the caller can merge the messages into the token
/// stream in document order.
pub fn scan_syntax(src: &str, xhtml: bool, line_index: &LineIndex, msgs: &mut Vec<VNuMessage>) {
    let from = msgs.len();
    let mut stamped = msgs.len();
    let mut start = 0;
    let bytes = src.as_bytes();
    let len = bytes.len();
    let mut i = 0;

    let mut open_comments = 0usize;
    let mut close_comments = 0usize;
    let mut doctype_count = 0usize;
    let has_escaped_bogus = src.contains("<\\!");
    let last_premature_end = memchr::memmem::rfind(bytes, b"--!>");

    while i < len {
        stamp(msgs, &mut stamped, line_index, start);
        start = i;
        let b = bytes[i];

        // 1. Raw byte errors
        if b == 0 {
            let is_escaped = i > 0 && bytes[i - 1] == b'\\';
            if !is_escaped && !has_escaped_bogus {
                msgs.push(VNuMessage::error("Saw U+0000 in stream.".to_string(), 1, 1));
            }
            i += 1;
            continue;
        } else if b >= 0xF0 && i + 4 <= len {
            // Check astral non-character in single pass
            if let Ok(s) = std::str::from_utf8(&bytes[i..i + 4]) {
                if let Some(ch) = s.chars().next() {
                    let cp = ch as u32;
                    if cp > 0xFFFF && (cp & 0xFFFE) == 0xFFFE {
                        msgs.push(VNuMessage::error("Astral non-character.".to_string(), 1, 1));
                    }
                }
            }
        }

        // 2. Character reference start: '&'
        if b == b'&' {
            let advanced =
                charrefs::handle_charref(bytes, i, charrefs::CharRefIn::Text, line_index, msgs);
            i += advanced.max(1);
            continue;
        }

        // 3. Markup start: '<'
        if b == b'<' {
            if i + 9 <= len && &bytes[i..i + 9] == b"<![CDATA[" {
                if let Some(end_cdata) = memchr::memmem::find(&bytes[i + 9..], b"]]>") {
                    i += 9 + end_cdata + 3;
                    continue;
                }
            }
            if i + 4 <= len && &bytes[i..i + 4] == b"<!--" {
                let advanced = comments::handle_comment(
                    bytes,
                    i,
                    last_premature_end,
                    &mut open_comments,
                    &mut close_comments,
                    line_index,
                    msgs,
                );
                i += advanced.max(1);
                continue;
            }

            if i + 9 <= len && bytes[i..i + 9].eq_ignore_ascii_case(b"<!doctype") {
                let advanced = doctypes::handle_doctype(bytes, i, src, &mut doctype_count, msgs);
                i += advanced.max(1);
                continue;
            }

            if i + 8 <= len && &bytes[i..i + 8] == b"<!bogus>" {
                msgs.push(VNuMessage::error("Bogus comment.".to_string(), 1, 1));
                i += 8;
                continue;
            }
            if i + 3 <= len && &bytes[i..i + 3] == b"<!>" {
                msgs.push(VNuMessage::error("Bogus comment.".to_string(), 1, 1));
                i += 3;
                continue;
            }

            let advanced = tags::handle_tag_open(bytes, i, xhtml, line_index, msgs).max(1);
            if let Some(name) = raw_text_start_tag(bytes, i) {
                // Script and style source is not markup. A "<" inside it is not a tag.
                i = raw_element_end(bytes, i + advanced, name);
                continue;
            }
            i += advanced;
            continue;
        }

        // Nothing else starts a construct: skip to the next byte that can.
        i += 1;
        let stop = memchr::memchr3(0, b'&', b'<', &bytes[i..]).map_or(len, |k| i + k);
        let skipped = &bytes[i..stop];
        i = if skipped.is_ascii() {
            stop
        } else {
            skipped
                .iter()
                .position(|&b| b >= 0xF0)
                .map_or(stop, |k| i + k)
        };
    }

    stamp(msgs, &mut stamped, line_index, start);
    // End-of-file checks
    eof::check_eof(src, open_comments, close_comments, msgs);
    stamp(msgs, &mut stamped, line_index, len);
    keep_first_private_use_warning(src, line_index, msgs, from);
    if !xhtml {
        let checked = checked_chars(src)
            .map(|(offset, m)| placed(m, line_index, offset))
            .collect();
        merge_by_position(msgs, from, checked);
    }
}

const NOT_XML_FORM_FEED: &str = "This document is not mappable to XML 1.0 without data loss due to U+000c which is not a legal XML 1.0 character.";

/// Java `ErrorReportingTokenizer.checkChar`, which sees every character of an
/// HTML stream, character references not expanded. U+0000, the astral
/// non-characters and the Private Use Area are reported elsewhere.
fn check_char(c: char) -> Option<VNuMessage> {
    let cp = c as u32;
    if c == '\u{c}' {
        return Some(VNuMessage::warning(NOT_XML_FORM_FEED, 1, 1));
    }
    let forbidden = (cp < 0x20 && !matches!(c, '\0' | '\t' | '\n' | '\r'))
        || (cp <= 0xffff && cp & 0xfffe == 0xfffe)
        || (0x7f..=0x9f).contains(&cp)
        || (0xfdd0..=0xfdef).contains(&cp);
    forbidden.then(|| VNuMessage::error(format!("Forbidden code point U+{cp:04x}."), 1, 1))
}

/// Whether `src` has a character `checkChar` reports, so the scan must run.
pub fn has_checked_char(src: &str) -> bool {
    checked_chars(src).next().is_some()
}

/// The `check_char` messages of `src` with their byte offsets. Only C0 controls
/// (but NUL, tab, LF and CR), DEL and the UTF-8 lead bytes of U+0080..U+00BF and
/// U+F000..U+FFFF can start a reported character, so other bytes are skipped
/// without decoding.
fn checked_chars(src: &str) -> impl Iterator<Item = (usize, VNuMessage)> + '_ {
    charrefs::positions_where(src.as_bytes(), |b| {
        (b < 0x20 && !matches!(b, 0 | b'\t' | b'\n' | b'\r')) | matches!(b, 0x7f | 0xC2 | 0xEF)
    })
    .filter_map(move |offset| {
        let c = src.get(offset..)?.chars().next()?;
        check_char(c).map(|m| (offset, m))
    })
}

/// Merges `incoming`, in document order, into `msgs[from..]`, also in document
/// order: each one goes before every message at the same or a later position.
pub fn merge_by_position(msgs: &mut Vec<VNuMessage>, from: usize, incoming: Vec<VNuMessage>) {
    if incoming.is_empty() {
        return;
    }
    let position = |m: &VNuMessage| Some((m.last_line?, m.last_column?));
    let stream = msgs.split_off(from);
    msgs.reserve(stream.len() + incoming.len());
    let mut incoming = incoming.into_iter().peekable();
    for msg in stream {
        if let Some(at) = position(&msg) {
            while let Some(next) = incoming.next_if(|m| position(m).is_some_and(|p| p <= at)) {
                msgs.push(next);
            }
        }
        msgs.push(msg);
    }
    msgs.extend(incoming);
}

/// Java warns about the Private Use Area once, at the first PUA character its
/// tokenizer reads: one in the stream (`checkChar` sees every character) or one a
/// character reference expands to.
fn keep_first_private_use_warning(
    src: &str,
    line_index: &LineIndex,
    msgs: &mut Vec<VNuMessage>,
    from: usize,
) {
    let position = |m: &VNuMessage| Some((m.last_line?, m.last_column?));
    let is_warning = |m: &VNuMessage| m.message == charrefs::PRIVATE_USE_WARNING;
    let from_ref = msgs[from..]
        .iter()
        .find(|m| is_warning(m))
        .and_then(position);
    let raw = charrefs::find_private_use(src)
        .map(|offset| line_index.location(offset))
        .filter(|loc| from_ref.is_none_or(|at| (loc.line, loc.col) < at));

    let mut index = 0;
    let mut seen = false;
    msgs.retain(|m| {
        index += 1;
        if index <= from || !is_warning(m) {
            return true;
        }
        let keep = raw.is_none() && !seen;
        seen = true;
        keep
    });
    if let Some(loc) = raw {
        // Java points at the character itself, like the character reference errors.
        let mut warning = VNuMessage::warning(charrefs::PRIVATE_USE_WARNING, loc.line, loc.col);
        warning.first_line = None;
        warning.first_column = None;
        // The caller merges scan messages by position, so keep them in order.
        let at = msgs[from..]
            .iter()
            .position(|m| position(m).is_some_and(|p| p > (loc.line, loc.col)))
            .map_or(msgs.len(), |i| from + i);
        msgs.insert(at, warning);
    }
}

const RAW_TEXT_ELEMENTS: [&str; 9] = [
    "script",
    "style",
    "iframe",
    "xmp",
    "noembed",
    "noframes",
    "textarea",
    "title",
    "plaintext",
];

/// Name of the raw text element whose start tag begins at `idx`, without allocating.
fn raw_text_start_tag(bytes: &[u8], idx: usize) -> Option<&'static str> {
    if bytes.get(idx) != Some(&b'<') {
        return None;
    }
    let start = idx + 1;
    let mut j = start;
    while j < bytes.len()
        && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'-' || bytes[j] == b':')
    {
        j += 1;
    }
    let name = &bytes[start..j];
    if name.is_empty() || !name[0].is_ascii_alphabetic() {
        return None;
    }
    RAW_TEXT_ELEMENTS
        .into_iter()
        .find(|el| el.as_bytes().eq_ignore_ascii_case(name))
}

/// Index just after the matching end tag. Raw text runs to EOF when the end tag is missing.
fn raw_element_end(bytes: &[u8], content_at: usize, name: &str) -> usize {
    if name == "plaintext" || content_at >= bytes.len() {
        return bytes.len();
    }
    let name_bytes = name.as_bytes();
    let mut i = content_at;
    while i + 2 + name_bytes.len() <= bytes.len() {
        if bytes[i] == b'<'
            && bytes[i + 1] == b'/'
            && bytes[i + 2..i + 2 + name_bytes.len()].eq_ignore_ascii_case(name_bytes)
        {
            let after = i + 2 + name_bytes.len();
            let boundary = after >= bytes.len()
                || bytes[after].is_ascii_whitespace()
                || bytes[after] == b'>'
                || bytes[after] == b'/';
            if boundary {
                return bytes[after..]
                    .iter()
                    .position(|byte| *byte == b'>')
                    .map(|rel| after + rel + 1)
                    .unwrap_or(bytes.len());
            }
        }
        i += 1;
    }
    bytes.len()
}
