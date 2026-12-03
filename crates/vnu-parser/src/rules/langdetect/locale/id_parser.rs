//! ICU4J `LocaleIDParser` (with `canonicalize == false`), over UTF-16 units like
//! Java's `char[]`.
//!
//! Only `getName` and `getLanguage` are ported. Skipped, because neither changes the
//! language a later pass reads (it stops at the first `_`, `-`, `@` or `.`):
//! - `LocaleIDs.threeToTwoLetterRegion` in `parseCountry`; the region is after a separator.
//! - the return values of the `parse*` methods, used only by `getScript` and friends.

use super::three_to_two;
use std::collections::BTreeMap;

/// `LocaleIDParser.DONE`: returned past the end, and also a literal `\u{FFFF}`.
const DONE: u16 = 0xFFFF;
const MAX_VARIANTS_LENGTH: usize = 179;

const AT: u16 = b'@' as u16;
const DOT: u16 = b'.' as u16;
const HYPHEN: u16 = b'-' as u16;
const UNDERSCORE: u16 = b'_' as u16;
const ASSIGN: u16 = b'=' as u16;
const COMMA: u16 = b',' as u16;
const ITEM_SEPARATOR: u16 = b';' as u16;

pub(super) struct LocaleIdParser {
    id: Vec<u16>,
    index: usize,
    buffer: Vec<u16>,
    had_country: bool,
}

impl LocaleIdParser {
    pub(super) fn new(locale_id: &str) -> Self {
        let id: Vec<u16> = locale_id.encode_utf16().collect();
        let buffer = Vec::with_capacity(id.len() + 5);
        Self {
            id,
            index: 0,
            buffer,
            had_country: false,
        }
    }

    /// `getLanguage()`.
    pub(super) fn language(mut self) -> String {
        self.reset();
        self.parse_language();
        String::from_utf16_lossy(&self.buffer)
    }

    /// `getName()`; `None` where Java throws "variants is too long".
    pub(super) fn name(mut self) -> Option<String> {
        self.parse_base_name()?;
        self.parse_keywords();
        Some(String::from_utf16_lossy(&self.buffer))
    }

    fn reset(&mut self) {
        self.index = 0;
        self.buffer.clear();
    }

    fn next(&mut self) -> u16 {
        // Java reads past the end only once (`index == id.length`); later reads never happen.
        let c = self.id.get(self.index).copied().unwrap_or(DONE);
        self.index += 1;
        c
    }

    fn at_terminator(&self) -> bool {
        self.id.get(self.index).is_none_or(|&c| is_terminator(c))
    }

    fn have_experimental_language_prefix(&self) -> bool {
        self.id.len() > 2
            && matches!(self.id[1], HYPHEN | UNDERSCORE)
            && matches!(self.id[0], 0x78 | 0x58 | 0x69 | 0x49) // x X i I
    }

    fn have_keyword_assign(&self) -> bool {
        self.id[self.index.min(self.id.len())..].contains(&ASSIGN)
    }

    fn parse_language(&mut self) {
        let start_length = self.buffer.len();
        if self.have_experimental_language_prefix() {
            self.buffer.push(to_lower(self.id[0]));
            self.buffer.push(HYPHEN);
            self.index = 2;
        }
        loop {
            let c = self.next();
            if is_terminator_or_id_separator(c) {
                break;
            }
            self.buffer.push(to_lower(c));
        }
        self.index -= 1;
        if self.buffer.len() - start_length == 3 {
            if let Some(language) = three_to_two(&String::from_utf16_lossy(&self.buffer)) {
                self.buffer = language.encode_utf16().collect();
            }
        }
    }

    /// Exactly 4 letters after one skipped separator; a non-letter also ends the run.
    fn parse_script(&mut self) {
        if self.at_terminator() {
            return;
        }
        let old_index = self.index;
        self.index += 1;
        let old_blen = self.buffer.len();
        let mut first_pass = true;
        loop {
            let c = self.next();
            if is_terminator_or_id_separator(c) || !is_alpha(c) {
                break;
            }
            if first_pass {
                self.buffer.push(UNDERSCORE);
                self.buffer.push(to_upper(c));
                first_pass = false;
            } else {
                self.buffer.push(to_lower(c));
            }
        }
        self.index -= 1;
        if self.index - old_index != 5 {
            self.index = old_index;
            self.buffer.truncate(old_blen);
        }
    }

    /// 2 or 3 units of any kind after one skipped separator.
    fn parse_country(&mut self) {
        if self.at_terminator() {
            return;
        }
        let old_index = self.index;
        self.index += 1;
        let mut old_blen = self.buffer.len();
        let mut first_pass = true;
        loop {
            let c = self.next();
            if is_terminator_or_id_separator(c) {
                break;
            }
            if first_pass {
                self.had_country = true;
                self.buffer.push(UNDERSCORE);
                old_blen += 1;
                first_pass = false;
            }
            self.buffer.push(to_upper(c));
        }
        self.index -= 1;
        let chars_appended = self.buffer.len() - old_blen;
        if chars_appended != 0 && !(2..=3).contains(&chars_appended) {
            self.index = old_index;
            self.buffer.truncate(old_blen - 1);
            self.had_country = false;
        }
    }

    /// `None` where Java throws "variants is too long".
    fn parse_variant(&mut self) -> Option<()> {
        let mut old_blen = self.buffer.len();
        let mut start = true;
        let mut need_separator = true;
        let mut skipping = false;
        let mut first_pass = true;
        loop {
            let c = self.next();
            if c == DONE {
                break;
            }
            if c == DOT {
                start = false;
                skipping = true;
            } else if c == AT {
                if self.have_keyword_assign() {
                    break;
                }
                skipping = false;
                start = false;
                need_separator = true;
            } else if start {
                start = false;
                if c != UNDERSCORE && c != HYPHEN {
                    self.index -= 1;
                }
            } else if !skipping {
                if need_separator {
                    need_separator = false;
                    if first_pass && !self.had_country {
                        self.buffer.push(UNDERSCORE);
                        old_blen += 1;
                    }
                    self.buffer.push(UNDERSCORE);
                    if first_pass {
                        old_blen += 1;
                        first_pass = false;
                    }
                }
                let c = match to_upper(c) {
                    HYPHEN | COMMA => UNDERSCORE,
                    c => c,
                };
                self.buffer.push(c);
                if self.buffer.len().saturating_sub(old_blen) > MAX_VARIANTS_LENGTH {
                    return None;
                }
            }
        }
        self.index -= 1;
        Some(())
    }

    fn parse_base_name(&mut self) -> Option<()> {
        self.reset();
        self.parse_language();
        self.parse_script();
        self.parse_country();
        self.parse_variant()?;
        // A trailing underscore after a country with no variant.
        if self.buffer.last() == Some(&UNDERSCORE) {
            self.buffer.pop();
        }
        Some(())
    }

    /// `setToKeywordStart` for `canonicalize == false`: just past an `@` that is not last.
    fn set_to_keyword_start(&mut self) -> bool {
        let from = self.index.min(self.id.len());
        match self.id[from..].iter().position(|&c| c == AT) {
            Some(at) if from + at + 1 < self.id.len() => {
                self.index = from + at + 1;
                true
            }
            _ => false,
        }
    }

    /// The text up to the next unit matching `stop` (or the end), trimmed.
    fn take_until(&mut self, stop: u16) -> Vec<u16> {
        let start = self.index;
        loop {
            let c = self.next();
            if c == DONE || c == stop {
                break;
            }
        }
        self.index -= 1;
        trim(&self.id[start..self.index]).to_vec()
    }

    /// `getKeywordMap`: the first value of each key wins; empty values are dropped.
    fn keyword_map(&mut self) -> BTreeMap<Vec<u16>, Vec<u16>> {
        let mut keywords = BTreeMap::new();
        if !self.set_to_keyword_start() {
            return keywords;
        }
        loop {
            let key: Vec<u16> = self.take_until(ASSIGN).into_iter().map(to_lower).collect();
            if key.is_empty() {
                break;
            }
            let c = self.next();
            if c != ASSIGN {
                if c == DONE {
                    break;
                }
            } else {
                let value = self.take_until(ITEM_SEPARATOR);
                if !value.is_empty() {
                    keywords.entry(key).or_insert(value);
                }
            }
            if self.next() != ITEM_SEPARATOR {
                break;
            }
        }
        keywords
    }

    fn parse_keywords(&mut self) {
        let keywords = self.keyword_map();
        for (i, (key, value)) in keywords.into_iter().enumerate() {
            self.buffer.push(if i == 0 { AT } else { ITEM_SEPARATOR });
            self.buffer.extend(key);
            self.buffer.push(ASSIGN);
            self.buffer.extend(value);
        }
    }
}

fn is_terminator(c: u16) -> bool {
    c == AT || c == DONE || c == DOT
}

fn is_terminator_or_id_separator(c: u16) -> bool {
    c == UNDERSCORE || c == HYPHEN || is_terminator(c)
}

fn is_alpha(c: u16) -> bool {
    u8::try_from(c).is_ok_and(|b| b.is_ascii_alphabetic())
}

/// `AsciiUtil.toLower`: ASCII letters only.
fn to_lower(c: u16) -> u16 {
    u8::try_from(c).map_or(c, |b| u16::from(b.to_ascii_lowercase()))
}

/// `AsciiUtil.toUpper`: ASCII letters only.
fn to_upper(c: u16) -> u16 {
    u8::try_from(c).map_or(c, |b| u16::from(b.to_ascii_uppercase()))
}

/// `String.trim`: drops units up to U+0020 at both ends.
fn trim(s: &[u16]) -> &[u16] {
    let start = s.iter().position(|&c| c > 0x20).unwrap_or(s.len());
    let end = s.iter().rposition(|&c| c > 0x20).map_or(start, |i| i + 1);
    &s[start..end]
}
