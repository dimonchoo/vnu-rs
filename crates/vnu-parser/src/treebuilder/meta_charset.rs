//! `TreeBuilder.checkMetaCharset` and `extractCharsetFromContent`, with the part of
//! `Driver.internalEncodingDeclaration` that reports errors without knowing the
//! document's actual encoding (non-ASCII-superset UTF-16 labels, unknown labels).
//! The disagreement with the actual encoding is still a hand-written rule.

use super::{TreeBuilder, attr, equals_ci};
use crate::schema::relaxng::datatypes::is_encoding_label;

impl TreeBuilder {
    pub(super) fn check_meta_charset(&mut self, attrs: &[(String, String)]) {
        let label = match attr(attrs, "charset") {
            Some(charset) => charset.to_string(),
            None => {
                if !equals_ci("content-type", attr(attrs, "http-equiv")) {
                    return;
                }
                match attr(attrs, "content").and_then(extract_charset_from_content) {
                    Some(label) => label.to_string(),
                    None => return,
                }
            }
        };
        let label = label.to_ascii_lowercase();
        if matches!(label.as_str(), "utf-16" | "utf-16be" | "utf-16le") {
            self.err(format!(
                "Internal encoding declaration specified “{label}” which is not an ASCII superset. Continuing as if the encoding had been “utf-8”."
            ));
        } else if !is_encoding_label(&label) {
            self.err(format!(
                "Internal encoding declaration named an unsupported chararacter encoding “{label}”."
            ));
        }
    }
}

/// `TreeBuilder.extractCharsetFromContent`.
fn extract_charset_from_content(content: &str) -> Option<&str> {
    let bytes = content.as_bytes();
    let ws = |b: u8| matches!(b, b'\t' | b'\n' | 0x0c | b'\r' | b' ');
    let mut i = 0;
    // Find "charset" (ASCII case-insensitively). Like Java's state machine, a
    // mismatch goes back to the initial state without looking at that byte again.
    let mut matched = 0;
    while matched < 7 {
        let b = *bytes.get(i)?;
        i += 1;
        if b.eq_ignore_ascii_case(&b"charset"[matched]) {
            matched += 1;
        } else {
            matched = 0;
        }
    }
    while ws(*bytes.get(i)?) {
        i += 1;
    }
    if bytes[i] != b'=' {
        return None;
    }
    i += 1;
    while ws(*bytes.get(i)?) {
        i += 1;
    }
    match bytes[i] {
        q @ (b'\'' | b'"') => {
            let rest = &content[i + 1..];
            rest.find(q as char).map(|end| &rest[..end])
        }
        _ => {
            let rest = &content[i..];
            let end = rest
                .bytes()
                .position(|b| ws(b) || b == b';')
                .unwrap_or(rest.len());
            Some(&rest[..end])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::extract_charset_from_content as extract;

    #[test]
    fn extracts_charset() {
        assert_eq!(extract("text/html; charset=utf-8"), Some("utf-8"));
        assert_eq!(extract("text/html; CHARSET = 'x y'"), Some("x y"));
        assert_eq!(extract("text/html; ccharset=a;b"), None);
        assert_eq!(extract("text/html; xcharset=a;b"), Some("a"));
        assert_eq!(extract("text/html; charset"), None);
        assert_eq!(extract("text/html; charset=\"open"), None);
    }
}
