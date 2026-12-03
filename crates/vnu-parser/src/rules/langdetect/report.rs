//! The warnings of Java `LanguageDetectingChecker`, from the `html` start tag and the
//! language detected in the collected text.

use super::locale::{display_name, language_of};
use vnu_core::VNuMessage;
use vnu_langdetect::{Detector, Language, NoFeatures};

/// Java leaves `java.util.Random` unseeded; a fixed seed keeps results repeatable.
const SEED: i64 = 0;
const MIN_PROBABILITY: f64 = 0.90;
/// Languages that `checkDirAttribute` expects `dir="rtl"` for (sorted).
const RTL_LANGS: [&str; 11] = [
    "ar", "azb", "ckb", "dv", "fa", "he", "pnb", "ps", "sd", "ug", "ur",
];
/// Detected language and declared languages that `checkLangAttribute` accepts.
const ACCEPTED_DECLARED: &[(&str, &[&str])] = &[
    ("tl", &["ceb", "ilo", "pag", "war"]),
    ("id", &["min"]),
    ("ms", &["min"]),
    ("hr", &["sr", "bs", "sh"]),
    ("sr", &["hr", "bs", "sh"]),
    ("bs", &["hr", "sr", "sh"]),
    ("de", &["bar", "gsw", "lb"]),
    ("el", &["grc"]),
    ("es", &["an", "ast"]),
    ("it", &["co", "pms", "vec", "lmo", "scn", "nap"]),
    ("rw", &["rn"]),
    ("mhr", &["chm", "mrj"]),
    ("mrj", &["chm", "mhr"]),
    ("ru", &["bg"]),
];

/// What the checker kept of the `html` start tag.
pub(super) struct HtmlStartTag<'a> {
    pub lang: Option<&'a str>,
    pub dir: Option<&'a str>,
    pub line: usize,
    pub col: usize,
}

impl HtmlStartTag<'_> {
    fn warning(&self, message: String) -> VNuMessage {
        VNuMessage::warning(message, self.line, self.col)
    }
}

/// The language and its English name as the messages give them.
struct Detected<'a> {
    tag: &'a str,
    code: String,
    name: &'a str,
    preferred: String,
}

/// `warnIfMissingLang`.
pub(super) fn missing_lang(html: Option<&HtmlStartTag>) -> Option<VNuMessage> {
    let html = html.filter(|html| html.lang.is_none())?;
    Some(html.warning(
        "Consider adding a “lang” attribute to the “html” start tag to declare the language of this document."
            .to_string(),
    ))
}

/// `detectLanguageAndCheckAgainstDeclaredLanguage`, for a document without a
/// `Content-Language` header or a URL.
pub(super) fn check_detected_language(html: &HtmlStartTag, text: &str) -> Vec<VNuMessage> {
    let declared = html.lang.map(language_of).unwrap_or_default();
    if matches!(declared.as_str(), "zxx" | "eo" | "la") {
        return vec![];
    }
    let mut detector = Detector::new();
    detector.append(&collapse_whitespace(text));
    let possibilities = match detector.probabilities(SEED) {
        Ok(possibilities) => possibilities,
        // Text without a single n-gram of a profile: Java catches this
        // `LangDetectException` in `endDocument` and gives no warning.
        Err(NoFeatures) => return vec![],
    };
    let Some(tag) = most_probable(html, &declared, &possibilities) else {
        return check_serbo_croatian(html, &declared).into_iter().collect();
    };
    if tag.is_empty() {
        return missing_lang(Some(html)).into_iter().collect();
    }
    if tag == "no" {
        return check_norwegian(html, &declared).into_iter().collect();
    }
    let detected = describe(tag);
    check_lang(html, &declared, &detected)
        .into_iter()
        .chain(check_dir(html, &detected))
        .collect()
}

/// Java `String.replaceAll("\\s+", " ")`: `\s` is ASCII whitespace only.
fn collapse_whitespace(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_space = false;
    for c in text.chars() {
        if matches!(c, ' ' | '\t' | '\n' | '\u{0B}' | '\u{0C}' | '\r') {
            if !in_space {
                out.push(' ');
            }
            in_space = true;
        } else {
            out.push(c);
            in_space = false;
        }
    }
    out
}

/// The language above `MIN_PROBABILITY`, or `""`; `None` when the text is
/// Croatian, Serbian or Bosnian and the declared language does not say which.
fn most_probable(
    html: &HtmlStartTag,
    declared: &str,
    possibilities: &[Language],
) -> Option<&'static str> {
    let mut detected = "";
    let mut possible: Vec<&str> = Vec::new();
    for possibility in possibilities {
        possible.push(possibility.tag);
        if possibility.prob > MIN_PROBABILITY {
            detected = possibility.tag;
        } else if is_serbo_croatian(&possible) {
            // Java also decides when the document has a URL, which it has not here.
            if html.lang.is_some() {
                detected = serbo_croatian_language(declared);
            }
            if detected == "sh" {
                return None;
            }
        }
    }
    Some(detected)
}

fn is_serbo_croatian(possible: &[&str]) -> bool {
    let has = |lang: &str| possible.contains(&lang);
    (has("hr") && (has("sr-latn") || has("bs")))
        || (has("sr-latn") && (has("hr") || has("bs")))
        || (has("bs") && (has("hr") || has("sr-latn")))
}

/// `getDetectedLanguageSerboCroatian`, without a top-level domain.
fn serbo_croatian_language(declared: &str) -> &'static str {
    match declared {
        "hr" => "hr",
        "sr" => "sr-latn",
        "bs" => "bs",
        _ => "sh",
    }
}

fn describe(tag: &'static str) -> Detected<'static> {
    let code = language_of(tag);
    let (name, preferred) = match tag {
        "zh-hans" => ("Simplified Chinese", "zh-hans"),
        "zh-hant" => ("Traditional Chinese", "zh-hant"),
        "mhr" => ("Meadow Mari", "mhr"),
        "mrj" => ("Hill Mari", "mrj"),
        "nah" => ("Nahuatl", "nah"),
        "pnb" => ("Western Panjabi", "pnb"),
        "sr-cyrl" | "sr-latn" => ("Serbian", "sr"),
        "uz-cyrl" | "uz-latn" => ("Uzbek", "uz"),
        "zxx" => ("Lorem ipsum text", "zxx"),
        _ => {
            let preferred = code.clone();
            return Detected {
                tag,
                code,
                name: display_name(tag),
                preferred,
            };
        }
    };
    Detected {
        tag,
        code,
        name,
        preferred: preferred.to_string(),
    }
}

/// `checkLangAttribute`.
fn check_lang(html: &HtmlStartTag, declared: &str, detected: &Detected) -> Option<VNuMessage> {
    let Some(lang) = html.lang else {
        return Some(html.warning(format!(
            "This document appears to be written in {}. Consider adding “lang=\"{}\"” (or variant) to the “html” start tag.",
            detected.name, detected.preferred
        )));
    };
    let lower_lang = lang.to_lowercase();
    let accepted = ACCEPTED_DECLARED
        .iter()
        .any(|(code, langs)| *code == detected.code && langs.contains(&declared));
    if accepted || (detected.code == "zh" && lower_lang == "yue") {
        return None;
    }
    if !zh_subtag_mismatch(detected.tag, &lower_lang) && declared == detected.code {
        return None;
    }
    Some(html.warning(format!(
        "This document appears to be written in {} but the “html” start tag has {}. Consider using “lang=\"{}\"” (or variant) instead.",
        detected.name,
        att_value_expr("lang", lang),
        detected.preferred
    )))
}

/// `checkDirAttribute`.
fn check_dir(html: &HtmlStartTag, detected: &Detected) -> Option<VNuMessage> {
    if RTL_LANGS.binary_search(&detected.code.as_str()).is_err() {
        return None;
    }
    match html.dir {
        None => Some(html.warning(format!(
            "This document appears to be written in {}. Consider adding “dir=\"rtl\"” to the “html” start tag.",
            detected.name
        ))),
        Some(dir) if dir != "rtl" => Some(html.warning(format!(
            "This document appears to be written in {} but the “html” start tag has {}. Consider using “dir=\"rtl\"” instead.",
            detected.name,
            att_value_expr("dir", dir)
        ))),
        Some(_) => None,
    }
}

/// `checkLangAttributeSerboCroatian`.
fn check_serbo_croatian(html: &HtmlStartTag, declared: &str) -> Option<VNuMessage> {
    let Some(lang) = html.lang else {
        return Some(html.warning(
            "This document appears to be written in either Croatian, Serbian, or Bosnian. Consider adding either “lang=\"hr\"”, “lang=\"sr\"”, or “lang=\"bs\"” to the “html” start tag."
                .to_string(),
        ));
    };
    if matches!(declared, "hr" | "sr" | "bs") {
        return None;
    }
    Some(html.warning(format!(
        "This document appears to be written in either Croatian, Serbian, or Bosnian, but the “html” start tag has {}. Consider using either “lang=\"hr\"”, “lang=\"sr\"”, or “lang=\"bs\"” instead.",
        att_value_expr("lang", &lang.to_lowercase())
    )))
}

/// `checkLangAttributeNorwegian`.
fn check_norwegian(html: &HtmlStartTag, declared: &str) -> Option<VNuMessage> {
    let Some(lang) = html.lang else {
        return Some(html.warning(
            "This document appears to be written in Norwegian Consider adding either “lang=\"nn\"” or “lang=\"nb\"” (or variant) to the “html” start tag."
                .to_string(),
        ));
    };
    if matches!(declared, "no" | "nn" | "nb") {
        return None;
    }
    Some(html.warning(format!(
        "This document appears to be written in Norwegian, but the “html” start tag has {}. Consider using either “lang=\"nn\"” or “lang=\"nb\"” (or variant) instead.",
        att_value_expr("lang", &lang.to_lowercase())
    )))
}

fn zh_subtag_mismatch(expected: &str, declared: &str) -> bool {
    (expected == "zh-hans" && (declared.contains("zh-tw") || declared.contains("zh-hant")))
        || (expected == "zh-hant" && (declared.contains("zh-cn") || declared.contains("zh-hans")))
}

/// `getAttValueExpr`.
fn att_value_expr(name: &str, value: &str) -> String {
    if value.is_empty() {
        format!("an empty “{name}” attribute")
    } else {
        format!("“{name}=\"{value}\"”")
    }
}
