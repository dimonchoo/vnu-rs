pub mod attribute_normalization;
pub mod dispatch;
pub mod highlight;
pub mod html_stack;
pub mod read_buffers;
pub mod scan_policy;
pub mod sink_adapter;
pub mod stack_policy;
pub mod tag_column;
pub mod tag_locator;
pub mod tree_adapter;
mod xml_driver;

use self::dispatch::StreamingValidator;
use self::highlight::{apply_highlight, apply_range_highlight};
use self::read_buffers::{Transport, buffer_ends};
use self::sink_adapter::StreamingSink;
use crate::context::LineIndex;
use crate::rule::Rule;
use crate::rules::style::css_validator::CssValidator;
use crate::rules::{default_rules, rules_with_options};
use crate::schema::relaxng::SchemaValidator;
use html5ever::tokenizer::{BufferQueue, Tokenizer, TokenizerOpts, TokenizerResult};
use std::cell::RefCell;
use vnu_core::{VNuMessage, VNuReport};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckMode {
    Html,
    /// XHTML (`.xhtml`, `application/xhtml+xml`): Java parses it with an XML parser.
    Xhtml,
    Css,
    Svg,
}

impl CheckMode {
    /// XHTML and SVG: Java checks them with an XML parser, which decodes the bytes.
    pub fn is_xml(self) -> bool {
        matches!(self, CheckMode::Xhtml | CheckMode::Svg)
    }
}

pub struct ValidatorEngine {
    rules: Vec<Box<dyn Rule>>,
    char_rule_indices: Vec<usize>,
    stray_rule_indices: Vec<usize>,
    line_index: LineIndex,
    /// Kept between documents: its derivative memos are a cache.
    schema: Option<SchemaValidator>,
    /// See [`Self::with_html_wording`].
    html_wording: bool,
}

impl Default for ValidatorEngine {
    fn default() -> Self {
        Self::new(default_rules())
    }
}

impl ValidatorEngine {
    pub fn with_options(enable_langdetect: bool) -> Self {
        Self::new(rules_with_options(enable_langdetect))
    }

    pub fn new(rules: Vec<Box<dyn Rule>>) -> Self {
        let char_rule_indices = rules
            .iter()
            .enumerate()
            .filter(|(_, r)| r.handles_character_tokens())
            .map(|(i, _)| i)
            .collect();
        let stray_rule_indices = rules
            .iter()
            .enumerate()
            .filter(|(_, r)| r.handles_stray_end_tags())
            .map(|(i, _)| i)
            .collect();
        Self {
            rules,
            char_rule_indices,
            stray_rule_indices,
            line_index: LineIndex::default(),
            schema: None,
            html_wording: false,
        }
    }

    /// Reports XHTML and SVG schema messages in HTML wording, with no namespace
    /// labels, as upstream's TestRunner reads them (`getDisplayMessage`).
    pub fn with_html_wording(mut self, html_wording: bool) -> Self {
        self.html_wording = html_wording;
        self
    }

    pub fn validate_as(&mut self, text: &str, mode: CheckMode) -> VNuReport {
        self.validate_as_via(text, mode, Transport::File)
    }

    /// Like [`Self::validate_as`], for a document that Java would have read
    /// through `transport`: its read buffers cut text where Java's would.
    pub fn validate_as_via(
        &mut self,
        text: &str,
        mode: CheckMode,
        transport: Transport,
    ) -> VNuReport {
        match mode {
            CheckMode::Html => self.validate_document(text, false, buffer_ends(text, transport)),
            CheckMode::Xhtml => self.validate_xml(text.as_bytes(), None, true),
            CheckMode::Css => {
                self.line_index.reset(text);
                let mut report = VNuReport::new();
                report.messages = CssValidator::validate_stylesheet(text, &self.line_index);
                self.attach_extracts(text, &mut report.messages);
                report
            }
            CheckMode::Svg => self.validate_xml(text.as_bytes(), None, false),
        }
    }

    /// Like [`Self::validate_as_via`], for raw bytes. The XML parser decodes XHTML and
    /// SVG (`charset` first); other modes read the bytes as UTF-8, replacing invalid
    /// sequences.
    pub fn validate_bytes_via(
        &mut self,
        bytes: &[u8],
        charset: Option<&str>,
        mode: CheckMode,
        transport: Transport,
    ) -> VNuReport {
        if mode.is_xml() {
            self.validate_xml(bytes, charset, mode == CheckMode::Xhtml)
        } else {
            self.validate_as_via(&String::from_utf8_lossy(bytes), mode, transport)
        }
    }

    pub fn validate(&mut self, html: &str) -> VNuReport {
        self.validate_as(html, CheckMode::Html)
    }

    /// `buffer_ends`: where Java's read buffers end, see [`read_buffers`].
    fn validate_document(&mut self, html: &str, xhtml: bool, buffer_ends: Vec<usize>) -> VNuReport {
        let mut report = VNuReport::new();
        self.line_index.reset(html);

        for r in &mut self.rules {
            r.reset();
        }

        // Take rules and cached indices temporarily for streaming validation
        let active_rules = std::mem::take(&mut self.rules);
        let char_indices = std::mem::take(&mut self.char_rule_indices);
        let stray_indices = std::mem::take(&mut self.stray_rule_indices);
        let sink = StreamingSink {
            inner: RefCell::new(
                StreamingValidator::with_indices(
                    html,
                    active_rules,
                    &self.line_index,
                    char_indices,
                    stray_indices,
                    self.schema.take().unwrap_or_default(),
                    xhtml,
                    buffer_ends,
                )
                .with_html_wording(self.html_wording),
            ),
        };

        let tok = Tokenizer::new(sink, TokenizerOpts::default());
        let input = BufferQueue::default();
        input.push_back(html.into());

        let is_script_step = matches!(tok.feed(&input), TokenizerResult::Script(_));
        tok.end();

        // Reclaim rules, cached indices, and messages
        let mut inner = tok.sink.inner.into_inner();
        let char_indices = std::mem::take(&mut inner.char_rule_indices);
        let stray_indices = std::mem::take(&mut inner.stray_rule_indices);
        let halted_at = inner.halted_at();
        let (_ctx, rules, messages, mut scan_policy, schema) = inner.finish();
        self.schema = Some(schema);
        scan_policy
            .tracker
            .check_raw_script_step(is_script_step, html);

        self.rules = rules;
        self.char_rule_indices = char_indices;
        self.stray_rule_indices = stray_indices;
        report.messages.extend(messages);

        // Java stops at "Cannot recover after last error": nothing after that token
        // is reported, tokenizer errors included.
        scan_policy.maybe_scan(
            &html[..halted_at.unwrap_or(html.len())],
            &self.line_index,
            &mut report.messages,
        );
        self.attach_extracts(html, &mut report.messages);
        report
    }

    /// A document Java reads with its XML parser: XHTML (`xhtml`) or SVG.
    /// `charset` is the Content-Type's, which wins over the document's own.
    pub fn validate_xml(&mut self, bytes: &[u8], charset: Option<&str>, xhtml: bool) -> VNuReport {
        let collected = xml_driver::Collected::parse(bytes, charset);
        let text = collected.text();
        self.line_index.reset(&text);
        for r in &mut self.rules {
            r.reset();
        }
        let options = xml_driver::XmlOptions {
            xhtml,
            html_wording: self.html_wording,
        };
        let mut report = VNuReport::new();
        report.messages = xml_driver::XmlDriver::new(
            &text,
            &self.line_index,
            &mut self.rules,
            &self.char_rule_indices,
            options,
        )
        .run(&collected);
        // The driver gives Java's ranges: no search of the line moves them.
        self.attach_extracts_with(&text, &mut report.messages, |_, extract, msg| {
            apply_range_highlight(extract, msg)
        });
        report
    }

    fn attach_extracts(&self, source: &str, messages: &mut [VNuMessage]) {
        self.attach_extracts_with(source, messages, apply_highlight);
    }

    /// `highlight` gets the message's line, the extract and the message.
    fn attach_extracts_with(
        &self,
        source: &str,
        messages: &mut [VNuMessage],
        highlight: fn(&str, &str, &mut VNuMessage),
    ) {
        for msg in messages {
            if let Some(l) = msg.last_line {
                let snippet = self.line_index.line_snippet(source, l);
                if !snippet.is_empty() {
                    if snippet.len() <= 512 {
                        let truncated = truncate_snippet(snippet, 120);
                        highlight(snippet, truncated, msg);
                        msg.extract = Some(truncated.to_string());
                    } else {
                        // Highlighting searches for the first match on the line, which is
                        // the wrong tag when a minified line has many copies. Keep the
                        // column from the tag cursor and show the bytes around it.
                        let column = msg.first_column.unwrap_or(1);
                        msg.extract = Some(window_around(snippet, column));
                    }
                }
            }
        }
    }
}

/// Moves a rule's `found` messages to the end of `messages`. Most rule calls
/// find nothing, and skipping those spares a copy call and a drop per rule.
pub(crate) fn append_messages(messages: &mut Vec<VNuMessage>, found: Vec<VNuMessage>) {
    if !found.is_empty() {
        messages.extend(found);
    }
}

fn truncate_snippet(snippet: &str, max_bytes: usize) -> &str {
    if snippet.len() <= max_bytes {
        return snippet;
    }
    let mut end = max_bytes;
    while end > 0 && !snippet.is_char_boundary(end) {
        end -= 1;
    }
    &snippet[..end]
}

fn window_around(snippet: &str, column: usize) -> String {
    let center = column.saturating_sub(1).min(snippet.len());
    let mut start = center.saturating_sub(40);
    while start > 0 && !snippet.is_char_boundary(start) {
        start -= 1;
    }
    let mut end = (center + 80).min(snippet.len());
    while end < snippet.len() && !snippet.is_char_boundary(end) {
        end += 1;
    }
    snippet[start..end].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn css_mode_does_not_parse_the_file_as_html() {
        let mut engine = ValidatorEngine::default();
        let report = engine.validate_as("p { colr: red; }\n", CheckMode::Css);
        assert!(
            report
                .messages
                .iter()
                .any(|msg| msg.message.contains("colr"))
        );
        assert!(
            report
                .messages
                .iter()
                .all(|msg| !msg.message.contains("doctype"))
        );
    }

    /// (first line, first column, last line, last column) of the first message
    /// containing `needle`; the expected values are Java v.Nu's.
    fn range(report: &VNuReport, needle: &str) -> (Option<usize>, Option<usize>, usize, usize) {
        let msg = report
            .messages
            .iter()
            .find(|msg| msg.message.contains(needle))
            .unwrap_or_else(|| panic!("no message with {needle}: {:?}", report.messages));
        (
            msg.first_line,
            msg.first_column,
            msg.last_line.unwrap(),
            msg.last_column.unwrap(),
        )
    }

    #[test]
    fn messages_get_java_source_ranges() {
        let html = include_str!("../../../vnu-oracle/corpus/message_ranges.html");
        let report = ValidatorEngine::default().validate(html);
        assert_eq!(range(&report, "Style rule “p”"), (Some(5), None, 5, 12));
        assert_eq!(
            range(&report, "Style rule “.é-note, a”"),
            (Some(6), Some(3), 7, 3)
        );
        assert_eq!(range(&report, "Bad value “x”"), (Some(9), Some(3), 11, 14));
        assert_eq!(
            range(&report, "“alt” attribute"),
            (Some(9), Some(3), 11, 14)
        );
    }

    #[test]
    fn svg_mode_reports_a_root_with_no_namespace_only() {
        let mut engine = ValidatorEngine::default();
        let report = engine.validate_as("<html><body></p></body></html>", CheckMode::Svg);
        let texts: Vec<&str> = report.messages.iter().map(|m| m.message.as_str()).collect();
        assert_eq!(
            texts,
            ["XML document with no namespace; cannot determine any schema to use for validation."]
        );
    }

    #[test]
    fn svg_mode_accepts_an_svg_root() {
        let mut engine = ValidatorEngine::default();
        let report = engine.validate_as(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 10 10\"></svg>",
            CheckMode::Svg,
        );
        assert!(report.is_valid(), "{:?}", report.messages);
        assert!(
            report
                .messages
                .iter()
                .any(|msg| msg.message.contains("preset for SVG"))
        );
        assert!(
            report
                .messages
                .iter()
                .all(|msg| !msg.message.contains("“html” start tag"))
        );
    }
}
