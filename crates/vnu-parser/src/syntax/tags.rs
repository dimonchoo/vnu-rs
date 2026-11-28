use crate::context::LineIndex;
use vnu_core::VNuMessage;

pub fn handle_tag_open(
    bytes: &[u8],
    idx: usize,
    src: &str,
    line_index: &LineIndex,
    msgs: &mut Vec<VNuMessage>,
) -> usize {
    if idx + 1 >= bytes.len() {
        return 1;
    }

    let next = bytes[idx + 1];

    if next == b'?' {
        if !src.trim_start().starts_with("<?xml")
            && memchr::memmem::find(src.as_bytes(), b"http://www.w3.org/1999/xhtml").is_none()
        {
            msgs.push(VNuMessage::error(
                "Saw “<?”. Probable cause: Attempt to use an XML processing instruction in HTML. (XML processing instructions are not supported in HTML.)".to_string(),
                1,
                1,
            ));
        }
        return 2;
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
        return handle_end_tag(bytes, idx, msgs);
    }

    // "a < b" is text, not a tag. Scanning until the next ">" invents quote errors.
    if next.is_ascii_whitespace() {
        return 1;
    }
    if next == b'!' {
        // Comments, doctypes and CDATA sections are handled before this point.
        msgs.push(VNuMessage::error("Bogus comment.", 1, 1));
        return skip_markup_declaration(bytes, idx);
    }
    if !next.is_ascii_alphabetic() {
        msgs.push(VNuMessage::error(
            format!("Bad character “{}” after “<”. Probable cause: Unescaped “<”. Try escaping it as “&lt;”.", next as char),
            1,
            1,
        ));
        return 2;
    }

    scan_start_tag(bytes, idx, src, line_index, msgs)
}

fn handle_end_tag(bytes: &[u8], idx: usize, msgs: &mut Vec<VNuMessage>) -> usize {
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

    if bytes[idx + 2] == b' ' || bytes[idx + 2] == b'\t' || bytes[idx + 2] == b'\n' {
        msgs.push(VNuMessage::error("Garbage after “</”.".to_string(), 1, 1));
    }

    let end_tag_close = bytes[idx + 2..].iter().position(|&b| b == b'>');
    if let Some(pos) = end_tag_close {
        let tag_slice = &bytes[idx + 2..idx + 2 + pos];
        if tag_slice.ends_with(b"/") {
            msgs.push(VNuMessage::error(
                "Stray “/” at the end of an end tag.".to_string(),
                1,
                1,
            ));
        }
        let tag_str = String::from_utf8_lossy(tag_slice);
        if tag_str.split_whitespace().count() > 1 {
            msgs.push(VNuMessage::error(
                "End tag had attributes.".to_string(),
                1,
                1,
            ));
        }
        2 + pos + 1
    } else {
        2
    }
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
fn is_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0c)
}

/// Scans the start tag at `idx` (`<` followed by a letter) like Java's tokenizer and
/// returns its length. Reports the attribute errors, duplicate attributes and the
/// end-of-file errors inside the tag.
fn scan_start_tag(
    bytes: &[u8],
    idx: usize,
    src: &str,
    line_index: &LineIndex,
    msgs: &mut Vec<VNuMessage>,
) -> usize {
    use TagState::*;

    let len = bytes.len();
    // Byte ranges of the attribute names seen so far, for the duplicate check.
    let mut names: Vec<(usize, usize)> = Vec::new();
    let mut name_start = 0;
    let mut state = TagName;
    let mut j = idx + 2;

    // Java's `attributeNameComplete`: a repeated name is reported and dropped.
    let complete_name =
        |names: &mut Vec<(usize, usize)>, msgs: &mut Vec<VNuMessage>, start: usize, end: usize| {
            let name = &bytes[start..end];
            if names
                .iter()
                .any(|&(s, e)| bytes[s..e].eq_ignore_ascii_case(name))
            {
                // Java reports it where the name ends, with no first position.
                let loc = line_index.location(end);
                let mut msg = VNuMessage::error(
                    format!(
                        "Duplicate attribute “{}”.",
                        String::from_utf8_lossy(name).to_ascii_lowercase()
                    ),
                    loc.line,
                    loc.col,
                );
                msg.first_line = None;
                msg.first_column = None;
                msgs.push(msg);
            } else {
                names.push((start, end));
            }
        };

    while j < len {
        let c = bytes[j];
        match state {
            TagName => match c {
                _ if is_space(c) => state = BeforeAttributeName,
                b'/' => state = SelfClosingStartTag,
                b'>' => return j - idx + 1,
                _ => {}
            },
            BeforeAttributeName => match c {
                _ if is_space(c) => {}
                b'/' => state = SelfClosingStartTag,
                b'>' => return j - idx + 1,
                _ => {
                    match c {
                        b'<' => msgs.push(VNuMessage::error("Saw “<” when expecting an attribute name. Probable cause: Missing “>” immediately before.", 1, 1)),
                        b'=' => msgs.push(VNuMessage::error("Saw “=” when expecting an attribute name. Probable cause: Attribute name missing.", 1, 1)),
                        b'"' | b'\'' => msgs.push(VNuMessage::error(format!("Saw “{}” when expecting an attribute name. Probable cause: “=” missing immediately before.", c as char), 1, 1)),
                        _ => {}
                    }
                    name_start = j;
                    state = AttributeName;
                }
            },
            AttributeName => match c {
                _ if is_space(c) => {
                    complete_name(&mut names, msgs, name_start, j);
                    state = AfterAttributeName;
                }
                b'/' => {
                    complete_name(&mut names, msgs, name_start, j);
                    state = SelfClosingStartTag;
                }
                b'=' => {
                    complete_name(&mut names, msgs, name_start, j);
                    state = BeforeAttributeValue;
                }
                b'>' => {
                    complete_name(&mut names, msgs, name_start, j);
                    return j - idx + 1;
                }
                b'"' | b'\'' | b'<' => quote_or_lt_in_attribute_name(c, msgs),
                _ => {}
            },
            AfterAttributeName => match c {
                _ if is_space(c) => {}
                b'/' => state = SelfClosingStartTag,
                b'=' => state = BeforeAttributeValue,
                b'>' => return j - idx + 1,
                _ => {
                    if matches!(c, b'"' | b'\'' | b'<') {
                        quote_or_lt_in_attribute_name(c, msgs);
                    }
                    name_start = j;
                    state = AttributeName;
                }
            },
            BeforeAttributeValue => match c {
                _ if is_space(c) => {}
                b'"' | b'\'' => state = AttributeValueQuoted(c),
                b'>' => {
                    msgs.push(VNuMessage::error("Attribute value missing.", 1, 1));
                    return j - idx + 1;
                }
                _ => {
                    match c {
                        b'=' => msgs.push(VNuMessage::error("“=” at the start of an unquoted attribute value. Probable cause: Stray duplicate equals sign.", 1, 1)),
                        b'<' => msgs.push(VNuMessage::error("“<” at the start of an unquoted attribute value. Probable cause: Missing “>” immediately before.", 1, 1)),
                        b'`' => msgs.push(VNuMessage::error("“`” at the start of an unquoted attribute value. Probable cause: Using the wrong character as a quote.", 1, 1)),
                        b'&' => {
                            super::charrefs::handle_charref(bytes, j, src, msgs);
                        }
                        _ => {}
                    }
                    state = AttributeValueUnquoted;
                }
            },
            AttributeValueQuoted(quote) => {
                if c == quote {
                    state = AfterAttributeValueQuoted;
                } else if c == b'&' {
                    super::charrefs::handle_charref(bytes, j, src, msgs);
                }
            }
            AttributeValueUnquoted => match c {
                _ if is_space(c) => state = BeforeAttributeName,
                b'>' => return j - idx + 1,
                b'&' => {
                    super::charrefs::handle_charref(bytes, j, src, msgs);
                }
                b'<' => msgs.push(VNuMessage::error("“<” in an unquoted attribute value. Probable cause: Missing “>” immediately before.", 1, 1)),
                b'`' => msgs.push(VNuMessage::error("“`” in an unquoted attribute value. Probable cause: Using the wrong character as a quote.", 1, 1)),
                b'"' | b'\'' | b'=' => msgs.push(VNuMessage::error(format!("“{}” in an unquoted attribute value. Probable causes: Attributes running together or a URL query string in an unquoted attribute value.", c as char), 1, 1)),
                _ => {}
            },
            AfterAttributeValueQuoted => match c {
                _ if is_space(c) => state = BeforeAttributeName,
                b'/' => state = SelfClosingStartTag,
                b'>' => return j - idx + 1,
                _ => {
                    msgs.push(VNuMessage::error("No space between attributes.", 1, 1));
                    state = BeforeAttributeName;
                    continue;
                }
            },
            SelfClosingStartTag => match c {
                b'>' => return j - idx + 1,
                _ => {
                    msgs.push(VNuMessage::error(
                        "A slash was not immediately followed by “>”.",
                        1,
                        1,
                    ));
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
    msgs.push(VNuMessage::error(eof, 1, 1));
    len - idx
}

fn quote_or_lt_in_attribute_name(c: u8, msgs: &mut Vec<VNuMessage>) {
    if c == b'<' {
        msgs.push(VNuMessage::error(
            "“<” in attribute name. Probable cause: “>” missing immediately before.",
            1,
            1,
        ));
    } else {
        msgs.push(VNuMessage::error(
            format!(
                "Quote “{}” in attribute name. Probable cause: Matching quote missing somewhere earlier.",
                c as char
            ),
            1,
            1,
        ));
    }
}

/// `<!` that is not a comment, doctype or CDATA section: a bogus comment up to `>`.
fn skip_markup_declaration(bytes: &[u8], idx: usize) -> usize {
    bytes[idx..]
        .iter()
        .position(|&b| b == b'>')
        .map_or(bytes.len() - idx, |p| p + 1)
}
