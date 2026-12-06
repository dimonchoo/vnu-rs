use std::rc::Rc;

use crate::schema::relaxng::{messages, ns_uri};
use crate::treebuilder::Ns;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceLocation {
    pub line: usize,
    pub col: usize,
}

/// Bytes per block of [`LineIndex`]'s UTF-16 checkpoints.
const UTF16_BLOCK: usize = 64;

#[derive(Debug, Clone, Default)]
pub struct LineIndex {
    offsets: Vec<usize>,
    len: usize,
    /// UTF-16 units before each `UTF16_BLOCK`-byte block of the source; empty
    /// when the source is ASCII, where units and bytes are the same.
    utf16_blocks: Vec<usize>,
}

impl LineIndex {
    pub fn new(source: &str) -> Self {
        let mut idx = Self {
            offsets: Vec::with_capacity((source.len() / 40).max(16)),
            len: 0,
            utf16_blocks: Vec::new(),
        };
        idx.reset(source);
        idx
    }

    #[inline]
    pub fn reset(&mut self, source: &str) {
        self.offsets.clear();
        self.offsets.push(0);
        for pos in memchr::memchr_iter(b'\n', source.as_bytes()) {
            self.offsets.push(pos + 1);
        }
        self.len = source.len();
        self.utf16_blocks.clear();
        if !source.is_ascii() {
            let mut units = 0;
            for block in source.as_bytes().chunks(UTF16_BLOCK) {
                self.utf16_blocks.push(units);
                units += utf16_units(block);
            }
            // For an offset at the end of a source that fills its last block.
            self.utf16_blocks.push(units);
        }
    }

    /// Java's column of `offset` (a char boundary in `source`, the text this
    /// index was built from): UTF-16 units from the line start, plus 1.
    pub fn utf16_column(&self, source: &str, offset: usize) -> usize {
        let offset = offset.min(self.len);
        let line_start = self.line_offset(self.location(offset).line);
        self.utf16_offset(source, offset) - self.utf16_offset(source, line_start) + 1
    }

    /// UTF-16 units in `source[..offset]`.
    fn utf16_offset(&self, source: &str, offset: usize) -> usize {
        if self.utf16_blocks.is_empty() {
            return offset;
        }
        let block = offset / UTF16_BLOCK;
        let block_start = block * UTF16_BLOCK;
        self.utf16_blocks[block] + utf16_units(&source.as_bytes()[block_start..offset])
    }

    pub fn line_offset(&self, line: usize) -> usize {
        if line == 0 {
            0
        } else if line <= self.offsets.len() {
            self.offsets[line - 1]
        } else {
            self.len
        }
    }

    pub fn location(&self, byte_offset: usize) -> SourceLocation {
        let offset = byte_offset.min(self.len);
        let line_idx = match self.offsets.binary_search(&offset) {
            Ok(idx) => idx,
            Err(idx) => idx.saturating_sub(1),
        };
        let line_start = self.offsets[line_idx];
        let col = offset - line_start + 1;
        SourceLocation {
            line: line_idx + 1,
            col,
        }
    }

    pub fn line_snippet<'a>(&self, source: &'a str, line: usize) -> &'a str {
        if line == 0 || line > self.offsets.len() {
            return "";
        }
        let start = self.offsets[line - 1];
        let end = if line < self.offsets.len() {
            self.offsets[line].saturating_sub(1)
        } else {
            source.len()
        };
        &source[start..end]
    }
}

/// UTF-16 units of the characters that start in `bytes`, which may begin or
/// end inside a character: one per byte that is not a continuation byte, and
/// one more per four-byte (astral) lead byte.
fn utf16_units(bytes: &[u8]) -> usize {
    bytes
        .iter()
        .map(|&b| usize::from(b & 0xC0 != 0x80) + usize::from(b >= 0xF0))
        .sum()
}

/// Java's columns (UTF-16 units from the line start, plus 1), looked up in the
/// [`LineIndex`] checkpoints.
#[derive(Debug, Default)]
pub struct Utf16Columns;

impl Utf16Columns {
    pub fn column(&mut self, index: &LineIndex, source: &str, offset: usize) -> usize {
        index.utf16_column(source, offset)
    }
}

#[derive(Debug, Clone)]
pub struct ElementContext {
    pub name: String,
    /// Shared with the tree builder, which keeps the attributes of open elements.
    pub attrs: Rc<[(String, String)]>,
    pub line: usize,
    pub col: usize,
    pub byte_offset: usize,
    /// Byte offset in the source just past the start tag's `>`, when the tag was
    /// located there (implied elements have none).
    pub content_offset: Option<usize>,
    /// The namespace the HTML tree builder put the element in; `None` where no
    /// tree builder ran (XHTML and SVG documents).
    pub ns: Option<Ns>,
}

impl ElementContext {
    pub fn get_attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    pub fn has_attr(&self, name: &str) -> bool {
        self.attrs.iter().any(|(k, _)| k.eq_ignore_ascii_case(name))
    }

    pub fn has_attr_val(&self, name: &str, val: &str) -> bool {
        self.get_attr(name)
            .map(|v| v.eq_ignore_ascii_case(val))
            .unwrap_or(false)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DocumentMode {
    #[default]
    Html,
    Svg,
}

#[derive(Debug, Default)]
pub struct ValidationContext<'a> {
    pub source: &'a str,
    pub mode: DocumentMode,
    pub open_elements: Vec<ElementContext>,
    pub doctype_seen: bool,
    pub html_seen: bool,
    pub head_seen: bool,
    pub body_seen: bool,
    pub is_xhtml: bool,
    /// True when v.Nu's XML checks (IDs and the preset's schema) run on the document.
    pub xml_schema: bool,
    /// True when rule messages name elements in XML wording, as Java does for a
    /// document parsed as XML (`html == false` in `MessageEmitterAdapter`).
    pub xml_wording: bool,
    pub id_to_tag: std::collections::HashMap<String, String>,
    /// `id_to_tag` without the ids inside `template` contents, which Java's
    /// `Assertions` never sees.
    pub assertion_ids: std::collections::HashMap<String, String>,
    pub line_index: Option<&'a LineIndex>,
}

impl<'a> ValidationContext<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            mode: DocumentMode::Html,
            open_elements: Vec::new(),
            doctype_seen: false,
            html_seen: false,
            head_seen: false,
            body_seen: false,
            is_xhtml: false,
            xml_schema: false,
            xml_wording: false,
            id_to_tag: std::collections::HashMap::new(),
            assertion_ids: std::collections::HashMap::new(),
            line_index: None,
        }
    }

    pub fn has_ancestor_role(&self, role_name: &str) -> bool {
        self.open_elements.iter().rev().any(|e| {
            e.get_attr("role")
                .map(|r| {
                    r.split_whitespace()
                        .any(|token| token.eq_ignore_ascii_case(role_name))
                })
                .unwrap_or(false)
        })
    }

    /// True inside the contents of a `template`: Java's main schema and
    /// `Assertions` drop these events (their `numberOfTemplatesDeep`). Derived
    /// from `open_elements`, so the start tag of a `template` (checked before
    /// the push) is outside. Its end tag counts as inside, unlike Java, but no
    /// check acts on the end of a `template`.
    pub fn in_template_contents(&self) -> bool {
        // Java counts an HTML `template` only, not an SVG or MathML one.
        self.open_elements.iter().any(|e| {
            e.name.eq_ignore_ascii_case("template") && e.ns.is_none_or(|ns| ns == Ns::Html)
        })
    }

    pub fn is_descendant_of(&self, tag_name: &str) -> bool {
        self.open_elements
            .iter()
            .any(|elem| elem.name.eq_ignore_ascii_case(tag_name))
    }

    pub fn parent(&self) -> Option<&ElementContext> {
        self.open_elements.last()
    }

    /// [`messages::element_phrase`] for an element of this document in namespace `ns`.
    pub fn element_phrase(&self, name: &str, ns: Option<Ns>, at_sentence_start: bool) -> String {
        let namespace = ns.filter(|_| self.xml_wording).map(ns_uri);
        messages::element_phrase(name, namespace, at_sentence_start)
    }

    /// [`Self::element_phrase`] for the current node, which the caller names: the
    /// element a text chunk is in, or the one whose end tag the rules see.
    pub fn current_element_phrase(&self, name: &str, at_sentence_start: bool) -> String {
        self.element_phrase(name, self.parent().and_then(|e| e.ns), at_sentence_start)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_line_index() {
        let src = "hello\nworld\nfoo";
        let idx = LineIndex::new(src);
        assert_eq!(idx.location(0), SourceLocation { line: 1, col: 1 });
        assert_eq!(idx.location(5), SourceLocation { line: 1, col: 6 });
        assert_eq!(idx.location(6), SourceLocation { line: 2, col: 1 });
        assert_eq!(idx.location(12), SourceLocation { line: 3, col: 1 });
        assert_eq!(idx.line_snippet(src, 1), "hello");
        assert_eq!(idx.line_snippet(src, 2), "world");
        assert_eq!(idx.line_snippet(src, 3), "foo");
    }

    #[test]
    fn utf16_columns_match_a_fresh_count_in_any_order() {
        let src = "ab\u{e9}\u{1F600}cd\nx\u{1F600}y";
        let idx = LineIndex::new(src);
        let fresh = |offset: usize| {
            let start = idx.line_offset(idx.location(offset).line);
            src[start..offset].encode_utf16().count() + 1
        };
        let mut columns = Utf16Columns::default();
        for offset in [4, 8, 2, 9, 0, 12, 11, 16, 17, 10] {
            assert_eq!(columns.column(&idx, src, offset), fresh(offset), "{offset}");
        }
    }

    #[test]
    fn utf16_columns_across_checkpoint_blocks() {
        let line = "a\u{e9}\u{1F600}\u{4E2D}b".repeat(20);
        let src = format!("{line}\n{line}");
        let idx = LineIndex::new(&src);
        for (offset, _) in src.char_indices() {
            let start = idx.line_offset(idx.location(offset).line);
            let fresh = src[start..offset].encode_utf16().count() + 1;
            assert_eq!(idx.utf16_column(&src, offset), fresh, "{offset}");
        }
    }
}
