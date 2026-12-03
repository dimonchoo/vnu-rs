use crate::context::ElementContext;
use crate::schema::relaxng::datatypes::Html5Datatype;
use crate::schema::relaxng::datatypes::csp::ContentSecurityPolicy;
use vnu_core::VNuMessage;

pub fn validate_meta_refresh(tag: &ElementContext, content: &str, msgs: &mut Vec<VNuMessage>) {
    if !is_valid_refresh(content) {
        msgs.push(VNuMessage::error(
            format!(
                "Bad value “{}” for attribute “content” on element “meta”.",
                content
            ),
            tag.line,
            tag.col,
        ));
    }
}

fn is_valid_refresh(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }

    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }

    if i == 0 {
        return false;
    }

    if i == bytes.len() {
        return true;
    }

    if bytes[i] != b';' {
        return false;
    }
    i += 1;

    // Must be followed by space
    if i >= bytes.len() || !bytes[i].is_ascii_whitespace() {
        return false;
    }
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }

    // Must have URL= or url=
    let remaining = &s[i..];
    let lower = remaining.to_ascii_lowercase();
    if !lower.starts_with("url=") {
        return false;
    }

    let url_part = &remaining[4..];
    if url_part.is_empty() || url_part.starts_with('"') || url_part.starts_with('\'') {
        return false;
    }
    if url_part.ends_with(' ')
        || url_part.ends_with('\t')
        || url_part.ends_with('\n')
        || url_part.ends_with('\r')
    {
        return false;
    }

    true
}

/// The XHTML path, where the schema does not run: the `ContentSecurityPolicy`
/// datatype decides, and only its errors are reported.
pub fn validate_meta_csp(tag: &ElementContext, content: &str, msgs: &mut Vec<VNuMessage>) {
    if content.is_empty() {
        return;
    }

    let is_error = ContentSecurityPolicy
        .check(content)
        .is_err_and(|e| !e.warning);
    if is_error {
        msgs.push(VNuMessage::error(
            format!(
                "Bad value “{}” for attribute “content” on element “meta”.",
                content
            ),
            tag.line,
            tag.col,
        ));
    }
}
