//! Java `LanguageDetectingChecker`: collects the body text of a document and the `lang`
//! and `dir` of its `html` start tag, then compares the language detected in the text
//! with them.

mod locale;
mod locale_tables;
mod report;

use crate::context::{ElementContext, ValidationContext};
use crate::rule::Rule;
use crate::rules::aria::implicit_role::{is_html_ancestor, is_html_element};
use crate::schema::is_void_element;
use report::HtmlStartTag;
use vnu_core::VNuMessage;

/// Text in these elements is not used to detect the language (sorted, as Java
/// searches it with `Arrays.binarySearch`).
const SKIP_NAMES: [&str; 17] = [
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
/// Text stops being collected at this many counted characters.
const MAX_CHARS: usize = 30720;
/// The language is detected only from this many counted characters on.
const MIN_CHARS: usize = 1024;

#[derive(Default)]
pub struct LangDetectRule {
    /// Java's `nu.validator.checker.enableLangDetection`: without it only the
    /// missing `lang` warning is given.
    detect: bool,
    /// `htmlStartTagLocator`, set with `hasHtmlElement`.
    html_start: Option<(usize, usize)>,
    /// The value of the last `lang` attribute of an `html` start tag.
    lang: Option<String>,
    /// The value of the last `dir` attribute of an `html` start tag.
    dir: Option<String>,
    in_body: bool,
    open_in_different_lang: usize,
    open_with_skip_name: usize,
    /// `nonWhitespaceCharacterCount`, in UTF-16 units.
    counted: usize,
    element_content: String,
    document_content: String,
}

impl LangDetectRule {
    pub fn new(detect: bool) -> Self {
        LangDetectRule {
            detect,
            ..Self::default()
        }
    }

    fn should_append(&self) -> bool {
        self.in_body
            && self.open_with_skip_name < 1
            && self.open_in_different_lang < 1
            && self.counted < MAX_CHARS
    }

    fn start_html_element(&mut self, ctx: &ValidationContext, tag: &ElementContext) {
        let name = tag.name.as_str();
        if is_skip_name(name) {
            self.open_with_skip_name += 1;
            return;
        }
        if name == "html" {
            self.html_start = Some((tag.line, tag.col));
            for (attr, value) in tag.attrs.iter() {
                match local_name(ctx, attr) {
                    "lang" => self.lang = Some(value.clone()),
                    "dir" => self.dir = Some(value.clone()),
                    _ => {}
                }
            }
        } else if name == "body" {
            self.in_body = true;
        } else if self.in_body {
            if self.open_in_different_lang > 0 {
                self.open_in_different_lang += 1;
            } else {
                let html_lang = self.lang.as_deref().unwrap_or("");
                let different = tag
                    .attrs
                    .iter()
                    .filter(|(attr, value)| {
                        local_name(ctx, attr) == "lang"
                            && !html_lang.is_empty()
                            && html_lang != value
                    })
                    .count();
                self.open_in_different_lang += different;
            }
        }
    }

    fn end_element(&mut self, html: bool, name: &str) {
        if !html {
            self.element_content.clear();
            return;
        }
        let skip_name = is_skip_name(name);
        if !skip_name && self.counted < MAX_CHARS {
            self.document_content.push_str(&self.element_content);
            self.element_content.clear();
        }
        if name == "body" {
            self.in_body = false;
            self.open_with_skip_name = 0;
        }
        if self.open_in_different_lang > 0 {
            self.open_in_different_lang -= 1;
        } else if skip_name {
            self.element_content.clear();
            self.open_with_skip_name = self.open_with_skip_name.saturating_sub(1);
        }
    }
}

fn is_skip_name(name: &str) -> bool {
    SKIP_NAMES.binary_search(&name).is_ok()
}

/// The SAX local name of an attribute: XHTML takes `xml:lang` as `lang` in the XML
/// namespace, while the HTML parser keeps `xml:lang` on HTML elements as one name.
fn local_name<'a>(ctx: &ValidationContext, attr: &'a str) -> &'a str {
    if ctx.is_xhtml {
        attr.rsplit(':').next().unwrap_or(attr)
    } else {
        attr
    }
}

impl Rule for LangDetectRule {
    fn name(&self) -> &'static str {
        "langdetect"
    }

    fn reset(&mut self) {
        *self = Self::new(self.detect);
    }

    fn on_start_tag(&mut self, ctx: &ValidationContext, tag: &ElementContext) -> Vec<VNuMessage> {
        if !is_html_element(ctx, tag) {
            return vec![];
        }
        self.start_html_element(ctx, tag);
        // An XML parser ends a void element at once; XHTML dispatch never ends it.
        if ctx.is_xhtml && is_void_element(&tag.name) {
            self.end_element(true, &tag.name);
        }
        vec![]
    }

    fn on_end_tag(
        &mut self,
        ctx: &ValidationContext,
        name: &str,
        _line: usize,
        _col: usize,
    ) -> Vec<VNuMessage> {
        let open = &ctx.open_elements;
        let html = !open.is_empty() && is_html_ancestor(open, open.len() - 1);
        self.end_element(html, name);
        vec![]
    }

    fn handles_character_tokens(&self) -> bool {
        true
    }

    fn interested_in_characters(&self, _ctx: &ValidationContext) -> bool {
        true
    }

    fn on_characters(
        &mut self,
        _ctx: &ValidationContext,
        text: &str,
        _line: usize,
        _col: usize,
    ) -> Vec<VNuMessage> {
        if self.should_append() {
            self.element_content.push_str(text);
            let units: usize = text
                .chars()
                .filter(|c| !matches!(c, ' ' | '\t' | '\r' | '\n' | '#' | '0'..='9'))
                .map(char::len_utf16)
                .sum();
            // Java counts unit by unit while it still appends.
            self.counted = (self.counted + units).min(MAX_CHARS);
        }
        vec![]
    }

    fn on_finish(&mut self, _ctx: &ValidationContext) -> Vec<VNuMessage> {
        let html = self.html_start.map(|(line, col)| HtmlStartTag {
            lang: self.lang.as_deref(),
            dir: self.dir.as_deref(),
            line,
            col,
        });
        match html {
            Some(html) if self.detect && self.counted >= MIN_CHARS => {
                report::check_detected_language(&html, &self.document_content)
            }
            _ => report::missing_lang(html.as_ref()).into_iter().collect(),
        }
    }
}

#[cfg(test)]
mod tests;
