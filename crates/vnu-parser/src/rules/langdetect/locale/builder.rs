//! ICU4J `InternalLocaleBuilder.setLanguageTag`, `getBaseLocale` and
//! `getLocaleExtensions`, with the `BaseLocale` and `LocaleExtensions` they build.

use super::language_tag::{self, LanguageTag, TokenIter};
use std::collections::{BTreeMap, BTreeSet};

const PRIVUSE_KEY: char = 'x';
const PRIVUSE_VARIANT_PREFIX: &str = "lvariant";

/// `BaseLocale`: language lower case, script title case, region and variant upper case.
pub(super) struct BaseLocale {
    pub(super) language: String,
    pub(super) script: String,
    pub(super) region: String,
    pub(super) variant: String,
}

impl BaseLocale {
    fn new(language: &str, script: &str, region: &str, variant: &str) -> Self {
        let mut title = script.to_ascii_lowercase();
        if let Some(first) = title.get_mut(..1) {
            first.make_ascii_uppercase();
        }
        Self {
            language: language.to_ascii_lowercase(),
            script: title,
            region: region.to_ascii_uppercase(),
            variant: variant.to_ascii_uppercase(),
        }
    }
}

/// `LocaleExtensions`, everything in lower case.
pub(super) struct LocaleExtensions {
    /// Extensions other than `u`, private use included, by singleton.
    pub(super) others: BTreeMap<char, String>,
    /// The `u` extension's attributes.
    pub(super) attributes: BTreeSet<String>,
    /// The `u` extension's keys and types; a typeless key has an empty type.
    pub(super) keywords: BTreeMap<String, String>,
}

/// `InternalLocaleBuilder` after `setLanguageTag`. Case-insensitive keys are stored
/// lower-cased, as `LocaleExtensions` later writes them.
pub(super) struct InternalLocaleBuilder {
    language: String,
    script: String,
    region: String,
    variant: String,
    extensions: BTreeMap<char, String>,
    uattributes: BTreeSet<String>,
    ukeywords: BTreeMap<String, String>,
}

impl InternalLocaleBuilder {
    /// `new InternalLocaleBuilder().setLanguageTag(tag)`.
    pub(super) fn from_language_tag(tag: &LanguageTag) -> Self {
        // The first extlang replaces the language; only a lower-case `und` is dropped.
        let language = match tag.extlangs.first() {
            Some(extlang) => extlang.clone(),
            None if tag.language == "und" => String::new(),
            None => tag.language.clone(),
        };
        let mut variants = tag.variants.clone();
        variants.sort();
        let mut builder = Self {
            language,
            script: tag.script.clone(),
            region: tag.region.clone(),
            variant: variants.join("_"),
            extensions: BTreeMap::new(),
            uattributes: BTreeSet::new(),
            ukeywords: BTreeMap::new(),
        };
        builder.set_extensions(&tag.extensions, &tag.privateuse);
        builder
    }

    fn set_extensions(&mut self, extensions: &[String], privateuse: &str) {
        for extension in extensions {
            let key = singleton(extension);
            let value = extension.get(2..).unwrap_or_default();
            if key == 'u' {
                self.set_unicode_locale_extension(value);
            } else {
                self.extensions.insert(key, value.to_string());
            }
        }
        if !privateuse.is_empty() {
            let value = privateuse.get(2..).unwrap_or_default();
            self.extensions
                .insert(singleton(privateuse), value.to_string());
        }
    }

    /// Leading attributes, then keys each followed by the type subtags up to the next key.
    /// A repeated key and its type are ignored.
    fn set_unicode_locale_extension(&mut self, subtags: &str) {
        self.uattributes.clear();
        self.ukeywords.clear();
        let mut itr = TokenIter::new(subtags);
        while !itr.is_done() && language_tag::is_alphanumeric(itr.current(), 3, 8) {
            self.uattributes.insert(itr.current().to_ascii_lowercase());
            itr.next();
        }
        let mut key: Option<String> = None;
        let mut type_range: Option<(usize, usize)> = None;
        while !itr.is_done() {
            let is_key = language_tag::is_alphanumeric(itr.current(), 2, 2);
            if let Some(current_key) = key.take() {
                if is_key {
                    self.put_keyword(current_key, subtags, type_range.take());
                    key = self.new_key(itr.current());
                } else {
                    let start = type_range.map_or(itr.current_start(), |(start, _)| start);
                    type_range = Some((start, itr.current_end()));
                    key = Some(current_key);
                }
            } else if is_key {
                key = self.new_key(itr.current());
            }
            if !itr.has_next() {
                if let Some(current_key) = key.take() {
                    self.put_keyword(current_key, subtags, type_range.take());
                }
                break;
            }
            itr.next();
        }
    }

    /// A key to collect a type for, unless it is already set.
    fn new_key(&self, key: &str) -> Option<String> {
        let key = key.to_ascii_lowercase();
        (!self.ukeywords.contains_key(&key)).then_some(key)
    }

    fn put_keyword(&mut self, key: String, subtags: &str, type_range: Option<(usize, usize)>) {
        let value = type_range.map_or("", |(start, end)| &subtags[start..end]);
        self.ukeywords.insert(key, value.to_ascii_lowercase());
    }

    /// `getBaseLocale`: private use subtags after `lvariant` join the variant.
    pub(super) fn base_locale(&self) -> BaseLocale {
        let mut variant = self.variant.clone();
        if let Some(privuse) = self.extensions.get(&PRIVUSE_KEY) {
            if let Some(start) = privuse_variant_start(privuse) {
                if !variant.is_empty() {
                    variant.push('_');
                }
                variant.push_str(&privuse[start..].replace('-', "_"));
            }
        }
        BaseLocale::new(&self.language, &self.script, &self.region, &variant)
    }

    /// `getLocaleExtensions`, through the `LocaleExtensions` constructor: private use
    /// loses its `lvariant` part, and is dropped if nothing else is left.
    pub(super) fn locale_extensions(&self) -> LocaleExtensions {
        let mut others = BTreeMap::new();
        for (&key, value) in &self.extensions {
            let value = if key == PRIVUSE_KEY {
                match remove_privateuse_variant(value) {
                    Some(value) => value,
                    None => continue,
                }
            } else {
                value
            };
            others.insert(key, value.to_ascii_lowercase());
        }
        LocaleExtensions {
            others,
            attributes: self.uattributes.clone(),
            keywords: self.ukeywords.clone(),
        }
    }
}

/// The lower-cased first character of an extension or private use string.
fn singleton(extension: &str) -> char {
    extension
        .chars()
        .next()
        .map_or('\0', |c| c.to_ascii_lowercase())
}

/// Where the subtags after an `lvariant` subtag start, if any follow it.
fn privuse_variant_start(privuse: &str) -> Option<usize> {
    let mut itr = TokenIter::new(privuse);
    let mut saw_prefix = false;
    while !itr.is_done() {
        if saw_prefix {
            return Some(itr.current_start());
        }
        saw_prefix = itr.current().eq_ignore_ascii_case(PRIVUSE_VARIANT_PREFIX);
        itr.next();
    }
    None
}

/// `InternalLocaleBuilder.removePrivateuseVariant`: the private use value before its
/// `lvariant` subtag, `None` when that is empty. Kept whole when no subtag follows it.
fn remove_privateuse_variant(privuse: &str) -> Option<&str> {
    let mut itr = TokenIter::new(privuse);
    let mut prefix_start = None;
    while !itr.is_done() {
        if let Some(start) = prefix_start {
            return match start {
                0 => None,
                start => Some(&privuse[..start - 1]),
            };
        }
        if itr.current().eq_ignore_ascii_case(PRIVUSE_VARIANT_PREFIX) {
            prefix_start = Some(itr.current_start());
        }
        itr.next();
    }
    Some(privuse)
}
