//! `org.htmlunit.csp.Utils`.

use crate::patterns::is_csp_whitespace;

/// `Utils.splitOnAsciiWhitespace`.
pub(crate) fn split_on_ascii_whitespace(input: &str) -> Vec<&str> {
    input
        .split(is_csp_whitespace)
        .filter(|value| !value.is_empty())
        .collect()
}

/// `Utils.strictlySplit`.
pub(crate) fn strictly_split(s: &str, delim: char) -> Vec<&str> {
    s.split(delim).collect()
}

/// `Utils.decodeString`: `URLDecoder.decode(s, "UTF-8")`. `+` becomes a space
/// and each run of `%XX` escapes is decoded as UTF-8, malformed bytes becoming
/// U+FFFD. Only paths matched by the `pchar` grammar reach this, and that
/// grammar admits `%` only before two hex digits, so the escapes `URLDecoder`
/// rejects cannot occur; a `%` without them is kept as written.
pub(crate) fn decode_string(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut pending: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if let Some(byte) = escaped_byte(bytes, i) {
            pending.push(byte);
            i += 3;
            continue;
        }
        if !pending.is_empty() {
            out.push_str(&String::from_utf8_lossy(&pending));
            pending.clear();
        }
        let Some(c) = s[i..].chars().next() else {
            break;
        };
        out.push(if c == '+' { ' ' } else { c });
        i += c.len_utf8();
    }
    out.push_str(&String::from_utf8_lossy(&pending));
    out
}

/// The byte of a `%XX` escape starting at `i`.
fn escaped_byte(bytes: &[u8], i: usize) -> Option<u8> {
    if bytes.get(i) != Some(&b'%') {
        return None;
    }
    let hex = bytes.get(i + 1..i + 3)?;
    let hex = std::str::from_utf8(hex).ok()?;
    u8::from_str_radix(hex, 16).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits() {
        assert_eq!(split_on_ascii_whitespace("  a \tb\n"), vec!["a", "b"]);
        assert_eq!(strictly_split("/a//b/", '/'), vec!["", "a", "", "b", ""]);
    }

    #[test]
    fn decodes_like_url_decoder() {
        assert_eq!(decode_string("a+b%20c"), "a b c");
        assert_eq!(decode_string("%C3%A9x"), "\u{e9}x");
        assert_eq!(decode_string("%FFx"), "\u{fffd}x");
    }
}
