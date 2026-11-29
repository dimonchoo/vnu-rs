use crate::context::{ElementContext, ValidationContext};
use crate::rule::Rule;
use unicode_normalization::{IsNormalized, UnicodeNormalization, is_nfc_quick};
use vnu_core::VNuMessage;

const MAX_AGGREGATED_BYTES: usize = 64 * 1024;
const MAX_AGGREGATED_RUNS: usize = 256;

/// Java `LanguageDetectingChecker`: text in these elements is not used to detect the language.
const SKIP_NAMES: &[&str] = &[
    "a",
    "button",
    "details",
    "figcaption",
    "form",
    "li",
    "nav",
    "pre",
    "script",
    "select",
    "span",
    "style",
    "summary",
    "td",
    "textarea",
    "th",
    "tr",
];
/// Java detects the language only from this many non-whitespace characters on.
const MIN_CHARS: usize = 1024;

#[derive(Default)]
pub struct LangDetectRule {
    html_lang: Option<String>,
    html_dir: Option<String>,
    total_non_ascii_bytes: usize,
    aggregated_runs: Vec<(String, usize, usize)>,
    non_whitespace_count: usize,
    hebrew_count: usize,
    japanese_count: usize,
    chinese_count: usize,
}

impl Rule for LangDetectRule {
    fn name(&self) -> &'static str {
        "langdetect"
    }

    fn reset(&mut self) {
        self.html_lang = None;
        self.html_dir = None;
        self.total_non_ascii_bytes = 0;
        self.aggregated_runs.clear();
        self.non_whitespace_count = 0;
        self.hebrew_count = 0;
        self.japanese_count = 0;
        self.chinese_count = 0;
    }

    fn handles_character_tokens(&self) -> bool {
        true
    }

    fn interested_in_characters(&self, ctx: &ValidationContext) -> bool {
        !ctx.is_descendant_of("pre")
            && !ctx.is_descendant_of("script")
            && !ctx.is_descendant_of("style")
    }

    fn on_characters(
        &mut self,
        ctx: &ValidationContext,
        text: &str,
        line: usize,
        col: usize,
    ) -> Vec<VNuMessage> {
        self.count_for_detection(ctx, text);

        // Fast-path: Skip pure ASCII
        if !text.as_bytes().iter().any(|&b| b >= 0x80) {
            return vec![];
        }

        // Defer expensive Unicode inspection & NFC checking to on_finish
        if self.total_non_ascii_bytes < MAX_AGGREGATED_BYTES
            && self.aggregated_runs.len() < MAX_AGGREGATED_RUNS
        {
            self.total_non_ascii_bytes += text.len();
            self.aggregated_runs.push((text.to_string(), line, col));
        }

        vec![]
    }

    fn interested_in_start_tag(&self, tag: &ElementContext) -> bool {
        tag.name.eq_ignore_ascii_case("html")
    }

    fn on_start_tag(&mut self, _ctx: &ValidationContext, tag: &ElementContext) -> Vec<VNuMessage> {
        if tag.name.eq_ignore_ascii_case("html") {
            self.html_lang = tag.get_attr("lang").map(|s| s.to_string());
            self.html_dir = tag.get_attr("dir").map(|s| s.to_string());
        }
        vec![]
    }

    fn on_finish(&mut self, _ctx: &ValidationContext) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        let enough_text = self.non_whitespace_count >= MIN_CHARS;
        let hebrew_count = if enough_text { self.hebrew_count } else { 0 };
        let japanese_count = if enough_text { self.japanese_count } else { 0 };
        let chinese_count = if enough_text { self.chinese_count } else { 0 };

        for (text, line, col) in &self.aggregated_runs {
            // Generic Unicode Normalization Form C (NFC) check (capped to 5 warnings)
            if msgs.len() < 5 && is_nfc_quick(text.chars()) != IsNormalized::Yes {
                let nfc: String = text.nfc().collect();
                if *text != nfc {
                    let nfc_display = if nfc.ends_with(" ?") {
                        format!("{} ", nfc.trim_end_matches('?').trim_end())
                    } else {
                        nfc
                    };
                    msgs.push(VNuMessage::warning(
                        format!(
                            "Text run is not in Unicode Normalization Form C. Should instead be “{}”. (Copy and paste that into your source document to replace the un-normalized text.)",
                            nfc_display
                        ),
                        *line,
                        *col,
                    ));
                }
            }
        }

        // Lang and Dir detection
        if hebrew_count > 50 && hebrew_count > chinese_count {
            if self.html_dir.as_deref() == Some("ltr") && self.html_lang.as_deref() == Some("he") {
                msgs.push(VNuMessage::warning(
                    "This document appears to be written in Hebrew but the “html” start tag has “dir=\"ltr\"”. Consider using “dir=\"rtl\"” instead.",
                    1,
                    1,
                ));
            } else if let Some(ref lang) = self.html_lang {
                if lang != "he" {
                    msgs.push(VNuMessage::warning(
                        format!(
                            "This document appears to be written in Hebrew but the “html” start tag has “lang=\"{}\"”. Consider using “lang=\"he\"” (or variant) instead.",
                            lang
                        ),
                        1,
                        1,
                    ));
                }
            }
        } else if japanese_count > 50 {
            if self.html_lang.as_deref() == Some("en") {
                msgs.push(VNuMessage::warning(
                    "This document appears to be written in Japanese but the “html” start tag has “lang=\"en\"”. Consider using “lang=\"ja\"” (or variant) instead.",
                    1,
                    1,
                ));
            }
        } else if chinese_count > 50 {
            if let Some(ref lang) = self.html_lang {
                if lang == "en" || lang == "he" {
                    msgs.push(VNuMessage::warning(
                        format!(
                            "This document appears to be written in Traditional Chinese but the “html” start tag has “lang=\"{}\"”. Consider using “lang=\"zh-hant\"” (or variant) instead.",
                            lang
                        ),
                        1,
                        1,
                    ));
                }
            }
        }

        msgs
    }
}

impl LangDetectRule {
    /// Java collects body text outside `SKIP_NAMES` and outside elements in another
    /// language. Text in SVG or MathML counts toward `MIN_CHARS` but is not detected.
    fn count_for_detection(&mut self, ctx: &ValidationContext, text: &str) {
        let html_lang = self.html_lang.as_deref().unwrap_or("");
        let mut in_body = false;
        let mut foreign = false;
        for elem in ctx.open_elements.iter() {
            let name = elem.name.as_str();
            if name.eq_ignore_ascii_case("body") {
                in_body = true;
                continue;
            }
            if !in_body {
                continue;
            }
            if SKIP_NAMES
                .iter()
                .any(|skip| name.eq_ignore_ascii_case(skip))
            {
                return;
            }
            if !html_lang.is_empty() && elem.get_attr("lang").is_some_and(|lang| lang != html_lang)
            {
                return;
            }
            if name.eq_ignore_ascii_case("svg") || name.eq_ignore_ascii_case("math") {
                foreign = true;
            }
        }
        if !in_body {
            return;
        }
        for c in text.chars() {
            if matches!(c, ' ' | '\t' | '\r' | '\n' | '#' | '0'..='9') {
                continue;
            }
            self.non_whitespace_count += c.len_utf16();
            if foreign {
                continue;
            }
            match c {
                '\u{0590}'..='\u{05FF}' => self.hebrew_count += 1,
                '\u{3040}'..='\u{309F}' => self.japanese_count += 1,
                '\u{4E00}'..='\u{9FFF}' => self.chinese_count += 1,
                _ => {}
            }
        }
    }
}
