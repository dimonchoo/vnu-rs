//! `org.w3c.css.util.StringUtils`: unescaping of identifiers and strings.
//!
//! Indexes count `char`s, where Java counts UTF-16 units; the result is the
//! same because escapes only consume ASCII.

use crate::util::{ApplContext, InvalidParam};

const HEXDIGITS: &[u8; 16] = b"0123456789abcdef";

/// `String.trim()`: strips every char `<= ' '` from both ends.
pub fn java_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c <= ' ')
}

/// `convertStringIndex(s, start, len, escapeFirst, ac)`. CSS3 only, so an
/// escape takes at most 6 hex digits.
pub fn convert_string_index(
    s: &str,
    start: usize,
    len: usize,
    mut escape_first: bool,
    _ac: &ApplContext,
) -> Result<String, InvalidParam> {
    if start == 0 && !s.contains('\\') && len == s.chars().count() {
        return Ok(s.to_string());
    }
    let chars: Vec<char> = s.chars().collect();
    let max_count = 6;
    let mut got_white_space = false;
    let mut buf = String::with_capacity(len);
    let mut index = start;
    while index < len {
        let mut c = chars[index];
        if c != '\\' {
            buf.push(c);
            escape_first = false;
            index += 1;
            continue;
        }
        index += 1;
        if index >= len {
            return Err(InvalidParam::new("unrecognize", &[s]));
        }
        c = chars[index];
        match c {
            '0'..='9' | 'a'..='f' | 'A'..='F' => {
                let mut num_value = c.to_digit(16).unwrap();
                // Java's `count++ < maxCount` also counts the digit that
                // overflows, so a 7th hex digit makes `count` 7.
                let mut count = 1;
                while index + 1 < len {
                    c = chars[index + 1];
                    let t = c.to_digit(16);
                    if let Some(t) = t {
                        let ok = count < max_count;
                        count += 1;
                        if ok {
                            num_value = (num_value << 4) | t;
                            index += 1;
                            continue;
                        }
                    }
                    if matches!(c, ' ' | '\t' | '\n' | '\u{c}') {
                        index += 1;
                        got_white_space = true;
                    } else if c == '\r' {
                        index += 1;
                        got_white_space = true;
                        if index + 1 < len && chars[index + 1] == '\n' {
                            index += 1;
                        }
                    }
                    break;
                }
                if !escape_first && num_value < 255 && num_value > 31 {
                    let plain = (num_value > 96 && num_value < 123)
                        || (num_value > 64 && num_value < 91)
                        || (num_value > 47 && num_value < 58)
                        || num_value == 95
                        || num_value == 45;
                    if !plain {
                        buf.push('\\');
                    }
                    buf.push(char::from_u32(num_value).unwrap());
                } else {
                    let mut t = if got_white_space { max_count } else { count };
                    let mut b = vec![b'0'; t];
                    while t > 0 {
                        t -= 1;
                        b[t] = HEXDIGITS[(num_value & 0xF) as usize];
                        num_value >>= 4;
                    }
                    buf.push('\\');
                    buf.push_str(std::str::from_utf8(&b).unwrap());
                }
            }
            '\n' | '\u{c}' => {}
            '\r' => {
                if index + 1 < len && chars[index + 1] == '\n' {
                    index += 1;
                }
            }
            '-' | '_' | 'g'..='z' | 'G'..='Z' => buf.push(c),
            _ => {
                buf.push('\\');
                buf.push(c);
            }
        }
        escape_first = false;
        index += 1;
    }
    Ok(buf)
}

/// `convertIdent(s, ac)`.
pub fn convert_ident(s: &str, ac: &ApplContext) -> Result<String, InvalidParam> {
    convert_string_index(s, 0, s.chars().count(), false, ac)
}

/// `convertClassIdent(s, ac)`: a leading escape stays escaped.
pub fn convert_class_ident(s: &str, ac: &ApplContext) -> Result<String, InvalidParam> {
    convert_string_index(s, 0, s.chars().count(), true, ac)
}

/// `convertString(s, ac)`.
pub fn convert_string(s: &str, ac: &ApplContext) -> Result<String, InvalidParam> {
    convert_string_index(s, 0, s.chars().count(), false, ac)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unescapes() {
        let ac = ApplContext::default();
        assert_eq!(convert_ident("abc", &ac).unwrap(), "abc");
        assert_eq!(convert_ident("\\61 b", &ac).unwrap(), "ab");
        assert_eq!(convert_ident("\\2e", &ac).unwrap(), "\\.");
        assert_eq!(convert_ident("\\31 0", &ac).unwrap(), "10");
        assert_eq!(convert_class_ident("\\31 0", &ac).unwrap(), "\\0000310");
        assert_eq!(convert_ident("\\9", &ac).unwrap(), "\\9");
        assert_eq!(convert_ident("\\1234567", &ac).unwrap(), "\\01234567");
        assert_eq!(convert_ident("a\\g", &ac).unwrap(), "ag");
        assert_eq!(convert_ident("a\\!", &ac).unwrap(), "a\\!");
        assert_eq!(
            convert_ident("a\\", &ac).unwrap_err().error_type,
            "unrecognize"
        );
        assert_eq!(java_trim(" \t x \n"), "x");
    }
}
