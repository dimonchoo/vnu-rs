//! `com.cybozu.labs.langdetect.util.NGram`, on UTF-16 code units like Java `char`.

use crate::tables::{DMARK_CLASS, LATIN1_EXCLUDED, NORMALIZED_VI_CHARS, TO_NORMALIZE_VI_CHARS};

pub(crate) const N_GRAM: usize = 3;
const SPACE: u16 = b' ' as u16;

/// Chars that Rust's newer Unicode tables call uppercase but Java 21
/// (Unicode 15.0) `Character.isUpperCase` does not.
const NOT_UPPERCASE_IN_JAVA: &[u16] = &[
    0x1C89, 0xA7CB, 0xA7CC, 0xA7CE, 0xA7D2, 0xA7D4, 0xA7DA, 0xA7DC,
];

static CJK_MAP: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/cjk.bin"));
const CJK_FIRST: u16 = 0x4E00;
const CJK_LAST: u16 = 0x9FFF;

pub(crate) struct NGram {
    grams: Vec<u16>,
    capital_word: bool,
}

impl NGram {
    pub(crate) fn new() -> Self {
        NGram {
            grams: vec![SPACE],
            capital_word: false,
        }
    }

    pub(crate) fn add_char(&mut self, ch: u16) {
        let ch = normalize(ch);
        let last = self.grams.last().copied().unwrap_or(SPACE);
        if last == SPACE {
            self.grams.clear();
            self.grams.push(SPACE);
            self.capital_word = false;
            if ch == SPACE {
                return;
            }
        } else if self.grams.len() >= N_GRAM {
            self.grams.remove(0);
        }
        self.grams.push(ch);
        if is_upper_case(ch) {
            if is_upper_case(last) {
                self.capital_word = true;
            }
        } else {
            self.capital_word = false;
        }
    }

    /// The last `n` units, or `None` inside an all-capitals word.
    pub(crate) fn get(&self, n: usize) -> Option<&[u16]> {
        if self.capital_word {
            return None;
        }
        let len = self.grams.len();
        if !(1..=N_GRAM).contains(&n) || len < n {
            return None;
        }
        if n == 1 && self.grams[len - 1] == SPACE {
            return None;
        }
        Some(&self.grams[len - n..])
    }
}

/// Java `Character.isUpperCase(char)`.
fn is_upper_case(ch: u16) -> bool {
    char::from_u32(u32::from(ch)).is_some_and(char::is_uppercase)
        && !NOT_UPPERCASE_IN_JAVA.contains(&ch)
}

/// `NGram.normalize`, by Java `Character.UnicodeBlock`.
pub(crate) fn normalize(ch: u16) -> u16 {
    match ch {
        // BASIC_LATIN
        0x0000..=0x007F => {
            if (ch as u8).is_ascii_alphabetic() {
                ch
            } else {
                SPACE
            }
        }
        // LATIN_1_SUPPLEMENT
        0x0080..=0x00FF if LATIN1_EXCLUDED.contains(&ch) => SPACE,
        // LATIN_EXTENDED_B, Romanian comma below => cedilla
        0x0219 => 0x015F,
        0x021B => 0x0163,
        // GENERAL_PUNCTUATION
        0x2000..=0x206F => SPACE,
        // ARABIC, Farsi yeh => Arabic yeh
        0x06CC => 0x064A,
        // LATIN_EXTENDED_ADDITIONAL
        0x1EA0..=0x1EFF => 0x1EC3,
        // HIRAGANA
        0x3040..=0x309F => 0x3042,
        // KATAKANA
        0x30A0..=0x30FF => 0x30A2,
        // BOPOMOFO and BOPOMOFO_EXTENDED
        0x3100..=0x312F | 0x31A0..=0x31BF => 0x3105,
        // CJK_UNIFIED_IDEOGRAPHS
        CJK_FIRST..=CJK_LAST => cjk_representative(ch).unwrap_or(ch),
        // HANGUL_SYLLABLES
        0xAC00..=0xD7AF => 0xAC00,
        _ => ch,
    }
}

fn cjk_representative(ch: u16) -> Option<u16> {
    let at = usize::from(ch - CJK_FIRST) * 2;
    let bytes = CJK_MAP.get(at..at + 2)?;
    let representative = u16::from_le_bytes([bytes[0], bytes[1]]);
    (representative != 0).then_some(representative)
}

/// `NGram.normalize_vi`: a Vietnamese letter followed by a combining mark becomes
/// the precomposed letter. Pairs are matched left to right without overlap.
pub(crate) fn normalize_vi(text: &[u16]) -> Vec<u16> {
    let mut out = Vec::with_capacity(text.len());
    let mut i = 0;
    while i < text.len() {
        let pair = text.get(i + 1).and_then(|&mark| {
            let alphabet = TO_NORMALIZE_VI_CHARS.iter().position(|&c| c == text[i])?;
            let dmark = DMARK_CLASS.iter().position(|&c| c == mark)?;
            NORMALIZED_VI_CHARS[dmark].get(alphabet).copied()
        });
        match pair {
            Some(precomposed) => {
                out.push(precomposed);
                i += 2;
            }
            None => {
                out.push(text[i]);
                i += 1;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn units(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    #[test]
    fn normalizes_like_java() {
        assert_eq!(normalize(u16::from(b'1')), SPACE);
        assert_eq!(normalize(u16::from(b'a')), u16::from(b'a'));
        assert_eq!(normalize(0x00A0), SPACE);
        assert_eq!(normalize(0x00E9), 0x00E9);
        assert_eq!(normalize(0x0219), 0x015F);
        assert_eq!(normalize(0x3044), 0x3042);
        assert_eq!(normalize(0xD55C), 0xAC00);
        assert_eq!(normalize(0x1E00), 0x1E00);
        assert_eq!(normalize(0x1EA1), 0x1EC3);
    }

    #[test]
    fn skips_all_capital_words() {
        let mut ngram = NGram::new();
        for &c in &units("AB") {
            ngram.add_char(c);
        }
        assert_eq!(ngram.get(1), None);
        ngram.add_char(u16::from(b'c'));
        assert_eq!(ngram.get(2), Some(units("Bc").as_slice()));
        assert_eq!(ngram.get(3), Some(units("ABc").as_slice()));
    }

    #[test]
    fn starts_words_after_a_space() {
        let mut ngram = NGram::new();
        ngram.add_char(u16::from(b'a'));
        assert_eq!(ngram.get(1), Some(units("a").as_slice()));
        assert_eq!(ngram.get(2), Some(units(" a").as_slice()));
        assert_eq!(ngram.get(3), None);
        ngram.add_char(u16::from(b' '));
        assert_eq!(ngram.get(1), None);
        assert_eq!(ngram.get(3), Some(units(" a ").as_slice()));
    }

    #[test]
    fn composes_vietnamese_marks() {
        assert_eq!(normalize_vi(&units("a\u{0301}e")), units("\u{00E1}e"));
        assert_eq!(normalize_vi(&units("x\u{0301}")), units("x\u{0301}"));
    }
}
