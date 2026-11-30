use crate::context::{LineIndex, Utf16Columns};
use crate::syntax::SyntaxTracker;
use vnu_core::VNuMessage;

#[derive(Default)]
pub struct ScanPolicy {
    pub tracker: SyntaxTracker,
    pub xhtml: bool,
}

impl ScanPolicy {
    /// Runs the syntax scan and merges its messages into `messages` by position.
    /// Java reports a tokenizer error before the token it belongs to, so a scan
    /// message goes before every message at the same or a later position.
    #[inline]
    pub fn maybe_scan(&self, html: &str, line_index: &LineIndex, messages: &mut Vec<VNuMessage>) {
        if !self.tracker.needs_scan {
            return;
        }
        let mut scanned = Vec::new();
        crate::syntax::scan_syntax(html, self.xhtml, line_index, &mut scanned);
        if scanned.is_empty() {
            return;
        }
        // The scan gives byte columns; Java's are UTF-16 units.
        let mut columns = Utf16Columns::default();
        for msg in &mut scanned {
            if let (Some(line), Some(col)) = (msg.last_line, msg.last_column) {
                let mut offset = (line_index.line_offset(line) + col - 1).min(html.len());
                while !html.is_char_boundary(offset) {
                    offset -= 1;
                }
                let column = columns.column(line_index, html, offset);
                if msg.first_line == msg.last_line && msg.first_column == msg.last_column {
                    msg.first_column = msg.first_column.map(|_| column);
                }
                msg.last_column = Some(column);
            }
        }
        let stream = std::mem::take(messages);
        messages.reserve(stream.len() + scanned.len());
        let mut scanned = scanned.into_iter().peekable();
        for msg in stream {
            if let Some(at) = position(&msg) {
                while let Some(next) = scanned.next_if(|s| position(s).is_some_and(|p| p <= at)) {
                    messages.push(next);
                }
            }
            messages.push(msg);
        }
        messages.extend(scanned);
    }
}

fn position(msg: &VNuMessage) -> Option<(usize, usize)> {
    Some((msg.last_line?, msg.last_column?))
}
