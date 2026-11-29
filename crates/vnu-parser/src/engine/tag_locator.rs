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

    /// Line and byte column of the `<` of the start tag that ends on `end_line`.
    pub fn start_tag(&mut self, end_line: usize, name: &str) -> Option<(usize, usize)> {
        let (lt, gt) = self.find(end_line, name, false)?;
        let start = self.line_index.location(lt);
        let span = TagSpan {
            first_line: start.line,
            first_column: self.columns.column(self.line_index, self.source, lt),
            last_line: end_line,
            last_column: self.columns.column(self.line_index, self.source, gt),
            end: gt,
        };
        self.spans.insert((start.line, start.col), span);
        Some((start.line, start.col))
    }

    /// Byte column of the end tag that ends on `end_line`, when it starts there too.
    pub fn end_tag(&mut self, end_line: usize, name: &str) -> Option<usize> {
        let (lt, _) = self.find(end_line, name, true)?;
        let start = self.line_index.location(lt);
        (start.line == end_line).then_some(start.col)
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
        let bytes = self.source.as_bytes();
        let start = self.cursor.min(bytes.len());
        let Some(stop) = memchr::memchr2(b'<', b'&', &bytes[start..]).map(|p| start + p) else {
            return;
        };
        // Start of the token's last character.
        let Some((end, _)) = self.source[start..stop].char_indices().next_back() else {
            return;
        };
        let end = start + end;
        let (first, last) = (
            self.line_index.location(start),
            self.line_index.location(end),
        );
        if !(first.line..=last.line).contains(&line) {
            return;
        }
        let first_column = self.columns.column(self.line_index, self.source, start);
        let last_column = self.columns.column(self.line_index, self.source, end);
        for message in messages {
            if message.first_line != message.last_line
                || message.first_column != message.last_column
            {
                continue;
            }
            message.first_line = Some(first.line);
            message.first_column = Some(first_column);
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
