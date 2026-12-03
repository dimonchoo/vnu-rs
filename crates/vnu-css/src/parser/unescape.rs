//! `org.w3c.css.util.UnescapeFilterReader`, which `StyleSheetParser` puts
//! in front of the parser for a `style` element: line ends become `\n`,
//! `NUL` becomes U+FFFD, and an escape of an ASCII letter (`\63` or `\g`)
//! becomes the letter itself.

fn is_ws(c: char) -> bool {
    matches!(c, '\n' | '\t' | ' ' | '\r' | '\u{c}')
}

fn letter(val: u32) -> Option<char> {
    match val {
        65..=90 | 97..=122 => char::from_u32(val),
        _ => None,
    }
}

/// The number of characters of the white space at `i` (a CRLF pair is one).
fn ws_len(s: &[char], i: usize) -> usize {
    if s[i] == '\r' && s.get(i + 1) == Some(&'\n') {
        2
    } else {
        1
    }
}

/// Filter the whole text (the 4096-character buffer boundaries of the
/// Java reader are ignored).
pub(super) fn unescape(text: &str) -> String {
    let s: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        match c {
            '\r' => {
                out.push('\n');
                i += ws_len(&s, i);
                continue;
            }
            '\u{c}' => {
                out.push('\n');
                i += 1;
                continue;
            }
            '\0' => {
                out.push('\u{fffd}');
                i += 1;
                continue;
            }
            '\\' => {}
            _ => {
                out.push(c);
                i += 1;
                continue;
            }
        }
        // An escape.
        let mut val: u32 = 0;
        let mut k = 1;
        let mut next = None;
        while k <= 6 {
            let Some(&d) = s.get(i + k) else {
                // End of input in the middle of the escape.
                next = Some(match letter(val) {
                    Some(l) => {
                        out.push(l);
                        s.len()
                    }
                    None => {
                        out.push('\\');
                        i + 1
                    }
                });
                break;
            };
            if let Some(h) = d.to_digit(16) {
                val = val * 16 + h;
                k += 1;
                continue;
            }
            next = Some(if is_ws(d) {
                match letter(val) {
                    Some(l) => {
                        out.push(l);
                        i + k + ws_len(&s, i + k)
                    }
                    None => {
                        out.push('\\');
                        i + 1
                    }
                }
            } else if k == 1 && d.is_ascii_alphabetic() {
                out.push(d);
                i + 2
            } else {
                match letter(val) {
                    Some(l) => {
                        out.push(l);
                        i + k
                    }
                    None => {
                        out.push('\\');
                        i + 1
                    }
                }
            });
            break;
        }
        i = match next {
            Some(n) => n,
            // Six hex digits.
            None => match letter(val) {
                Some(l) => {
                    out.push(l);
                    let j = i + 7;
                    if j < s.len() && is_ws(s[j]) {
                        j + ws_len(&s, j)
                    } else {
                        j
                    }
                }
                None => {
                    out.push('\\');
                    i + 1
                }
            },
        };
    }
    out
}

#[cfg(test)]
mod tests {
    use super::unescape;

    #[test]
    fn unescapes_letters() {
        assert_eq!(unescape("a{\\63olor:red}"), "a{color:red}");
        assert_eq!(unescape("c\\olor"), "color");
        assert_eq!(unescape("\\63 x"), "cx");
        assert_eq!(unescape("\\000063x"), "cx");
        assert_eq!(unescape("\\000063 x"), "cx");
        assert_eq!(unescape("\\31 x"), "\\31 x");
        assert_eq!(unescape("a\r\nb\rc\u{c}d\0"), "a\nb\nc\nd\u{fffd}");
        assert_eq!(unescape("\\63"), "c");
        assert_eq!(unescape("\\"), "\\");
    }
}
