//! The `:lang()` tag check: `new Locale.Builder().setLanguageTag(tag)`
//! followed by `getISO3Language()`, as the JDK does them. A tag fails when it
//! is not well-formed BCP 47, or when its language is a two-letter code that
//! has no ISO 639-2 equivalent.

/// `LanguageTag.LEGACY` (grandfathered tags), lowercase. Each maps to a
/// well-formed tag with a known language, so a match is valid.
const LEGACY: &[&str] = &[
    "art-lojban",
    "cel-gaulish",
    "en-gb-oed",
    "i-ami",
    "i-bnn",
    "i-default",
    "i-enochian",
    "i-hak",
    "i-klingon",
    "i-lux",
    "i-mingo",
    "i-navajo",
    "i-pwn",
    "i-tao",
    "i-tay",
    "i-tsu",
    "no-bok",
    "no-nyn",
    "sgn-be-fr",
    "sgn-be-nl",
    "sgn-ch-de",
    "zh-guoyu",
    "zh-hakka",
    "zh-min",
    "zh-min-nan",
    "zh-xiang",
];

/// The two-letter codes `LocaleISOData.isoLanguageTable` knows.
const ISO639_1: &str = "aa ab ae af ak am an ar as av ay az ba be bg bh bi bm bn bo br bs ca ce \
ch co cr cs cu cv cy da de dv dz ee el en eo es et eu fa ff fi fj fo fr fy ga gd gl gn gu gv ha \
he hi ho hr ht hu hy hz ia id ie ig ii ik in io is it iu iw ja ji jv ka kg ki kj kk kl km kn ko \
kr ks ku kv kw ky la lb lg li ln lo lt lu lv mg mh mi mk ml mn mo mr ms mt my na nb nd ne ng nl \
nn no nr nv ny oc oj om or os pa pi pl ps pt qu rm rn ro ru rw sa sc sd se sg si sk sl sm sn so \
sq sr ss st su sv sw ta te tg th ti tk tl tn to tr ts tt tw ty ug uk ur uz ve vi vo wa wo xh yi \
yo za zh zu";

fn is_alpha(s: &str, min: usize, max: usize) -> bool {
    (min..=max).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphabetic())
}

fn is_alnum(s: &str, min: usize, max: usize) -> bool {
    (min..=max).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric())
}

fn is_variant(s: &str) -> bool {
    is_alnum(s, 5, 8) || (is_alnum(s, 4, 4) && s.as_bytes()[0].is_ascii_digit())
}

fn is_region(s: &str) -> bool {
    is_alpha(s, 2, 2) || (s.len() == 3 && s.bytes().all(|b| b.is_ascii_digit()))
}

/// Whether `tag` passes the JDK's `Locale.Builder.setLanguageTag` and
/// `getISO3Language`.
pub(super) fn is_valid_language_tag(tag: &str) -> bool {
    if tag.is_empty() || LEGACY.contains(&tag.to_ascii_lowercase().as_str()) {
        return true;
    }
    let subtags: Vec<&str> = tag.split('-').collect();
    let mut i = 0;
    let mut language = "";
    if is_alpha(subtags[0], 2, 8) {
        language = subtags[0];
        i = 1;
        let mut extlangs = 0;
        while extlangs < 3 && i < subtags.len() && is_alpha(subtags[i], 3, 3) {
            if extlangs == 0 {
                language = subtags[i];
            }
            extlangs += 1;
            i += 1;
        }
        if i < subtags.len() && is_alpha(subtags[i], 4, 4) {
            i += 1;
        }
        if i < subtags.len() && is_region(subtags[i]) {
            i += 1;
        }
        while i < subtags.len() && is_variant(subtags[i]) {
            i += 1;
        }
        while i < subtags.len()
            && is_alpha(subtags[i], 1, 1)
            && !subtags[i].eq_ignore_ascii_case("x")
        {
            i += 1;
            let start = i;
            while i < subtags.len() && is_alnum(subtags[i], 2, 8) {
                i += 1;
            }
            if i == start {
                return false;
            }
        }
    }
    if i < subtags.len() && subtags[i].eq_ignore_ascii_case("x") {
        i += 1;
        let start = i;
        while i < subtags.len() && is_alnum(subtags[i], 1, 8) {
            i += 1;
        }
        if i == start {
            return false;
        }
    }
    if i < subtags.len() {
        return false;
    }
    let language = language.to_ascii_lowercase();
    match language.len() {
        0 | 3 => true,
        2 => ISO639_1.split(' ').any(|c| c == language),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::is_valid_language_tag as ok;

    #[test]
    fn checks_tags_like_the_jdk() {
        for tag in [
            "",
            "en",
            "EN-us",
            "zh-Hant-TW",
            "de-1996",
            "x-foo",
            "i-klingon",
            "und",
        ] {
            assert!(ok(tag), "{tag}");
        }
        for tag in ["en-", "e", "en_US", "xx", "english", "en-a", "x", "1en"] {
            assert!(!ok(tag), "{tag}");
        }
    }
}
