use crate::engine::ValidatorEngine;

const MISSING_LANG: &str = "Consider adding a “lang” attribute to the “html” start tag \
    to declare the language of this document.";
const ENGLISH_MISSING: &str = "This document appears to be written in English. \
    Consider adding “lang=\"en\"” (or variant) to the “html” start tag.";
const ENGLISH_NOT_FR: &str = "This document appears to be written in English but the \
    “html” start tag has “lang=\"FR\"”. Consider using “lang=\"en\"” (or variant) instead.";

const ENGLISH: &str = "The quick brown fox jumps over the lazy dog while the farmer watches \
    from the porch of his old house, thinking about the harvest that will come in autumn \
    and the long winter that follows it every year in this quiet part of the country. ";

fn warnings(html: &str) -> Vec<String> {
    ValidatorEngine::default()
        .validate(html)
        .messages
        .into_iter()
        .filter(|message| message.message.contains("lang") || message.message.contains("dir"))
        .map(|message| message.message)
        .collect()
}

fn page(html_attrs: &str, body: &str) -> String {
    format!(
        "<!DOCTYPE html><html{html_attrs}><head><title>T</title></head><body>{body}</body></html>"
    )
}

#[test]
fn short_text_only_needs_a_lang() {
    assert_eq!(warnings(&page("", "<p>Hello</p>")), [MISSING_LANG]);
    assert!(warnings(&page(" lang=en", "<p>Hello</p>")).is_empty());
}

#[test]
fn names_the_detected_language() {
    let body = format!("<p>{}</p>", ENGLISH.repeat(6));
    assert_eq!(warnings(&page("", &body)), [ENGLISH_MISSING]);
    assert_eq!(warnings(&page(" lang=FR", &body)), [ENGLISH_NOT_FR]);
    assert!(warnings(&page(" lang=en-GB", &body)).is_empty());
}

#[test]
fn skips_text_in_links_and_other_languages() {
    let in_links = format!("<p><a href=x>{}</a></p>", ENGLISH.repeat(6));
    assert!(warnings(&page(" lang=fr", &in_links)).is_empty());
    let other_lang = format!("<p lang=en>{}</p>", ENGLISH.repeat(6));
    assert!(warnings(&page(" lang=fr", &other_lang)).is_empty());
}

#[test]
fn without_detection_only_needs_a_lang() {
    let body = format!("<p>{}</p>", ENGLISH.repeat(6));
    let mut engine = ValidatorEngine::with_options(false);
    let messages: Vec<String> = engine
        .validate(&page(" lang=fr", &body))
        .messages
        .into_iter()
        .map(|message| message.message)
        .filter(|message| message.contains("appears to be written"))
        .collect();
    assert!(messages.is_empty(), "{messages:?}");
}
