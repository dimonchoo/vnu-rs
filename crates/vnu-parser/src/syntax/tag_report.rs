//! Turns what the start-tag tokenizer found into Java's messages.

use super::charrefs::{CharRefIn, handle_charref};
use super::tags::{AttributeEvent, ScannedTag, TagIssue, is_space};
use crate::context::LineIndex;
use vnu_core::VNuMessage;

/// Reports the errors in the start tag at `idx` and Java's checks on the attributes
/// its tokenizer added, in the order Java reports them.
pub(super) fn report_start_tag(
    bytes: &[u8],
    idx: usize,
    tag: &ScannedTag,
    line_index: &LineIndex,
    msgs: &mut Vec<VNuMessage>,
) {
    let tag_name_end = bytes[idx + 1..]
        .iter()
        .position(|&b| is_space(b) || b == b'/' || b == b'>')
        .map_or(bytes.len(), |p| idx + 1 + p);
    let is_meta = bytes[idx + 1..tag_name_end].eq_ignore_ascii_case(b"meta");
    let mut issues = tag.issues.iter();
    let mut reported = 0;
    for attr in &tag.attributes {
        for issue in issues.by_ref().take(attr.reported - reported) {
            report_issue(bytes, issue, line_index, msgs);
        }
        reported = attr.reported;
        if let Some(msg) = check_attribute(bytes, is_meta, attr, line_index) {
            msgs.push(msg);
        }
    }
    for issue in issues {
        report_issue(bytes, issue, line_index, msgs);
    }
}

fn report_issue(
    bytes: &[u8],
    issue: &TagIssue,
    line_index: &LineIndex,
    msgs: &mut Vec<VNuMessage>,
) {
    let msg = match issue {
        TagIssue::Error { offset, text } => at(line_index, *offset, *text),
        TagIssue::QuoteBeforeName { offset } => at(
            line_index,
            *offset,
            format!(
                "Saw “{}” when expecting an attribute name. Probable cause: “=” missing immediately before.",
                bytes[*offset] as char
            ),
        ),
        TagIssue::QuoteInName { offset } => at(
            line_index,
            *offset,
            format!(
                "Quote “{}” in attribute name. Probable cause: Matching quote missing somewhere earlier.",
                bytes[*offset] as char
            ),
        ),
        TagIssue::InUnquotedValue { offset } => at(
            line_index,
            *offset,
            format!(
                "“{}” in an unquoted attribute value. Probable causes: Attributes running together or a URL query string in an unquoted attribute value.",
                bytes[*offset] as char
            ),
        ),
        // Java reports it where the name ends.
        TagIssue::DuplicateAttribute { name } => at(
            line_index,
            name.end,
            format!(
                "Duplicate attribute “{}”.",
                String::from_utf8_lossy(&bytes[name.clone()]).to_ascii_lowercase()
            ),
        ),
        TagIssue::CharRef { offset } => {
            handle_charref(bytes, *offset, CharRefIn::Attribute, line_index, msgs);
            return;
        }
        TagIssue::Eof { text } => VNuMessage::error(*text, 1, 1),
    };
    msgs.push(msg);
}

/// Java's `addAttributeWithoutValue` / `addAttributeWithValue` checks on `attr`.
fn check_attribute(
    bytes: &[u8],
    is_meta: bool,
    attr: &AttributeEvent,
    line_index: &LineIndex,
) -> Option<VNuMessage> {
    let name = &bytes[attr.name.clone()];
    // Java's reader passes the meta boundary once it has read the first 1024 bytes.
    if is_meta && attr.offset >= 1024 && name.eq_ignore_ascii_case(b"charset") {
        return Some(at(
            line_index,
            attr.offset,
            "A “charset” attribute on a “meta” element found after the first 1024 bytes.",
        ));
    }
    if attr.valueless && (name.eq_ignore_ascii_case(b"src") || name.eq_ignore_ascii_case(b"href")) {
        return Some(placed(
            VNuMessage::warning(
                format!(
                    "Attribute “{}” without an explicit value seen. The attribute may be dropped by IE7.",
                    String::from_utf8_lossy(name).to_ascii_lowercase()
                ),
                1,
                1,
            ),
            line_index,
            attr.offset,
        ));
    }
    None
}

/// Java reports a tokenizer error at the character it read, with no first position.
fn at(line_index: &LineIndex, offset: usize, text: impl Into<String>) -> VNuMessage {
    placed(VNuMessage::error(text, 1, 1), line_index, offset)
}

/// Puts `msg` at the character at `offset`, with no first position.
pub(super) fn placed(mut msg: VNuMessage, line_index: &LineIndex, offset: usize) -> VNuMessage {
    let loc = line_index.location(offset);
    msg.last_line = Some(loc.line);
    msg.last_column = Some(loc.col);
    msg.first_line = None;
    msg.first_column = None;
    msg
}
