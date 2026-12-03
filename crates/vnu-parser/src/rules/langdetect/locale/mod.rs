//! ICU4J `ULocale`: the language code of a `lang` value and the English name of a
//! detected language, as Java's `LanguageDetectingChecker` gets them.
//!
//! `new ULocale(id).getLanguage()` is ported along ICU's own code path: `getName` here,
//! `LocaleIDParser` in `id_parser`, `LanguageTag.parse` in `language_tag`, and
//! `InternalLocaleBuilder` in `builder`. Java's string lengths and offsets count UTF-16
//! units, and so does this port wherever a non-ASCII character could change them.
//!
//! The whole path is needed: the warnings compare this language with the detected one,
//! and taking the first subtag of the value gives another language for many values
//! Java sees in real pages. ICU keeps `" en"` and `"fre"` as they are, folds `"ÉN"` to
//! `"Én"`, maps legacy tags (`i-klingon` to `tlh`), lets an extlang replace the
//! language (`zh-min-nan-a-b` to `nan`), and drops private-use and `und` forms. Each
//! case is checked against Java in the tests below; the port matched Java on 22317 of
//! 22318 generated ids (all but `_`, where Java throws).

mod builder;
mod id_parser;
mod language_tag;

use super::locale_tables::{DISPLAY_NAMES, THREE_TO_TWO};
use builder::{BaseLocale, InternalLocaleBuilder, LocaleExtensions};
use id_parser::LocaleIdParser;
use language_tag::LanguageTag;
use std::borrow::Cow;
use std::collections::BTreeMap;

const HYPHEN: u16 = b'-' as u16;
const UNDERSCORE: u16 = b'_' as u16;

/// `new ULocale(id).getLanguage()`: a second `LocaleIDParser` pass over `getName(id)`.
/// Where Java throws (an id of exactly `_`, or a variant over 179 UTF-16 units), the
/// language is empty.
pub(super) fn language_of(id: &str) -> String {
    get_name(id)
        .map(|name| LocaleIdParser::new(&name).language())
        .unwrap_or_default()
}

/// `ULocale.getDisplayName(ULocale.ENGLISH)` of a detected language's profile tag.
pub(super) fn display_name(tag: &str) -> &str {
    DISPLAY_NAMES
        .iter()
        .find(|(t, _)| *t == tag)
        .map_or(tag, |(_, name)| name)
}

/// `ULocale.getName(String)`; `None` where Java throws.
fn get_name(id: &str) -> Option<String> {
    let units: Vec<u16> = id.encode_utf16().collect();
    let tmp = if !id.contains('@') && shortest_subtag_length(&units) == 1 {
        let mut tag = Cow::Borrowed(id);
        if id.contains('_') {
            // `localeID.charAt(1)` throws for the one-unit id `_`.
            let second = *units.get(1)?;
            if second != UNDERSCORE && second != HYPHEN {
                tag = Cow::Owned(id.replace('_', "-"));
            }
        }
        let name = for_language_tag(&tag)?;
        if name.is_empty() {
            id.to_string()
        } else {
            name
        }
    } else if id.eq_ignore_ascii_case("root") {
        String::new()
    } else {
        strip_leading_und(id).to_string()
    };
    // `nameCache.getInstance(tmp)`
    LocaleIdParser::new(&tmp).name()
}

/// `ULocale.getShortestSubtagLength`: the shortest non-empty subtag followed by `_` or
/// `-` (so not the last one), or the whole length.
fn shortest_subtag_length(id: &[u16]) -> usize {
    let mut length = id.len();
    let mut current = 0;
    for &c in id {
        if c == UNDERSCORE || c == HYPHEN {
            if current != 0 && current < length {
                length = current;
            }
            current = 0;
        } else {
            current += 1;
        }
    }
    length
}

/// `ULocale.stripLeadingUnd`: drops a leading `und` (any case) that is the whole id or
/// is followed by `-` or `_`; the separator stays.
fn strip_leading_und(id: &str) -> &str {
    match id.get(..3) {
        Some(und) if und.eq_ignore_ascii_case("und") => {
            let rest = &id[3..];
            if rest.is_empty() || rest.starts_with(['-', '_']) {
                rest
            } else {
                id
            }
        }
        _ => id,
    }
}

/// `ULocale.forLanguageTag(tag).getName()`.
fn for_language_tag(tag: &str) -> Option<String> {
    let builder = InternalLocaleBuilder::from_language_tag(&LanguageTag::parse(tag));
    get_instance(&builder.base_locale(), &builder.locale_extensions())
}

/// `ULocale.getInstance(BaseLocale, LocaleExtensions).getName()`: the id with the
/// extensions as `@key=value;...` keywords, through `getName` again.
///
/// `toLegacyKey`/`toLegacyType` use only their fallback (lower case) here: the
/// `KeyTypeData` renames (e.g. `ca` to `calendar`) change keyword text after the `@`,
/// never whether there are keywords nor the text before it, so never the language.
/// `va`/`posix` maps to itself there.
fn get_instance(base: &BaseLocale, exts: &LocaleExtensions) -> Option<String> {
    let mut id = lscv_to_id(&base.language, &base.script, &base.region, &base.variant);
    let mut keywords: BTreeMap<String, String> = BTreeMap::new();
    for (key, value) in &exts.keywords {
        let value = if value.is_empty() { "yes" } else { value };
        // `u-va-posix` is a variant, not a keyword.
        if key == "va" && value == "posix" && base.variant.is_empty() {
            id.push_str("_POSIX");
        } else {
            keywords.insert(key.clone(), value.to_string());
        }
    }
    if !exts.attributes.is_empty() {
        let attributes: Vec<&str> = exts.attributes.iter().map(String::as_str).collect();
        keywords.insert("attribute".to_string(), attributes.join("-"));
    }
    for (key, value) in &exts.others {
        keywords.insert(key.to_string(), value.clone());
    }
    for (i, (key, value)) in keywords.iter().enumerate() {
        id.push(if i == 0 { '@' } else { ';' });
        id.push_str(key);
        id.push('=');
        id.push_str(value);
    }
    get_name(&id)
}

/// `ULocale.lscvToID`: two separators before a variant when there is no region.
fn lscv_to_id(language: &str, script: &str, region: &str, variant: &str) -> String {
    let mut id = language.to_string();
    if !script.is_empty() {
        id.push('_');
        id.push_str(script);
    }
    if !region.is_empty() {
        id.push('_');
        id.push_str(region);
    }
    if !variant.is_empty() {
        if region.is_empty() {
            id.push('_');
        }
        id.push('_');
        id.push_str(variant);
    }
    id
}

/// `LocaleIDs.threeToTwoLetterLanguage`.
fn three_to_two(language: &str) -> Option<&'static str> {
    THREE_TO_TWO
        .binary_search_by(|(three, _)| three.cmp(&language))
        .ok()
        .map(|index| THREE_TO_TWO[index].1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Printed by Java's `new ULocale(id).getLanguage()`.
    #[test]
    fn matches_icu_languages() {
        for (id, expected) in [
            ("", ""),
            (" en", " en"),
            ("ÉN", "Én"),
            ("x-klingon", ""),
            ("i-x", "i-x"),
            ("i_klingon", "i-klingon"),
            ("i-klingon", "tlh"),
            ("x--a", "x-"),
            ("x-", "x"),
            ("abcdefghi-a-b", "abcdefghi"),
            ("ab1-a", "ab1"),
            ("-en", ""),
            ("und-US", ""),
            ("eng", "en"),
            ("ENG-US", "en"),
            ("fre", "fre"),
            ("iw", "iw"),
            ("zh-min-nan", "zh"),
            ("zh-min-nan-a-b", "nan"),
            ("i-default-x", "en"),
            ("en_US", "en"),
            ("zh-Hant-TW", "zh"),
            // An extlang replaces the language; `und` as a name falls back to the id.
            ("I-KLINGON-abc", "abc"),
            ("I-KLINGON-UND", "i-klingon"),
            ("I-KLINGON-UND-zh", ""),
            // Only a lower-case `und` subtag is dropped from a language tag.
            ("UND-I-KLINGON", "und"),
            // The name `i-` reads as `i` on the second pass.
            ("I--", "i"),
            ("x-lvariant-a", ""),
            // Java throws for these.
            ("_", ""),
            (format!("en_US_{}", "A".repeat(180)).as_str(), ""),
        ] {
            assert_eq!(language_of(id), expected, "{id:?}");
        }
    }

    #[test]
    fn names_detected_languages() {
        assert_eq!(display_name("bn"), "Bangla");
        assert_eq!(display_name("azb"), "azb");
    }
}
