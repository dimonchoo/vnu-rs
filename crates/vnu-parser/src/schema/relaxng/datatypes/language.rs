//! `Language` (BCP 47 language tags) and its `LanguageData`, read from the IANA
//! subtag registry that `build.rs` embeds.
//!
//! Differences: `LanguageData` keeps the prefixes of a variant in a `HashSet` of
//! arrays, so the order of the recommended prefixes in "lacks recommended prefix"
//! varies between Java runs; here it is the registry order.

use super::{Html5Datatype, bad, bad_literal, warning};
use std::collections::{BTreeSet, HashMap};
use std::sync::LazyLock;
use vnu_relaxng::DatatypeException;

const NAME: &str = "language tag";

#[derive(Default)]
struct LanguageData {
    languages: BTreeSet<&'static str>,
    extlangs: BTreeSet<&'static str>,
    scripts: BTreeSet<&'static str>,
    regions: BTreeSet<&'static str>,
    variants: BTreeSet<&'static str>,
    grandfathered: BTreeSet<&'static str>,
    redundant: BTreeSet<&'static str>,
    deprecated_lang: BTreeSet<&'static str>,
    deprecated: BTreeSet<&'static str>,
    suppressed_script_by_language: HashMap<&'static str, &'static str>,
    prefix_by_extlang: HashMap<&'static str, &'static str>,
    preferred_value: HashMap<&'static str, &'static str>,
    prefixes_by_variant: HashMap<&'static str, Vec<Vec<&'static str>>>,
}

static DATA: LazyLock<LanguageData> = LazyLock::new(|| {
    let registry: &'static str = include_str!(concat!(env!("OUT_DIR"), "/subtag-registry"));
    let mut data = LanguageData::default();
    let mut lines = registry.lines().peekable();
    // `consumeRecord`.
    while lines.peek().is_some() {
        let (mut kind, mut subtag, mut suppress) = ("", None, None);
        let mut prefixes: Vec<Vec<&str>> = Vec::new();
        let mut deprecated = false;
        for line in lines.by_ref() {
            if line == "%%" {
                break;
            }
            let field = |prefix: &str| line.strip_prefix(prefix).map(str::trim);
            if let Some(v) = field("type: ") {
                kind = v;
            } else if let Some(v) = field("subtag: ").or_else(|| field("tag: ")) {
                subtag = Some(v);
            } else if let Some(v) = field("suppress-script: ") {
                suppress = Some(v);
            } else if let Some(v) = field("prefix: ") {
                prefixes.push(v.split('-').collect());
            } else if line.starts_with("deprecated: ") {
                deprecated = true;
            } else if let Some(v) = field("preferred-value: ") {
                if let Some(subtag) = subtag {
                    data.preferred_value.insert(subtag, v);
                }
            }
        }
        let Some(subtag) = subtag else { continue };
        if deprecated {
            if kind == "language" {
                data.deprecated_lang.insert(subtag);
            } else {
                data.deprecated.insert(subtag);
            }
        }
        match kind {
            "language" => {
                data.languages.insert(subtag);
                if let Some(script) = suppress {
                    data.suppressed_script_by_language.insert(subtag, script);
                }
            }
            "extlang" => {
                data.extlangs.insert(subtag);
                if let Some(prefix) = prefixes.last().map(|p| p[0]) {
                    data.prefix_by_extlang.insert(subtag, prefix);
                }
            }
            "region" => {
                data.regions.insert(subtag);
            }
            "script" => {
                data.scripts.insert(subtag);
            }
            "variant" => {
                data.variants.insert(subtag);
                data.prefixes_by_variant.insert(subtag, prefixes);
            }
            "grandfathered" => {
                data.grandfathered.insert(subtag);
            }
            "redundant" => {
                data.redundant.insert(subtag);
            }
            _ => {}
        }
    }
    data
});

fn is_lower_alpha(s: &str) -> bool {
    s.bytes().all(|b| b.is_ascii_lowercase())
}

fn is_digits(s: &str) -> bool {
    s.bytes().all(|b| b.is_ascii_digit())
}

fn is_lower_alnum(s: &str) -> bool {
    s.bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}

/// "The <kind> subtag “x” is deprecated. Use “y” instead." as a warning.
fn deprecated(kind: &str, subtag: &str, d: &LanguageData) -> DatatypeException {
    let preferred = d.preferred_value.get(subtag).copied().unwrap_or("null");
    warning(bad_literal(
        NAME,
        &format!("The {kind} "),
        subtag,
        &format!(" is deprecated. Use “{preferred}” instead."),
    ))
}

pub struct Language;

impl Html5Datatype for Language {
    fn name(&self) -> &'static str {
        NAME
    }

    fn check(&self, original: &str) -> Result<(), DatatypeException> {
        if original.is_empty() {
            return Err(bad(NAME, "The empty string is not a valid language tag."));
        }
        let d = &*DATA;
        let literal = original.to_ascii_lowercase();
        if d.grandfathered.contains(literal.as_str()) {
            if d.deprecated.contains(literal.as_str()) {
                return Err(deprecated("grandfathered language tag", &literal, d));
            }
            return Ok(());
        }
        if d.redundant.contains(literal.as_str()) {
            if d.deprecated.contains(literal.as_str()) {
                let preferred = d
                    .preferred_value
                    .get(literal.as_str())
                    .copied()
                    .unwrap_or("null");
                return Err(warning(bad_literal(
                    NAME,
                    "The language tag ",
                    original,
                    &format!(" is deprecated. Use “{preferred}” instead."),
                )));
            }
            return Ok(());
        }
        if literal.starts_with('-') {
            return Err(bad(NAME, "Language tag must not start with HYPHEN-MINUS."));
        }
        if literal.ends_with('-') {
            return Err(bad(NAME, "Language tag must not end with HYPHEN-MINUS."));
        }
        let subtags: Vec<&str> = literal.split('-').collect();
        for subtag in &subtags {
            match subtag.chars().count() {
                0 => return Err(bad(NAME, "Zero-length subtag.")),
                9.. => {
                    return Err(bad(NAME, "Subtags must not exceed 8 characters in length."));
                }
                _ => {}
            }
        }
        let mut i = 0;
        let mut subtag = subtags[0];
        // Moves to the next subtag, or accepts the tag when there is none.
        macro_rules! next {
            () => {{
                i += 1;
                if i == subtags.len() {
                    return Ok(());
                }
                subtag = subtags[i];
            }};
        }
        if subtag == "x" {
            return check_private_use(i, &subtags);
        }
        let len = subtag.len();
        if (len == 2 || len == 3) && is_lower_alpha(subtag) {
            if !is_language(d, subtag) {
                return Err(bad_literal(
                    NAME,
                    "The language subtag ",
                    subtag,
                    " is not a valid ISO language part of a language tag.",
                ));
            }
            if d.deprecated_lang.contains(subtag) {
                return Err(deprecated("language subtag", subtag, d));
            }
            next!();
        } else if len == 4 && is_lower_alpha(subtag) {
            return Err(bad_literal(
                NAME,
                "Found reserved language tag: ",
                subtag,
                ".",
            ));
        } else if len >= 5 && is_lower_alpha(subtag) {
            if !is_language(d, subtag) {
                return Err(bad_literal(
                    NAME,
                    "The language subtag ",
                    subtag,
                    " is not a valid IANA language part of a language tag.",
                ));
            }
            if d.deprecated_lang.contains(subtag) {
                return Err(deprecated("language subtag", subtag, d));
            }
            next!();
        } else {
            return Err(bad_literal(
                NAME,
                "The language subtag ",
                subtag,
                " is not a valid language subtag.",
            ));
        }
        if subtag == "x" {
            return check_private_use(i, &subtags);
        }
        if subtag.len() == 3 && is_lower_alpha(subtag) {
            if !d.extlangs.contains(subtag) {
                return Err(bad_literal(NAME, "Bad extlang subtag ", subtag, "."));
            }
            let prefix_ok = d.languages.contains(subtags[0])
                && d.prefix_by_extlang.get(subtag) == Some(&subtags[0]);
            if !prefix_ok {
                return Err(bad_literal(
                    NAME,
                    "Extlang subtag ",
                    subtag,
                    " has an incorrect prefix.",
                ));
            }
            next!();
        }
        if subtag == "x" {
            return check_private_use(i, &subtags);
        }
        if subtag.len() == 4 && is_lower_alpha(subtag) {
            let reserved = ("qaaa"..="qabx").contains(&subtag);
            if !d.scripts.contains(subtag) && !reserved {
                return Err(bad(NAME, "Bad script subtag."));
            }
            if d.deprecated.contains(subtag) {
                return Err(deprecated("script subtag", subtag, d));
            }
            if d.suppressed_script_by_language.get(subtags[0]) == Some(&subtag) {
                return Err(warning(bad(
                    NAME,
                    "IETF BCP 47 language tag should omit the default script for the language.",
                )));
            }
            next!();
        }
        let len = subtag.len();
        if (len == 3 && is_digits(subtag)) || (len == 2 && is_lower_alpha(subtag)) {
            if !is_region(d, subtag) {
                return Err(bad(NAME, "Bad region subtag."));
            }
            if d.deprecated.contains(subtag) {
                return Err(deprecated("region subtag", subtag, d));
            }
            next!();
        }
        loop {
            if subtag == "x" {
                return check_private_use(i, &subtags);
            }
            let len = subtag.len();
            if len == 1 && is_lower_alnum(subtag) {
                if subtag == "t" || subtag == "u" {
                    return Ok(());
                }
                return Err(bad_literal(NAME, "Unknown extension ", subtag, "."));
            } else if (len == 4 && subtag.as_bytes()[0].is_ascii_digit() && is_lower_alnum(subtag))
                || (len >= 5 && is_lower_alnum(subtag))
            {
                if !d.variants.contains(subtag) {
                    return Err(bad_literal(NAME, "Bad variant subtag ", subtag, "."));
                }
                if d.deprecated.contains(subtag) {
                    return Err(deprecated("variant subtag", subtag, d));
                }
                check_for_valid_prefix(d, subtag, &subtags, i)?;
            } else {
                return Err(bad_literal(
                    NAME,
                    "The subtag ",
                    subtag,
                    " does not match the format for any permissible subtag type.",
                ));
            }
            next!();
        }
    }
}

fn is_language(d: &LanguageData, subtag: &str) -> bool {
    d.languages.contains(subtag) || ("qaa"..="qtz").contains(&subtag)
}

fn is_region(d: &LanguageData, subtag: &str) -> bool {
    d.regions.contains(subtag)
        || subtag == "aa"
        || ("qm"..="qz").contains(&subtag)
        || ("xa"..="xz").contains(&subtag)
        || subtag == "zz"
}

fn check_private_use(i: usize, subtags: &[&str]) -> Result<(), DatatypeException> {
    if i + 1 == subtags.len() {
        return Err(bad(NAME, "No subtags in private use sequence."));
    }
    for subtag in &subtags[i + 1..] {
        if subtag.chars().count() < 2 {
            return Err(bad_literal(
                NAME,
                "Private use subtag ",
                *subtag,
                " is too short.",
            ));
        }
        if !is_lower_alnum(subtag) {
            return Err(bad_literal(
                NAME,
                "Bad character in private use subtag ",
                *subtag,
                ".",
            ));
        }
    }
    Ok(())
}

fn check_for_valid_prefix(
    d: &LanguageData,
    subtag: &str,
    subtags: &[&str],
    i: usize,
) -> Result<(), DatatypeException> {
    let Some(prefixes) = d.prefixes_by_variant.get(subtag) else {
        return Ok(());
    };
    let before = &subtags[..i];
    let mut recommended = Vec::new();
    for prefix in prefixes {
        for component in prefix {
            if !before.contains(component) {
                recommended.push(*component);
            }
        }
        if prefix.iter().all(|c| before.contains(c)) {
            return Ok(());
        }
    }
    if recommended.is_empty() {
        return Ok(());
    }
    let mut sb = String::new();
    if recommended.len() > 1 {
        sb.push_str(" one of ");
    }
    let mut count = recommended.len();
    for prefix in &recommended {
        if count != recommended.len() {
            sb.push_str(", ");
            if count == 1 {
                sb.push_str(" or ");
            }
        }
        sb.push('“');
        sb.push_str(prefix);
        sb.push('”');
        count -= 1;
    }
    Err(bad_literal(
        NAME,
        "Variant ",
        subtag,
        &format!(" lacks recommended prefix. Use {sb} instead."),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn result(s: &str) -> Option<(String, bool)> {
        Language
            .check(s)
            .err()
            .map(|e| (e.message.unwrap_or_default(), e.warning))
    }

    #[test]
    fn language_tags() {
        assert_eq!(result("en-US"), None);
        assert_eq!(result("zh-Hant-TW"), None);
        assert_eq!(result("x-klingon"), None);
        assert_eq!(
            result("mo"),
            Some((
                "Bad language tag: The language subtag “mo” is deprecated. Use “ro” instead."
                    .into(),
                true
            ))
        );
        assert_eq!(
            result("ja-Jpan"),
            Some((
                "Bad language tag: IETF BCP 47 language tag should omit the default script for the language.".into(),
                true
            ))
        );
        assert_eq!(
            result("en-abcdefghi"),
            Some((
                "Bad language tag: Subtags must not exceed 8 characters in length.".into(),
                false
            ))
        );
        assert_eq!(
            result("xx"),
            Some((
                "Bad language tag: The language subtag “xx” is not a valid ISO language part of a language tag.".into(),
                false
            ))
        );
    }
}
