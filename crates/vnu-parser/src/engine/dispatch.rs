use crate::context::{DocumentMode, ElementContext, LineIndex, ValidationContext};
use crate::engine::html_stack::{apply_implicit_closures, ensure_in_body_for_tag, is_void_element};
use crate::engine::read_buffers::BufferEnds;
use crate::engine::scan_policy::ScanPolicy;
use crate::engine::tag_locator::{TagLocator, TextChunk};
use crate::engine::tree_adapter::TreeAdapter;
use crate::rule::Rule;
use crate::schema::relaxng::SchemaValidator;
use crate::treebuilder::{TokenizerState, TreeEvent};
use html5ever::tokenizer::Doctype;
use std::borrow::Cow;
use std::collections::BTreeSet;
use std::rc::Rc;
use vnu_core::{MessageSubType, MessageType, VNuMessage};

mod tree_replay;

pub struct StreamingValidator<'a> {
    pub ctx: ValidationContext<'a>,
    pub rules: Vec<Box<dyn Rule>>,
    pub char_rule_indices: Vec<usize>,
    pub stray_rule_indices: Vec<usize>,
    pub messages: Vec<VNuMessage>,
    pub scan_policy: ScanPolicy,
    pub in_script_or_style: bool,
    pub first_tag_seen: bool,
    pub line_index: &'a LineIndex,
    pub normalizer: super::attribute_normalization::XhtmlAttributeNormalizer,
    tag_cursor_line: usize,
    tag_cursor_byte: usize,
    tags: TagLocator<'a>,
    /// Byte offset in the source just past the last character token found there.
    text_pos: usize,
    /// Where the text that Java hands to `characters()` in one call starts.
    chunk_start: Option<usize>,
    /// The current chunk starts where a read buffer ended.
    chunk_after_buffer_end: bool,
    /// Where Java's read buffers end.
    buffer_ends: BufferEnds,
    /// Tree construction and its parse errors, like nu htmlparser.
    tree: TreeAdapter,
    tree_events: Vec<TreeEvent>,
    /// RELAX NG validation of the tree the builder emits, like Jing behind v.Nu.
    pub schema: SchemaValidator,
    /// The forbidden code points that occur literally in the source (at most a few
    /// hundred distinct ones): characters from character references do not count.
    forbidden_chars: BTreeSet<char>,
}

impl<'a> StreamingValidator<'a> {
    pub fn with_indices(
        source: &'a str,
        rules: Vec<Box<dyn Rule>>,
        line_index: &'a LineIndex,
        char_rule_indices: Vec<usize>,
        stray_rule_indices: Vec<usize>,
        mut schema: SchemaValidator,
        xhtml: bool,
        buffer_ends: Vec<usize>,
    ) -> Self {
        schema.reset();
        let mut ctx = ValidationContext::new(source);
        ctx.line_index = Some(line_index);
        ctx.is_xhtml = xhtml;
        let normalizer =
            super::attribute_normalization::XhtmlAttributeNormalizer::build(source, xhtml);
        Self {
            ctx,
            rules,
            char_rule_indices,
            stray_rule_indices,
            messages: Vec::new(),
            scan_policy: ScanPolicy {
                xhtml,
                ..ScanPolicy::default()
            },
            in_script_or_style: false,
            first_tag_seen: false,
            line_index,
            normalizer,
            tag_cursor_line: 0,
            tag_cursor_byte: 0,
            tags: TagLocator::new(source, line_index),
            text_pos: 0,
            chunk_start: None,
            chunk_after_buffer_end: false,
            buffer_ends: BufferEnds::new(buffer_ends),
            forbidden_chars: source.chars().filter(|&c| is_forbidden(c)).collect(),
            tree: TreeAdapter::default(),
            tree_events: Vec::new(),
            schema,
        }
    }

    /// True while the tree builder reports tree-construction errors.
    pub fn tree_active(&self) -> bool {
        self.tree.active()
    }

    /// True when the current node is foreign, so `<![CDATA[` opens a CDATA section.
    pub fn in_foreign_content(&self) -> bool {
        self.tree.in_foreign()
    }

    fn halted(&self) -> bool {
        self.tree.halted()
    }

    /// Byte offset just past the token that stopped the parse ("Cannot recover").
    pub fn halted_at(&self) -> Option<usize> {
        let (line, col) = self.tree.halted_at()?;
        let source = self.ctx.source;
        let start = (self.line_index.line_offset(line) + col.saturating_sub(1)).min(source.len());
        Some(
            source[start..]
                .find('>')
                .map(|p| start + p + 1)
                .unwrap_or(source.len()),
        )
    }

    pub fn column_for_tag(&mut self, line: usize, name: &str, end_tag: bool) -> usize {
        self.column_from_line(line, |snippet, from| {
            super::tag_column::find_tag(snippet, from, name, end_tag)
        })
    }

    /// Locates the start tag that ends on `end_line` and returns the line and byte
    /// column of its `<`. Messages reported there get the tag's whole range, like
    /// Java's, which spans from `<` to `>` even when the tag runs over several lines.
    pub fn locate_start_tag(&mut self, end_line: usize, name: &str) -> (usize, usize) {
        let after_dropped_whitespace = self.tree.drops_whitespace();
        self.tags
            .start_tag(end_line, name, after_dropped_whitespace)
            .unwrap_or_else(|| (end_line, self.column_for_tag(end_line, name, false)))
    }

    /// Line and byte column of the `<` of the doctype that ends on `end_line`.
    pub fn locate_doctype(&mut self, end_line: usize) -> (usize, usize) {
        self.tags
            .start_tag(end_line, "!doctype", false)
            .unwrap_or_else(|| (end_line, self.column_for_marker(end_line, "<!")))
    }

    /// Byte column of the end tag that ends on `end_line`.
    pub fn locate_end_tag(&mut self, end_line: usize, name: &str) -> usize {
        self.tags
            .end_tag(end_line, name)
            .unwrap_or_else(|| self.column_for_tag(end_line, name, true))
    }

    pub fn skip_comment(&mut self, end_line: usize) {
        self.tags.skip_comment(end_line);
    }

    fn range_tag_messages(&mut self, from: usize) {
        self.tags.range_messages(&mut self.messages[from..]);
    }

    pub fn column_for_marker(&mut self, line: usize, marker: &str) -> usize {
        self.column_from_line(line, |snippet, from| {
            super::tag_column::find_marker(snippet, from, marker)
        })
    }

    fn column_from_line(
        &mut self,
        line: usize,
        find: impl FnOnce(&str, usize) -> Option<(usize, usize)>,
    ) -> usize {
        if self.tag_cursor_line != line {
            self.tag_cursor_line = line;
            self.tag_cursor_byte = 0;
        }
        let snippet = self.line_index.line_snippet(self.ctx.source, line);
        match find(snippet, self.tag_cursor_byte) {
            Some((col, next)) => {
                self.tag_cursor_byte = next;
                col
            }
            None => 1,
        }
    }

    pub fn on_doctype(&mut self, d: Doctype, line: usize, col: usize) {
        if self.halted() {
            return;
        }
        let from = self.messages.len();
        self.tree.doctype(&d, line, col, &mut self.messages);
        self.scan_policy
            .tracker
            .on_doctype(&d, self.ctx.doctype_seen);
        self.ctx.doctype_seen = true;
        let name = d.name.as_deref().unwrap_or("");
        for rule in &mut self.rules {
            self.messages
                .extend(rule.on_doctype(&self.ctx, name, line, col));
        }
        // Java gives doctype messages the doctype's whole range, like a start tag's.
        self.range_tag_messages(from);
    }

    pub fn on_start_tag(
        &mut self,
        name_str: String,
        attrs: Vec<(String, String)>,
        self_closing: bool,
        line: usize,
        col: usize,
    ) -> Option<TokenizerState> {
        if self.halted() {
            return None;
        }
        // ErrorReportingTokenizer.checkChar for the attribute values, which the
        // tokenizer reads before the tree builder and the schema see the tag. It
        // sees the raw stream, so characters that only come from character
        // references are skipped (approximated by "not in the source"). U+000B and
        // the other C0 controls are reported by the syntax scan.
        for (_, value) in &attrs {
            for c in value.chars() {
                let cp = c as u32;
                if self.forbidden_chars.contains(&c) {
                    self.messages.push(VNuMessage::error(
                        format!("Forbidden code point U+{cp:04x}."),
                        line,
                        col,
                    ));
                }
            }
        }
        let from = self.messages.len();
        let state = self.start_tag_events(name_str, attrs, self_closing, line, col);
        self.range_tag_messages(from);
        state
    }

    fn start_tag_events(
        &mut self,
        name_str: String,
        attrs: Vec<(String, String)>,
        self_closing: bool,
        line: usize,
        col: usize,
    ) -> Option<TokenizerState> {
        let tag_end = self
            .tags
            .content_offset(line, col)
            .unwrap_or_else(|| self.line_index.line_offset(line) + col);
        self.scan_policy
            .tracker
            .on_start_tag(&name_str, &attrs, tag_end);
        // Java warns about a `src` or `href` written without a value.
        if !self.scan_policy.tracker.needs_scan
            && attrs
                .iter()
                .any(|(k, v)| v.is_empty() && (k == "src" || k == "href"))
            && self
                .tags
                .valueless_attributes(line, col)
                .iter()
                .any(|k| k == "src" || k == "href")
        {
            self.scan_policy.tracker.needs_scan = true;
        }
        // html5ever takes a quote or `=` inside an unquoted value silently; Java reports it.
        if !self.scan_policy.tracker.needs_scan
            && attrs.iter().any(|(_, v)| v.contains(['=', '\'']))
            && self.tags.has_char_in_unquoted_value(line, col)
        {
            self.scan_policy.tracker.needs_scan = true;
        }
        if name_str.eq_ignore_ascii_case("script") || name_str.eq_ignore_ascii_case("style") {
            self.in_script_or_style = true;
        }

        let elem = ElementContext {
            name: name_str.clone(),
            attrs: Rc::from(attrs),
            line,
            col,
            byte_offset: self.line_index.line_offset(line),
            content_offset: None,
        };

        if !self.first_tag_seen {
            self.first_tag_seen = true;
            // Java parses XHTML and SVG with an XML parser: no HTML tree construction.
            let xml = name_str.eq_ignore_ascii_case("svg") || self.ctx.is_xhtml;
            self.tree.decide(xml, &mut self.messages);
            self.ctx.html_parser = self.tree.active();
            if elem.has_attr_val("xmlns", "http://www.w3.org/1999/xhtml")
                && !name_str.eq_ignore_ascii_case("html")
            {
                self.messages.push(VNuMessage::error(
                    format!("Element “{}” not allowed in this context.", name_str),
                    line,
                    col,
                ));
            }
            if name_str.eq_ignore_ascii_case("svg") {
                self.ctx.mode = DocumentMode::Svg;
                if !elem.has_attr("xmlns") {
                    self.messages.push(VNuMessage {
                        msg_type: MessageType::NonDocumentError,
                        url: None,
                        sub_type: Some(MessageSubType::Schema),
                        message: "XML document with no namespace; cannot determine any schema to use for validation.".into(),
                        extract: None,
                        last_line: None,
                        first_line: None,
                        last_column: None,
                        first_column: None,
                        hilite_start: None,
                        hilite_length: None,
                    });
                } else {
                    self.messages.push(VNuMessage {
                        msg_type: MessageType::Info,
                        url: None,
                        sub_type: None,
                        message: "Using the preset for SVG + URL + HTML + MathML based on the root namespace.".into(),
                        extract: None,
                        last_line: None,
                        first_line: None,
                        last_column: None,
                        first_column: None,
                        hilite_start: None,
                        hilite_length: None,
                    });
                }
            }
        }

        if name_str.eq_ignore_ascii_case("html") {
            self.ctx.html_seen = true;
        } else if name_str.eq_ignore_ascii_case("head") {
            self.ctx.head_seen = true;
        } else if name_str.eq_ignore_ascii_case("body") {
            self.ctx.body_seen = true;
        } else if name_str.eq_ignore_ascii_case("title") {
            self.ctx.title_seen = true;
        }

        let state = self.tree.start_tag(
            &name_str,
            elem.attrs.clone(),
            self_closing,
            line,
            col,
            &mut self.messages,
        );
        if self.tree.active() {
            if let Some(id) = elem.get_attr("id") {
                if !self.ctx.in_template_contents() {
                    self.ctx
                        .assertion_ids
                        .insert(id.to_string(), name_str.clone());
                }
                self.ctx.id_to_tag.insert(id.to_string(), name_str);
            }
            self.replay_tree_events(line, col);
            self.tree.take_after_events(&mut self.messages);
            return if self.halted() { None } else { state };
        }
        // XHTML and SVG: the hand-made stack below stands in for the XML parser.

        if self.ctx.mode == DocumentMode::Html {
            if let Some(m) = ensure_in_body_for_tag(&mut self.ctx, &name_str, line, col) {
                self.messages.push(m);
            }
        }

        if let Some(id) = elem.get_attr("id") {
            let tag = elem.name.to_ascii_lowercase();
            if !self.ctx.in_template_contents() {
                self.ctx.assertion_ids.insert(id.to_string(), tag.clone());
            }
            self.ctx.id_to_tag.insert(id.to_string(), tag);
        }

        // Implicit end tags for optional HTML5 elements
        if let Some(m) =
            apply_implicit_closures(&mut self.ctx.open_elements, &name_str, true, line, col)
        {
            self.messages.push(m);
        }

        for rule in &mut self.rules {
            if !rule.skipped_in(&self.ctx) && rule.interested_in_start_tag(&elem) {
                self.messages.extend(rule.on_start_tag(&self.ctx, &elem));
            }
        }

        super::stack_policy::handle_self_closing_and_stack(
            &mut self.ctx,
            &mut self.rules,
            elem,
            self_closing,
            line,
            col,
            &mut self.messages,
        );
        state
    }

    pub fn on_end_tag(&mut self, name_str: &str, line: usize, col: usize) {
        if self.halted() {
            return;
        }
        let from = self.messages.len();
        self.tree.end_tag(name_str, line, col, &mut self.messages);
        if self.tree.active() {
            self.replay_tree_events(line, col);
        }
        self.end_tag_checks(name_str, line, col);
        self.range_tag_messages(from);
    }

    fn end_tag_checks(&mut self, name_str: &str, line: usize, col: usize) {
        if self.halted() {
            return;
        }
        if name_str.eq_ignore_ascii_case("script") || name_str.eq_ignore_ascii_case("style") {
            self.in_script_or_style = false;
        }
        self.scan_policy
            .tracker
            .on_end_tag(name_str, is_void_element(name_str));
        if self.tree.active() {
            return;
        }
        super::stack_policy::handle_end_tag(
            &mut self.ctx,
            &mut self.rules,
            &self.stray_rule_indices,
            name_str,
            line,
            col,
            &mut self.messages,
        );
    }

    pub fn on_characters(&mut self, text: &str, line: usize, _col: usize) {
        if self.halted() {
            return;
        }
        // Java's tokenizer hands a character reference to `characters()` on its own.
        let mut start = self.text_pos.max(self.tags.cursor());
        let char_ref = self.is_char_ref(text);
        if char_ref {
            self.end_text_chunk();
            self.chunk_start.get_or_insert(start);
            self.feed_characters(text, line);
            self.end_text_chunk();
            return;
        }
        // Java's tokenizer also ends the chunk where a read buffer ends. Only text
        // found as is in the source can be cut there.
        let cuts = if self.text_pos == start + text.len() {
            self.buffer_ends.take_in(start, start + text.len()).to_vec()
        } else {
            Vec::new()
        };
        let mut rest = text;
        for end in cuts {
            let (before, after) = rest.split_at(end - start);
            if !before.is_empty() {
                self.chunk_start.get_or_insert(start);
                self.feed_characters(before, line);
            }
            if self.chunk_start.is_some() {
                self.end_text_chunk_at(Some(end));
                self.chunk_after_buffer_end = true;
            }
            start = end;
            rest = after;
        }
        self.chunk_start.get_or_insert(start);
        self.feed_characters(rest, line);
    }

    /// True when `text` came from a character reference rather than literal source
    /// text, found by following the character tokens through the source.
    fn is_char_ref(&mut self, text: &str) -> bool {
        let source = self.ctx.source;
        let pos = self.text_pos.max(self.tags.cursor()).min(source.len());
        let rest = &source[pos..];
        let name = rest.strip_prefix('&').map_or(0, |r| {
            r.bytes()
                .take_while(|b| b.is_ascii_alphanumeric() || *b == b'#')
                .count()
        });
        if name > 0 {
            self.text_pos = pos + 1 + name + usize::from(rest[1 + name..].starts_with(';'));
            return true;
        }
        if rest.starts_with(text) {
            self.text_pos = pos + text.len();
        } else if text == "\n" && rest.starts_with('\r') {
            self.text_pos = pos + if rest.starts_with("\r\n") { 2 } else { 1 };
        }
        false
    }

    fn feed_characters(&mut self, text: &str, line: usize) {
        self.tree.characters(text, line, &mut self.messages);
        if self.tree.active() {
            let from = self.messages.len();
            self.replay_tree_events(line, 1);
            self.tags
                .range_text_messages(line, &mut self.messages[from..]);
        }
        if self.halted() {
            return;
        }
        if self.tree.active() {
            self.schema.characters(text, line, 1);
        }
        self.scan_policy
            .tracker
            .on_characters(text, self.in_script_or_style);

        for &idx in &self.char_rule_indices {
            if self.rules[idx].skipped_in(&self.ctx) {
                continue;
            }
            if self.rules[idx].interested_in_characters(&self.ctx) {
                self.messages
                    .extend(self.rules[idx].on_characters(&self.ctx, text, line, 1));
            }
        }
    }

    /// Ends the text that Java's tokenizer would hand over in one `characters()`
    /// call; its messages get the text's range.
    pub fn end_text_chunk(&mut self) {
        // Text that runs up to the end of a read buffer ends there in Java too.
        let buffer_end = (self.chunk_start.is_some() && self.buffer_ends.take_at(self.text_pos))
            .then_some(self.text_pos);
        self.end_text_chunk_at(buffer_end);
    }

    /// [`Self::end_text_chunk`] for a chunk that a read buffer ending at
    /// `buffer_end` cuts off.
    fn end_text_chunk_at(&mut self, buffer_end: Option<usize>) {
        if self.halted() {
            return;
        }
        let chunk = TextChunk {
            start: self.chunk_start.take(),
            after_buffer_end: std::mem::take(&mut self.chunk_after_buffer_end),
            buffer_end,
        };
        let from = self.messages.len();
        for &idx in &self.char_rule_indices {
            self.messages.extend(self.rules[idx].end_text_chunk());
        }
        if let Some(line) = self.messages[from..].first().and_then(|m| m.last_line) {
            self.tags
                .range_text_messages_from(chunk, line, &mut self.messages[from..]);
        }
    }

    pub fn on_comment(&mut self, comment: &str, _line: usize, _col: usize) {
        self.scan_policy.tracker.on_comment(comment);
        self.tree.comment();
        if !self.halted() {
            self.schema.flush_characters(&mut self.messages);
        }
    }

    pub fn on_null_character(&mut self, _line: usize, _col: usize) {}

    pub fn on_parse_error(&mut self, err: Cow<'static, str>, line: usize, _col: usize) {
        if self.halted() {
            return;
        }
        // html5ever's own wording never matches Java's. The error only marks the
        // document for the syntax rescan, which reports Java's messages.
        let err_str: &str = &err;
        if self.ctx.is_xhtml
            && (err_str.contains("XML processing instruction in HTML")
                || (err_str == "Bad character"
                    && self
                        .line_index
                        .line_snippet(self.ctx.source, line)
                        .trim_start()
                        .starts_with("<?xml")))
        {
            return;
        }
        self.scan_policy.tracker.on_parse_error();
    }

    pub fn finish(
        mut self,
    ) -> (
        ValidationContext<'a>,
        Vec<Box<dyn Rule>>,
        Vec<VNuMessage>,
        ScanPolicy,
        SchemaValidator,
    ) {
        let end = self.line_index.location(self.ctx.source.len());
        let from = self.messages.len();
        self.tree.eof(end.line, end.col, &mut self.messages);
        // Java reports the end of file at the document's last character.
        self.tags.range_eof_messages(&mut self.messages[from..]);
        if self.tree.active() {
            self.replay_tree_events(end.line, end.col);
        }
        if !self.halted() {
            let from = self.messages.len();
            for rule in &mut self.rules {
                self.messages.extend(rule.on_finish(&self.ctx));
            }
            self.range_tag_messages(from);
        }

        if let Some(unclosed) = self.ctx.open_elements.iter().find(|e| {
            ![
                "html", "body", "head", "p", "li", "dt", "dd", "tr", "td", "th",
            ]
            .iter()
            .any(|&t| t.eq_ignore_ascii_case(&e.name))
        }) {
            self.scan_policy.tracker.needs_scan = true;
            if !self.tree.active() {
                self.messages.push(VNuMessage::error(
                    "End of file seen and there were open elements.".to_string(),
                    unclosed.line,
                    unclosed.col,
                ));
            }
        }

        (
            self.ctx,
            self.rules,
            self.messages,
            self.scan_policy,
            self.schema,
        )
    }
}

/// The code points `ErrorReportingTokenizer.checkChar` reports as forbidden, except
/// the C0 controls (reported by the syntax scan).
fn is_forbidden(c: char) -> bool {
    let cp = c as u32;
    (0x7f..=0x9f).contains(&cp)
        || (0xfdd0..=0xfdef).contains(&cp)
        || (cp <= 0xffff && cp & 0xfffe == 0xfffe)
}
