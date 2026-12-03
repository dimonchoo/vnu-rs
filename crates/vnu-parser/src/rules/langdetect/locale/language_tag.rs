//! ICU4J `LanguageTag.parse` and `StringTokenIterator`.
//!
//! Byte offsets stand in for Java's UTF-16 offsets: every split is at an ASCII `-`, and
//! a subtag with a non-ASCII character fails every subtag test whatever its length.
//! Parse error messages and `_parseLength` of a legacy tag are skipped: the caller only
//! reads the parsed subtags.

use super::super::locale_tables::LEGACY_TAGS;
use std::borrow::Cow;

const SEP: char = '-';

/// `StringTokenIterator` with the single delimiter `-`. Empty tokens are kept.
pub(super) struct TokenIter<'a> {
    text: &'a str,
    start: usize,
    end: usize,
    done: bool,
}

impl<'a> TokenIter<'a> {
    pub(super) fn new(text: &'a str) -> Self {
        Self {
            text,
            start: 0,
            end: next_delimiter(text, 0),
            done: false,
        }
    }

    pub(super) fn current(&self) -> &'a str {
        if self.done {
            ""
        } else {
            &self.text[self.start..self.end]
        }
    }

    pub(super) fn current_start(&self) -> usize {
        self.start
    }

    pub(super) fn current_end(&self) -> usize {
        self.end
    }

    pub(super) fn is_done(&self) -> bool {
        self.done
    }

    pub(super) fn has_next(&self) -> bool {
        self.end < self.text.len()
    }

    pub(super) fn next(&mut self) {
        if self.has_next() {
            self.start = self.end + 1;
            self.end = next_delimiter(self.text, self.start);
        } else {
            self.start = self.end;
            self.done = true;
        }
    }
}

fn next_delimiter(text: &str, start: usize) -> usize {
    text[start..].find(SEP).map_or(text.len(), |i| start + i)
}

/// The subtags of a parsed tag, case kept as written (variants upper-cased).
#[derive(Default)]
pub(super) struct LanguageTag {
    pub(super) language: String,
    pub(super) extlangs: Vec<String>,
    pub(super) script: String,
    pub(super) region: String,
    pub(super) variants: Vec<String>,
    /// Each with its lower-case singleton, e.g. `a-abc-def`.
    pub(super) extensions: Vec<String>,
    /// With its prefix, e.g. `x-abc` or `X-abc`.
    pub(super) privateuse: String,
}

/// `ParseStatus`, without the error message.
#[derive(Default)]
struct ParseStatus {
    parse_length: usize,
    error: bool,
}

impl LanguageTag {
    /// `LanguageTag.parse(languageTag, null)`.
    pub(super) fn parse(language_tag: &str) -> Self {
        let text: Cow<str> = match legacy(language_tag) {
            Some((legacy, preferred, _)) if legacy.len() == language_tag.len() => {
                Cow::Borrowed(preferred)
            }
            Some((_, preferred, end)) => Cow::Owned(format!("{preferred}{}", &language_tag[end..])),
            None => Cow::Borrowed(language_tag),
        };
        let mut itr = TokenIter::new(&text);
        let mut sts = ParseStatus::default();
        let mut tag = Self::default();
        if tag.parse_language(&mut itr, &mut sts) {
            if tag.language.len() <= 3 {
                tag.parse_extlangs(&mut itr, &mut sts);
            }
            tag.parse_script(&mut itr, &mut sts);
            tag.parse_region(&mut itr, &mut sts);
            tag.parse_variants(&mut itr, &mut sts);
            tag.parse_extensions(&mut itr, &mut sts);
        }
        tag.parse_privateuse(&mut itr, &mut sts);
        tag
    }

    fn parse_language(&mut self, itr: &mut TokenIter, sts: &mut ParseStatus) -> bool {
        Self::parse_one(itr, sts, is_language, &mut self.language)
    }

    fn parse_script(&mut self, itr: &mut TokenIter, sts: &mut ParseStatus) {
        Self::parse_one(itr, sts, is_script, &mut self.script);
    }

    fn parse_region(&mut self, itr: &mut TokenIter, sts: &mut ParseStatus) {
        Self::parse_one(itr, sts, is_region, &mut self.region);
    }

    /// One subtag that passes `test`, stored in `field`.
    fn parse_one(
        itr: &mut TokenIter,
        sts: &mut ParseStatus,
        test: fn(&str) -> bool,
        field: &mut String,
    ) -> bool {
        if itr.is_done() || sts.error || !test(itr.current()) {
            return false;
        }
        *field = itr.current().to_string();
        sts.parse_length = itr.current_end();
        itr.next();
        true
    }

    fn parse_extlangs(&mut self, itr: &mut TokenIter, sts: &mut ParseStatus) {
        if sts.error {
            return;
        }
        while !itr.is_done() && is_extlang(itr.current()) {
            self.extlangs.push(itr.current().to_string());
            sts.parse_length = itr.current_end();
            itr.next();
            if self.extlangs.len() == 3 {
                break;
            }
        }
    }

    fn parse_variants(&mut self, itr: &mut TokenIter, sts: &mut ParseStatus) {
        if sts.error {
            return;
        }
        while !itr.is_done() && is_variant(itr.current()) {
            let variant = itr.current().to_ascii_uppercase();
            if !self.variants.contains(&variant) {
                self.variants.push(variant);
            }
            sts.parse_length = itr.current_end();
            itr.next();
        }
    }

    fn parse_extensions(&mut self, itr: &mut TokenIter, sts: &mut ParseStatus) {
        if sts.error {
            return;
        }
        while !itr.is_done() && is_extension_singleton(itr.current()) {
            let start = itr.current_start();
            let mut extension = itr.current().to_ascii_lowercase();
            itr.next();
            while !itr.is_done() && is_extension_subtag(itr.current()) {
                extension.push(SEP);
                extension.push_str(itr.current());
                sts.parse_length = itr.current_end();
                itr.next();
            }
            if sts.parse_length <= start {
                // "Incomplete extension"
                sts.error = true;
                break;
            }
            if !self
                .extensions
                .iter()
                .any(|e| e.as_bytes().first() == extension.as_bytes().first())
            {
                self.extensions.push(extension);
            }
        }
    }

    fn parse_privateuse(&mut self, itr: &mut TokenIter, sts: &mut ParseStatus) {
        if itr.is_done() || sts.error || !itr.current().eq_ignore_ascii_case("x") {
            return;
        }
        let start = itr.current_start();
        let mut privateuse = itr.current().to_string();
        itr.next();
        while !itr.is_done() && is_privateuse_subtag(itr.current()) {
            privateuse.push(SEP);
            privateuse.push_str(itr.current());
            sts.parse_length = itr.current_end();
            itr.next();
        }
        if sts.parse_length <= start {
            // "Incomplete privateuse"
            sts.error = true;
        } else {
            self.privateuse = privateuse;
        }
    }
}

/// The `LEGACY` entry for the whole tag, or else for the shortest prefix ending before
/// a `-` found from offset 3 on; with the offset where the rest of the tag starts.
fn legacy(tag: &str) -> Option<(&'static str, &'static str, usize)> {
    let find = |prefix: &str| {
        LEGACY_TAGS
            .iter()
            .find(|(legacy, _)| legacy.eq_ignore_ascii_case(prefix))
    };
    if let Some((legacy, preferred)) = find(tag) {
        return Some((legacy, preferred, tag.len()));
    }
    let mut i = 2;
    loop {
        // A non-ASCII character before offset 3 rules out every (ASCII) legacy prefix.
        i = i + 1 + tag.get(i + 1..)?.find(SEP)?;
        if let Some((legacy, preferred)) = find(&tag[..i]) {
            return Some((legacy, preferred, i));
        }
    }
}

fn is_alpha(s: &str) -> bool {
    s.bytes().all(|b| b.is_ascii_alphabetic())
}

/// `len` in `min..=max` and every byte an ASCII letter or digit.
pub(super) fn is_alphanumeric(s: &str, min: usize, max: usize) -> bool {
    (min..=max).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric())
}

fn is_language(s: &str) -> bool {
    (2..=8).contains(&s.len()) && is_alpha(s)
}

fn is_extlang(s: &str) -> bool {
    s.len() == 3 && is_alpha(s)
}

fn is_script(s: &str) -> bool {
    s.len() == 4 && is_alpha(s)
}

fn is_region(s: &str) -> bool {
    (s.len() == 2 && is_alpha(s)) || (s.len() == 3 && s.bytes().all(|b| b.is_ascii_digit()))
}

fn is_variant(s: &str) -> bool {
    is_alphanumeric(s, 5, 8) || (is_alphanumeric(s, 4, 4) && s.as_bytes()[0].is_ascii_digit())
}

fn is_extension_singleton(s: &str) -> bool {
    is_alphanumeric(s, 1, 1) && !s.eq_ignore_ascii_case("x")
}

fn is_extension_subtag(s: &str) -> bool {
    is_alphanumeric(s, 2, 8)
}

fn is_privateuse_subtag(s: &str) -> bool {
    is_alphanumeric(s, 1, 8)
}
