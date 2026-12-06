use crate::context::{LineIndex, Utf16Columns};
use std::collections::HashMap;
use vnu_core::VNuMessage;

/// First and last line and column (UTF-16 units, like Java) of a start tag.
#[derive(Clone, Copy)]
struct TagSpan {
    first_line: usize,
    first_column: usize,
    last_line: usize,
    last_column: usize,
    /// Byte offset of the tag's `>`.
    end: usize,
}

/// The text Java hands to `characters()` in one call.
#[derive(Clone, Copy, Debug, Default)]
pub struct TextChunk {
    /// Byte offset where it starts; `None` for just past the last tag.
    pub start: Option<usize>,
    /// It starts where a read buffer ended.
    pub after_buffer_end: bool,
    /// Byte offset of the read buffer end that cuts it off.
    pub buffer_end: Option<usize>,
}

/// Finds the tags html5ever reports in the source, in document order, and keeps
/// Java's range of each start tag: from `<` to `>`, even over several lines.
pub struct TagLocator<'a> {
    source: &'a str,
    line_index: &'a LineIndex,
    /// Byte offset in the source just past the last tag or comment located there.
    cursor: usize,
    /// Keyed by the start tag's (line, byte column).
    spans: HashMap<(usize, usize), TagSpan>,
    columns: Utf16Columns,
}

impl<'a> TagLocator<'a> {
    pub fn new(source: &'a str, line_index: &'a LineIndex) -> Self {
        Self {
            source,
            line_index,
            cursor: 0,
            spans: HashMap::new(),
            columns: Utf16Columns::default(),
        }
    }

    /// Byte offset just past the last tag or comment located in the source.
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Line and byte column of the `<` of the start tag that ends on `end_line`.
    ///
    /// Java's range starts just past the previous position its locator recorded.
    /// With `after_dropped_whitespace`, whitespace before the tag that the tree
    /// builder drops records none, so the range takes it in.
    pub fn start_tag(
        &mut self,
        end_line: usize,
        name: &str,
        after_dropped_whitespace: bool,
    ) -> Option<(usize, usize)> {
        let previous_end = self.cursor;
        let (lt, gt) = self.find(end_line, name, false)?;
        let start = self.line_index.location(lt);
        let first = if after_dropped_whitespace
            && self.source.as_bytes()[previous_end..lt]
                .iter()
                .all(u8::is_ascii_whitespace)
        {
            previous_end
        } else {
            lt
        };
        let span = TagSpan {
            first_line: self.line_index.location(first).line,
            first_column: self.columns.column(self.line_index, self.source, first),
            last_line: end_line,
            last_column: self.columns.column(self.line_index, self.source, gt),
            end: gt,
        };
        self.spans.insert((start.line, start.col), span);
        Some((start.line, start.col))
    }

    /// Byte column of the end tag that ends on `end_line`, when it starts there too.
    /// Its range, `<` to `>`, is kept like a start tag's.
    pub fn end_tag(&mut self, end_line: usize, name: &str) -> Option<usize> {
        let (lt, gt) = self.find(end_line, name, true)?;
        let start = self.line_index.location(lt);
        if start.line != end_line {
            return None;
        }
        let span = TagSpan {
            first_line: start.line,
            first_column: self.columns.column(self.line_index, self.source, lt),
            last_line: end_line,
            last_column: self.columns.column(self.line_index, self.source, gt),
            end: gt,
        };
        self.spans.insert((start.line, start.col), span);
        Some(start.col)
    }

    /// Moves the cursor past the comment that ends on `end_line`, so a tag inside
    /// it is not taken for the next real one.
    pub fn skip_comment(&mut self, end_line: usize) {
        let limit = self.line_end(end_line);
        let from = self.cursor.min(limit);
        let Some(open) = self.source[from..limit].find("<!--").map(|p| from + p) else {
            return;
        };
        if let Some(close) = self.source[open + 2..]
            .find("-->")
            .map(|p| open + 2 + p + 3)
        {
            if close <= limit {
                self.cursor = close;
            }
        }
    }

    /// Byte offset just past the `>` of the start tag at (line, byte column).
    pub fn content_offset(&self, line: usize, col: usize) -> Option<usize> {
        self.spans.get(&(line, col)).map(|span| span.end + 1)
    }

    /// Lowercased names of the attributes of the start tag at (line, byte column)
    /// that were written without a value.
    pub fn valueless_attributes(&self, line: usize, col: usize) -> Vec<String> {
        if !self.spans.contains_key(&(line, col)) {
            return Vec::new();
        }
        let lt = self.line_index.line_offset(line) + col - 1;
        crate::syntax::tags::valueless_attributes(self.source.as_bytes(), lt)
    }

    /// The element and attribute names of the start tag at (line, byte column) as
    /// written in the source, see [`crate::syntax::tags::source_names`].
    pub fn source_names(&self, line: usize, col: usize) -> Option<(String, Vec<String>)> {
        if !self.spans.contains_key(&(line, col)) {
            return None;
        }
        let lt = self.line_index.line_offset(line) + col - 1;
        Some(crate::syntax::tags::source_names(
            self.source.as_bytes(),
            lt,
        ))
    }

    /// Whether the start tag at (line, byte column) has a quote or `=` inside an
    /// unquoted attribute value.
    pub fn has_char_in_unquoted_value(&self, line: usize, col: usize) -> bool {
        self.spans.contains_key(&(line, col))
            && crate::syntax::tags::has_char_in_unquoted_value(
                self.source.as_bytes(),
                self.line_index.line_offset(line) + col - 1,
            )
    }

    /// Gives the messages that point at a start tag the tag's whole range, like
    /// Java's locator.
    pub fn range_messages(&self, messages: &mut [VNuMessage]) {
        for message in messages {
            let (Some(line), Some(col)) = (message.first_line, message.first_column) else {
                continue;
            };
            if message.last_line != Some(line) || message.last_column != Some(col) {
                continue;
            }
            if let Some(span) = self.spans.get(&(line, col)) {
                message.first_line = Some(span.first_line);
                message.first_column = Some(span.first_column);
                message.last_line = Some(span.last_line);
                message.last_column = Some(span.last_column);
            }
        }
    }

    /// Gives the messages a character token on `line` caused its range, like Java's:
    /// from just past the last tag to the character before the next `<` or `&`.
    pub fn range_text_messages(&mut self, line: usize, messages: &mut [VNuMessage]) {
        self.range_text_messages_from(TextChunk::default(), line, messages);
    }

    /// Like [`Self::range_text_messages`], for a chunk of text that may start
    /// elsewhere than just past the last tag and end at a read buffer's end.
    ///
    /// Java's locator stands on the character before the last one the tokenizer
    /// read: the text's last character when a `<` or `&` ends the text, the one
    /// before the last when a read buffer does. The range starts just past the
    /// position recorded before.
    pub fn range_text_messages_from(
        &mut self,
        chunk: TextChunk,
        line: usize,
        messages: &mut [VNuMessage],
    ) {
        let is_point =
            |m: &VNuMessage| m.first_line == m.last_line && m.first_column == m.last_column;
        // Most text causes no message: skip finding a range nothing takes.
        if !messages.iter().any(is_point) {
            return;
        }
        let bytes = self.source.as_bytes();
        let start = chunk.start.unwrap_or(self.cursor).min(bytes.len());
        // A `<` that opens no tag: Java's tokenizer hands it over on its own, standing
        // on the character after it.
        let lone_lt = chunk.buffer_end.is_none()
            && bytes.get(start) == Some(&b'<')
            && start + 1 < bytes.len();
        let end = if lone_lt {
            start + 1
        } else {
            let stop = match chunk.buffer_end {
                Some(end) => end.min(bytes.len()),
                None => match memchr::memchr2(b'<', b'&', &bytes[start..]) {
                    Some(p) => start + p,
                    None => return,
                },
            };
            // Start of the token's last character.
            let Some((end, _)) = self.source[start..stop].char_indices().next_back() else {
                return;
            };
            start + end
        };
        // A buffer end gives the exact text, which html5ever's line need not match.
        if chunk.buffer_end.is_none() {
            let (first, last) = (
                self.line_index.location(start),
                self.line_index.location(end),
            );
            // html5ever gives text that ends in a line feed the line after it.
            let last_line = last.line + usize::from(bytes[end] == b'\n');
            if !(first.line..=last_line).contains(&line) {
                return;
            }
        }
        let start = if chunk.after_buffer_end {
            self.char_before(start)
        } else {
            start
        };
        let end = if chunk.buffer_end.is_some() {
            self.char_before(end)
        } else {
            end
        };
        let (first, last) = (
            self.line_index.location(start),
            self.line_index.location(end),
        );
        let first_column = self.columns.column(self.line_index, self.source, start);
        let last_column = self.columns.column(self.line_index, self.source, end);
        for message in messages.iter_mut().filter(|m| is_point(m)) {
            message.first_line = Some(first.line);
            message.first_column = Some(first_column);
            message.last_line = Some(last.line);
            message.last_column = Some(last_column);
        }
    }

    /// Gives the end-of-file messages Java's range: the document's last character,
    /// from the last tag's `<` when the document ends with a tag.
    pub fn range_eof_messages(&mut self, messages: &mut [VNuMessage]) {
        let Some((end, last_char)) = self.source.char_indices().next_back() else {
            return;
        };
        let before = &self.source[..end];
        let start = if last_char == '>' {
            before.rfind('<').unwrap_or(end)
        } else {
            end
        };
        let (first, last) = (
            self.line_index.location(start),
            self.line_index.location(end),
        );
        let first_column = self.columns.column(self.line_index, self.source, start);
        let last_column = self.columns.column(self.line_index, self.source, end);
        let point = start == end;
        for message in messages {
            if !message.message.starts_with("End of file seen") {
                continue;
            }
            message.first_line = (!point).then_some(first.line);
            message.first_column = (!point).then_some(first_column);
            message.last_line = Some(last.line);
            message.last_column = Some(last_column);
        }
    }

    /// Byte offsets of `<` and `>` of the next `<name` (or `</name`) tag in the
    /// source, when its `>` is on `end_line`, where html5ever reported it.
    fn find(&mut self, end_line: usize, name: &str, end_tag: bool) -> Option<(usize, usize)> {
        let bytes = self.source.as_bytes();
        let limit = self.line_end(end_line);
        let prefix_len = if end_tag { 2 } else { 1 };
        let mut i = self.cursor;
        while i < limit {
            let lt = i + memchr::memchr(b'<', &bytes[i..limit])?;
            i = lt + 1;
            let name_at = lt + prefix_len;
            if end_tag != (bytes.get(lt + 1) == Some(&b'/')) {
                continue;
            }
            let after = name_at + name.len();
            if !bytes
                .get(name_at..after)
                .is_some_and(|found| found.eq_ignore_ascii_case(name.as_bytes()))
                || bytes
                    .get(after)
                    .is_some_and(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b':'))
            {
                continue;
            }
            let gt = tag_end(bytes, after)?;
            if self.line_index.location(gt).line != end_line {
                return None;
            }
            self.cursor = gt + 1;
            return Some((lt, gt));
        }
        None
    }

    /// Byte offset of the character before the one at `at`, or `at` at the start.
    fn char_before(&self, at: usize) -> usize {
        self.source[..at]
            .char_indices()
            .next_back()
            .map_or(at, |(i, _)| i)
    }

    /// Byte offset just past the last byte of `line`.
    fn line_end(&self, line: usize) -> usize {
        let snippet = self.line_index.line_snippet(self.source, line);
        (self.line_index.line_offset(line) + snippet.len()).min(self.source.len())
    }
}

/// Offset of the `>` that ends a tag whose name ends at `from`. Quoted attribute
/// values may contain `>`.
fn tag_end(bytes: &[u8], from: usize) -> Option<usize> {
    let mut i = from;
    while i < bytes.len() {
        match bytes[i] {
            b'>' => return Some(i),
            b'=' => {
                let mut j = i + 1;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if let Some(&quote @ (b'"' | b'\'')) = bytes.get(j) {
                    let close = memchr::memchr(quote, &bytes[j + 1..])?;
                    i = j + 1 + close + 1;
                    continue;
                }
                i = j;
            }
            _ => i += 1,
        }
    }
    None
}
