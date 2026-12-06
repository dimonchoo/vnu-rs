use super::tag_report::placed;
use crate::context::LineIndex;
use vnu_core::VNuMessage;

pub fn handle_tag_open(
    bytes: &[u8],
    idx: usize,
    xhtml: bool,
    line_index: &LineIndex,
    msgs: &mut Vec<VNuMessage>,
) -> usize {
    if idx + 1 >= bytes.len() {
        return 1;
    }

    let next = bytes[idx + 1];

    if next == b'?' {
        if xhtml {
            return 2;
        }
        let error = VNuMessage::error(
            "Saw “<?”. Probable cause: Attempt to use an XML processing instruction in HTML. (XML processing instructions are not supported in HTML.)",
            1,
            1,
        );
        msgs.push(placed(error, line_index, idx + 1));
        // Java reads the rest as a bogus comment.
        return report_bogus_comment(bytes, idx + 2, line_index, msgs) - idx;
    }

    if next == b'>' {
        msgs.push(VNuMessage::error(
            "Saw “<>”. Probable causes: Unescaped “<” (escape as “&lt;”) or mistyped start tag."
                .to_string(),
            1,
            1,
        ));
        return 2;
    }

    if next == b'/' {
        return handle_end_tag(bytes, idx, line_index, msgs);
    }

    // "a < b" is text, not a tag. Scanning until the next ">" invents quote errors.
    if next.is_ascii_whitespace() {
        return 1;
    }
    if next == b'!' {
        // Comments, doctypes and CDATA sections are handled before this point.
        // `<!-` then another character: Java reconsumes that character.
        let body = if bytes.get(idx + 2) == Some(&b'-') {
            idx + 3
        } else {
            idx + 2
        };
        let error = VNuMessage::error("Bogus comment.", 1, 1);
        msgs.push(placed(error, line_index, body.min(bytes.len() - 1)));
        return report_bogus_comment(bytes, body, line_index, msgs) - idx;
    }
    if !next.is_ascii_alphabetic() {
        let error = VNuMessage::error(
            format!(
                "Bad character “{}” after “<”. Probable cause: Unescaped “<”. Try escaping it as “&lt;”.",
                next as char
            ),
            1,
            1,
        );
        msgs.push(placed(error, line_index, idx + 1));
        // Java reconsumes the character in the data state: it can open a tag itself.
        return 1;
    }

    let tag = scan_start_tag(bytes, idx);
    super::tag_report::report_start_tag(bytes, idx, &tag, line_index, msgs);
    tag.len
}

/// What Java's tokenizer found in a start tag.
pub(super) struct ScannedTag {
    /// The length of the tag, up to its `>` or the end of the file.
    pub len: usize,
    /// The attributes the tokenizer added, in order.
    pub attributes: Vec<AttributeEvent>,
    /// The errors inside the tag, in the order Java reports them.
    pub issues: Vec<TagIssue>,
    /// Whether the `>` came right after a `/`.
    pub self_closing: bool,
}

/// An attribute Java's tokenizer added to a start tag.
pub(super) struct AttributeEvent {
    /// The byte range of the attribute name.
    pub name: std::ops::Range<usize>,
    /// Whether the attribute was written without a value.
    pub valueless: bool,
    /// The offset of the character that completed the attribute.
    pub offset: usize,
    /// How many issues the tag had when the attribute was added. Java reports the
    /// checks on an added attribute right after them.
    pub reported: usize,
}

/// An error inside a start tag. `offset` is the character Java reports it at.
pub(super) enum TagIssue {
    /// An error with a fixed text.
    Error { offset: usize, text: &'static str },
    /// A quote where an attribute name should start.
    QuoteBeforeName { offset: usize },
    /// A quote inside an attribute name.
    QuoteInName { offset: usize },
    /// A quote or `=` inside an unquoted attribute value.
    InUnquotedValue { offset: usize },
    /// A repeated attribute name, which Java drops.
    DuplicateAttribute { name: std::ops::Range<usize> },
    /// A `&` inside an attribute value.
    CharRef { offset: usize },
    /// The file ended inside the tag.
    Eof { text: &'static str },
}

/// Lowercased names of the attributes of the start tag at `idx` that were written
/// without a value. Java's tokenizer gives each of them the one interned `""`.
pub fn valueless_attributes(bytes: &[u8], idx: usize) -> Vec<String> {
    scan_start_tag(bytes, idx)
        .attributes
        .into_iter()
        .filter(|a| a.valueless)
        .map(|a| String::from_utf8_lossy(&bytes[a.name]).to_ascii_lowercase())
        .collect()
}

/// The element name and attribute names of the start tag at `idx` as written in
/// the source, case kept, with repeated attribute names dropped like the tokenizer
/// drops them. An XML parser reports these names; html5ever lowercases them.
pub fn source_names(bytes: &[u8], idx: usize) -> (String, Vec<String>) {
    let name_end = bytes[idx + 1..]
        .iter()
        .position(|&b| is_space(b) || b == b'/' || b == b'>')
        .map_or(bytes.len(), |p| idx + 1 + p);
    let element = String::from_utf8_lossy(&bytes[idx + 1..name_end]).into_owned();
    let attributes = scan_start_tag(bytes, idx)
        .attributes
        .into_iter()
        .map(|a| String::from_utf8_lossy(&bytes[a.name]).into_owned())
        .collect();
    (element, attributes)
}

/// Whether the start tag at `idx` has a quote or `=` inside an unquoted value.
/// html5ever's tokenizer takes them without a parse error.
pub fn has_char_in_unquoted_value(bytes: &[u8], idx: usize) -> bool {
    scan_start_tag(bytes, idx)
        .issues
        .iter()
        .any(|issue| matches!(issue, TagIssue::InUnquotedValue { .. }))
}

fn handle_end_tag(
    bytes: &[u8],
    idx: usize,
    line_index: &LineIndex,
    msgs: &mut Vec<VNuMessage>,
) -> usize {
    if idx + 2 >= bytes.len() {
        return 2;
    }

    if bytes[idx + 2] == b'>' {
        msgs.push(VNuMessage::error(
            "Saw “</>”. Probable causes: Unescaped “<” (escape as “&lt;”) or mistyped end tag."
                .to_string(),
            1,
            1,
        ));
        return 3;
    }

    // Java: any character but an ASCII letter starts a bogus comment after it.
    if !bytes[idx + 2].is_ascii_alphabetic() {
        let error = VNuMessage::error("Garbage after “</”.", 1, 1);
        msgs.push(placed(error, line_index, idx + 2));
        return report_bogus_comment(bytes, idx + 3, line_index, msgs) - idx;
    }

    // Java runs the start-tag states on an end tag too, then reports at its `>`.
    let tag = scan_start_tag(bytes, idx + 1);
    if tag
        .issues
        .last()
        .is_some_and(|issue| matches!(issue, TagIssue::Eof { .. }))
    {
        return 2;
    }
    super::tag_report::report_start_tag(bytes, idx + 1, &tag, line_index, msgs);
    let gt = idx + tag.len;
    if tag.self_closing {
        let error = VNuMessage::error("Stray “/” at the end of an end tag.", 1, 1);
        msgs.push(placed(error, line_index, gt));
    }
    if !tag.attributes.is_empty() {
        msgs.push(placed(
            VNuMessage::error("End tag had attributes.", 1, 1),
            line_index,
            gt,
        ));
    }
    tag.len + 1
}

/// Tag states of nu `Tokenizer.stateLoop`, from the tag name to the closing `>`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum TagState {
    TagName,
    BeforeAttributeName,
    AttributeName,
    AfterAttributeName,
    BeforeAttributeValue,
    AttributeValueQuoted(u8),
    AttributeValueUnquoted,
    AfterAttributeValueQuoted,
    SelfClosingStartTag,
}

#[inline]
pub(super) fn is_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0c)
}

/// Scans the start tag at `idx` (`<` followed by a letter) like Java's tokenizer:
/// its length, the attributes it adds, and the errors inside the tag.
fn scan_start_tag(bytes: &[u8], idx: usize) -> ScannedTag {
    use TagState::*;

    let len = bytes.len();
    let mut attributes = Vec::new();
    let mut issues = Vec::new();
    // Byte ranges of the attribute names seen so far, for the duplicate check.
    let mut names: Vec<(usize, usize)> = Vec::new();
    let mut name_start = 0;
    // The completed name not added yet; `None` after a duplicate, which Java drops.
    let mut pending: Option<(usize, usize)> = None;
    let mut state = TagName;
    let mut self_closing = false;
    let mut j = idx + 2;

    // Java's `attributeNameComplete`: a repeated name is reported and dropped.
    let complete_name = |names: &mut Vec<(usize, usize)>,
                         issues: &mut Vec<TagIssue>,
                         start: usize,
                         end: usize|
     -> Option<(usize, usize)> {
        let name = &bytes[start..end];
        if names
            .iter()
            .any(|&(s, e)| bytes[s..e].eq_ignore_ascii_case(name))
        {
            issues.push(TagIssue::DuplicateAttribute { name: start..end });
            None
        } else {
            names.push((start, end));
            Some((start, end))
        }
    };

    // Java's `addAttributeWithoutValue` / `addAttributeWithValue`, at the character
    // that completes the attribute.
    let add = |pending: &mut Option<(usize, usize)>,
               attributes: &mut Vec<AttributeEvent>,
               issues: &[TagIssue],
               valueless: bool,
               offset: usize| {
        if let Some((start, end)) = pending.take() {
            attributes.push(AttributeEvent {
                name: start..end,
                valueless,
                offset,
                reported: issues.len(),
            });
        }
    };

    let error = |offset: usize, text: &'static str| TagIssue::Error { offset, text };

    let tag_len = 'scan: {
        while j < len {
            let c = bytes[j];
            match state {
                TagName => match c {
                    _ if is_space(c) => state = BeforeAttributeName,
                    b'/' => state = SelfClosingStartTag,
                    b'>' => break 'scan j - idx + 1,
                    _ => {}
                },
                BeforeAttributeName => match c {
                    _ if is_space(c) => {}
                    b'/' => state = SelfClosingStartTag,
                    b'>' => break 'scan j - idx + 1,
                    _ => {
                        match c {
                            b'<' => issues.push(error(j, "Saw “<” when expecting an attribute name. Probable cause: Missing “>” immediately before.")),
                            b'=' => issues.push(error(j, "Saw “=” when expecting an attribute name. Probable cause: Attribute name missing.")),
                            b'"' | b'\'' => issues.push(TagIssue::QuoteBeforeName { offset: j }),
                            _ => {}
                        }
                        name_start = j;
                        state = AttributeName;
                    }
                },
                AttributeName => match c {
                    _ if is_space(c) => {
                        pending = complete_name(&mut names, &mut issues, name_start, j);
                        state = AfterAttributeName;
                    }
                    b'/' => {
                        pending = complete_name(&mut names, &mut issues, name_start, j);
                        add(&mut pending, &mut attributes, &issues, true, j);
                        state = SelfClosingStartTag;
                    }
                    b'=' => {
                        pending = complete_name(&mut names, &mut issues, name_start, j);
                        state = BeforeAttributeValue;
                    }
                    b'>' => {
                        pending = complete_name(&mut names, &mut issues, name_start, j);
                        add(&mut pending, &mut attributes, &issues, true, j);
                        break 'scan j - idx + 1;
                    }
                    b'"' | b'\'' | b'<' => issues.push(quote_or_lt_in_attribute_name(c, j)),
                    _ => {}
                },
                AfterAttributeName => match c {
                    _ if is_space(c) => {}
                    b'/' => {
                        add(&mut pending, &mut attributes, &issues, true, j);
                        state = SelfClosingStartTag;
                    }
                    b'=' => state = BeforeAttributeValue,
                    b'>' => {
                        add(&mut pending, &mut attributes, &issues, true, j);
                        break 'scan j - idx + 1;
                    }
                    _ => {
                        add(&mut pending, &mut attributes, &issues, true, j);
                        if matches!(c, b'"' | b'\'' | b'<') {
                            issues.push(quote_or_lt_in_attribute_name(c, j));
                        }
                        name_start = j;
                        state = AttributeName;
                    }
                },
                BeforeAttributeValue => match c {
                    _ if is_space(c) => {}
                    b'"' | b'\'' => state = AttributeValueQuoted(c),
                    b'>' => {
                        issues.push(error(j, "Attribute value missing."));
                        add(&mut pending, &mut attributes, &issues, true, j);
                        break 'scan j - idx + 1;
                    }
                    _ => {
                        match c {
                            b'=' => issues.push(error(j, "“=” at the start of an unquoted attribute value. Probable cause: Stray duplicate equals sign.")),
                            b'<' => issues.push(error(j, "“<” at the start of an unquoted attribute value. Probable cause: Missing “>” immediately before.")),
                            b'`' => issues.push(error(j, "“`” at the start of an unquoted attribute value. Probable cause: Using the wrong character as a quote.")),
                            b'&' => issues.push(TagIssue::CharRef { offset: j }),
                            _ => {}
                        }
                        state = AttributeValueUnquoted;
                    }
                },
                AttributeValueQuoted(quote) => {
                    if c == quote {
                        add(&mut pending, &mut attributes, &issues, false, j);
                        state = AfterAttributeValueQuoted;
                    } else if c == b'&' {
                        issues.push(TagIssue::CharRef { offset: j });
                    }
                }
                AttributeValueUnquoted => match c {
                    _ if is_space(c) => {
                        add(&mut pending, &mut attributes, &issues, false, j);
                        state = BeforeAttributeName;
                    }
                    b'>' => {
                        add(&mut pending, &mut attributes, &issues, false, j);
                        break 'scan j - idx + 1;
                    }
                    b'&' => issues.push(TagIssue::CharRef { offset: j }),
                    b'<' => issues.push(error(j, "“<” in an unquoted attribute value. Probable cause: Missing “>” immediately before.")),
                    b'`' => issues.push(error(j, "“`” in an unquoted attribute value. Probable cause: Using the wrong character as a quote.")),
                    b'"' | b'\'' | b'=' => issues.push(TagIssue::InUnquotedValue { offset: j }),
                    _ => {}
                },
                AfterAttributeValueQuoted => match c {
                    _ if is_space(c) => state = BeforeAttributeName,
                    b'/' => state = SelfClosingStartTag,
                    b'>' => break 'scan j - idx + 1,
                    _ => {
                        issues.push(error(j, "No space between attributes."));
                        state = BeforeAttributeName;
                        continue;
                    }
                },
                SelfClosingStartTag => match c {
                    b'>' => {
                        self_closing = true;
                        break 'scan j - idx + 1;
                    }
                    _ => {
                        issues.push(error(j, "A slash was not immediately followed by “>”."));
                        state = BeforeAttributeName;
                        continue;
                    }
                },
            }
            j += 1;
        }

        let eof = match state {
            TagName => "End of file seen when looking for tag name. Ignoring tag.",
            AttributeName => "End of file occurred in an attribute name. Ignoring tag.",
            AttributeValueQuoted(_) | AttributeValueUnquoted => {
                "End of file reached when inside an attribute value. Ignoring tag."
            }
            _ => "Saw end of file without the previous tag ending with “>”. Ignoring tag.",
        };
        issues.push(TagIssue::Eof { text: eof });
        len - idx
    };

    ScannedTag {
        len: tag_len,
        attributes,
        issues,
        self_closing,
    }
}

fn quote_or_lt_in_attribute_name(c: u8, offset: usize) -> TagIssue {
    if c == b'<' {
        TagIssue::Error {
            offset,
            text: "“<” in attribute name. Probable cause: “>” missing immediately before.",
        }
    } else {
        TagIssue::QuoteInName { offset }
    }
}

const CONSECUTIVE_HYPHENS: &str =
    "The document is not mappable to XML 1.0 due to two consecutive hyphens in a comment.";
const TRAILING_HYPHEN: &str =
    "The document is not mappable to XML 1.0 due to a trailing hyphen in a comment.";

/// Reports the hyphen warnings of the bogus comment whose body starts at `body`
/// and returns the offset just past it.
fn report_bogus_comment(
    bytes: &[u8],
    body: usize,
    line_index: &LineIndex,
    msgs: &mut Vec<VNuMessage>,
) -> usize {
    let comment = scan_bogus_comment(bytes, body);
    for (offset, text) in comment.hyphens {
        msgs.push(placed(VNuMessage::warning(text, 1, 1), line_index, offset));
    }
    comment.end
}

/// A bogus comment: where it ends and Java's hyphen warnings in it.
struct BogusComment {
    /// Offset just past the closing `>`, or the input length.
    end: usize,
    /// Offset of the character each warning is reported at, and its text.
    hyphens: Vec<(usize, &'static str)>,
}

/// Java's `BOGUS_COMMENT` and `BOGUS_COMMENT_HYPHEN` states from the body
/// starting at `start` up to the first `>`. After a `-`, another `-` warns
/// every time and `>` or the end of the input warns of a trailing hyphen.
fn scan_bogus_comment(bytes: &[u8], start: usize) -> BogusComment {
    let mut hyphens = Vec::new();
    let mut after_hyphen = false;
    for (i, &b) in bytes.iter().enumerate().skip(start) {
        match b {
            b'>' => {
                if after_hyphen {
                    hyphens.push((i, TRAILING_HYPHEN));
                }
                return BogusComment {
                    end: i + 1,
                    hyphens,
                };
            }
            b'-' if after_hyphen => hyphens.push((i, CONSECUTIVE_HYPHENS)),
            _ => after_hyphen = b == b'-',
        }
    }
    // Java reports the end of the input at the last character.
    if after_hyphen {
        hyphens.push((bytes.len() - 1, TRAILING_HYPHEN));
    }
    BogusComment {
        end: bytes.len(),
        hyphens,
    }
}
