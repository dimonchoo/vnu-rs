use crate::context::LineIndex;
use html5ever::data::NAMED_ENTITIES;
use vnu_core::VNuMessage;

/// Java `ErrorReportingTokenizer.warnAboutPrivateUseChar`, given once per document.
pub const PRIVATE_USE_WARNING: &str = "Document uses the Unicode Private Use Area(s), which should not be used in publicly exchanged documents. (Charmod C073)";

/// Java `isPrivateUse` (BMP) and `isAstralPrivateUse`.
pub fn is_private_use(c: char) -> bool {
    matches!(c as u32, 0xE000..=0xF8FF | 0xF0000..=0xFFFFD | 0x100000..=0x10FFFD)
}

/// Byte offset of the first Private Use Area character in `s`. Only the UTF-8
/// lead bytes of U+E000..U+FFFF and U+C0000..U+10FFFF can start one, so other
/// bytes are skipped without decoding.
pub fn find_private_use(s: &str) -> Option<usize> {
    positions_where(s.as_bytes(), |b| matches!(b, 0xEE | 0xEF | 0xF3 | 0xF4)).find(|&i| {
        s.get(i..)
            .and_then(|rest| rest.chars().next())
            .is_some_and(is_private_use)
    })
}

/// Offsets of the bytes of `bytes` that `hit` accepts, in order. Chunks without
/// one are skipped by a branch-free test the compiler vectorizes.
pub(crate) fn positions_where<'a>(
    bytes: &'a [u8],
    hit: impl Fn(u8) -> bool + Copy + 'a,
) -> impl Iterator<Item = usize> + 'a {
    const CHUNK: usize = 32;
    bytes
        .chunks(CHUNK)
        .enumerate()
        .filter(move |(_, chunk)| chunk.iter().fold(false, |any, &b| any | hit(b)))
        .flat_map(move |(k, chunk)| {
            chunk
                .iter()
                .enumerate()
                .filter(move |&(_, &b)| hit(b))
                .map(move |(j, _)| k * CHUNK + j)
        })
}

/// Where a character reference is read: Java's tokenizer treats a named reference
/// without a semicolon differently in text and in attribute values.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CharRefIn {
    Text,
    Attribute,
}

/// Reports Java's errors for the character reference whose `&` is at `idx` and
/// returns how many bytes it took.
pub fn handle_charref(
    bytes: &[u8],
    idx: usize,
    place: CharRefIn,
    line_index: &LineIndex,
    msgs: &mut Vec<VNuMessage>,
) -> usize {
    if idx + 1 >= bytes.len() {
        return 1;
    }

    if bytes[idx + 1] == b'#' {
        let after_hash = &bytes[idx + 2..];
        if after_hash.is_empty() || after_hash[0] == b';' {
            msgs.push(VNuMessage::error("No digits after “&#”.".to_string(), 1, 1));
            return 2;
        }

        let is_hex = after_hash[0] == b'x' || after_hash[0] == b'X';
        if is_hex {
            if after_hash.len() > 1 && !after_hash[1].is_ascii_hexdigit() {
                msgs.push(VNuMessage::error("No digits after “”.".to_string(), 1, 1));
                return 3;
            }
            if after_hash.len() == 1 || after_hash[1] == b';' {
                msgs.push(VNuMessage::error(
                    "No digits after “&#x”.".to_string(),
                    1,
                    1,
                ));
                return 3;
            }
        }

        let mut end = idx + 2 + if is_hex { 1 } else { 0 };
        while end < bytes.len()
            && ((is_hex && bytes[end].is_ascii_hexdigit())
                || (!is_hex && bytes[end].is_ascii_digit()))
        {
            end += 1;
        }

        let has_semi = end < bytes.len() && bytes[end] == b';';
        let num_bytes = &bytes[idx + 2 + if is_hex { 1 } else { 0 }..end];
        let num_str = std::str::from_utf8(num_bytes).unwrap_or("");
        let cp_opt = if is_hex {
            u32::from_str_radix(num_str, 16).ok()
        } else {
            num_str.parse::<u32>().ok()
        };

        if let Some(cp) = cp_opt {
            let from = msgs.len();
            if !has_semi {
                msgs.push(VNuMessage::error(
                    "Character reference was not terminated by a semicolon.".to_string(),
                    1,
                    1,
                ));
            }
            validate_codepoint(cp, msgs);
            // Java reports these at the `;`, or at the character that ended the
            // digits, with no start position.
            let loc = line_index.location(end.min(bytes.len().saturating_sub(1)));
            for msg in &mut msgs[from..] {
                msg.first_line = None;
                msg.first_column = None;
                msg.last_line = Some(loc.line);
                msg.last_column = Some(loc.col);
            }
        }

        (end - idx) + if has_semi { 1 } else { 0 }
    } else {
        named_charref(bytes, idx, place, line_index, msgs)
    }
}

/// Java `Tokenizer` named character reference states: the longest entity name
/// (with or without its semicolon) that the text after `&` starts with.
fn named_charref(
    bytes: &[u8],
    idx: usize,
    place: CharRefIn,
    line_index: &LineIndex,
    msgs: &mut Vec<VNuMessage>,
) -> usize {
    if !bytes[idx + 1].is_ascii_alphabetic() {
        return 1;
    }
    // Java keeps reading while the text is a prefix of some name; `stop` is the
    // first byte that is not, and `matched` the length of the longest full name.
    let name_start = idx + 1;
    let mut end = name_start;
    let mut matched = None;
    while end < bytes.len() {
        let Ok(prefix) = std::str::from_utf8(&bytes[name_start..=end]) else {
            break;
        };
        let Some(&value) = NAMED_ENTITIES.get(prefix) else {
            break;
        };
        end += 1;
        if value != (0, 0) {
            matched = Some(end);
        }
        if bytes[end - 1] == b';' {
            break;
        }
    }
    let stop = bytes.get(end).copied();
    // Java reports these two at the `&`, with no start position.
    let at = |offset: usize, text: &str| {
        let loc = line_index.location(offset);
        let mut msg = VNuMessage::error(text, loc.line, loc.col);
        msg.first_line = None;
        msg.first_column = None;
        msg
    };
    let no_match = || {
        at(
            idx,
            "“&” did not start a character reference. (“&” probably should have been escaped as “&amp;”.)",
        )
    };
    let Some(matched) = matched else {
        if stop == Some(b';') {
            msgs.push(no_match());
        }
        return end - idx;
    };
    if bytes[matched - 1] == b';' {
        return end - idx;
    }
    match place {
        CharRefIn::Attribute => {
            let next = if matched == end { stop } else { Some(bytes[matched]) };
            if next.is_some_and(|c| c == b'=' || c.is_ascii_alphanumeric()) {
                if stop == Some(b';') {
                    msgs.push(no_match());
                }
            } else {
                msgs.push(at(
                    idx,
                    "The string following “&” was interpreted as a character reference. (“&” probably should have been escaped as “&amp;”.)",
                ));
            }
        }
        CharRefIn::Text => msgs.push(at(
            end,
            "Named character reference was not terminated by a semicolon. (Or “&” should have been escaped as “&amp;”.)",
        )),
    }
    end - idx
}

fn validate_codepoint(cp: u32, msgs: &mut Vec<VNuMessage>) {
    if cp == 0 {
        msgs.push(VNuMessage::error(
            "Character reference expands to zero.".to_string(),
            1,
            1,
        ));
    } else if cp == 13 {
        msgs.push(VNuMessage::error(
            "A numeric character reference expanded to carriage return.".to_string(),
            1,
            1,
        ));
    } else if (0x80..=0x9F).contains(&cp) {
        msgs.push(VNuMessage::error(
            "A numeric character reference expanded to the C1 controls range.".to_string(),
            1,
            1,
        ));
    } else if (0xD800..=0xDFFF).contains(&cp) {
        msgs.push(VNuMessage::error(
            "Character reference expands to a surrogate.".to_string(),
            1,
            1,
        ));
    } else if cp > 0x10FFFF {
        msgs.push(VNuMessage::error(
            "Character reference outside the permissible Unicode range.".to_string(),
            1,
            1,
        ));
    } else if (0xFDD0..=0xFDEF).contains(&cp) {
        msgs.push(VNuMessage::error(
            "Character reference expands to a permanently unassigned code point.".to_string(),
            1,
            1,
        ));
    } else if (cp & 0xFFFE) == 0xFFFE || (cp & 0xFFFF) == 0xFFFF {
        if cp > 0xFFFF {
            msgs.push(VNuMessage::error(
                format!(
                    "Character reference expands to an astral non-character (U+{:x}).",
                    cp
                ),
                1,
                1,
            ));
        } else {
            msgs.push(VNuMessage::error(
                format!(
                    "Character reference expands to a non-character (U+{:x}).",
                    cp
                ),
                1,
                1,
            ));
        }
    } else if (cp < 0x20 && cp != 9 && cp != 10 && cp != 12 && cp != 13) || cp == 0x7F {
        msgs.push(VNuMessage::error(
            format!(
                "Character reference expands to a control character (U+{:04x}).",
                cp
            ),
            1,
            1,
        ));
    } else if char::from_u32(cp).is_some_and(is_private_use) {
        // `maybeWarnPrivateUse(Astral)`; the scan keeps only the first one.
        msgs.push(VNuMessage::warning(PRIVATE_USE_WARNING, 1, 1));
    }
}
