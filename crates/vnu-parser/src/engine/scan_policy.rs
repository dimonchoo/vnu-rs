use crate::context::LineIndex;
use crate::syntax::SyntaxTracker;
use vnu_core::VNuMessage;

#[derive(Default)]
pub struct ScanPolicy {
    pub tracker: SyntaxTracker,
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
        crate::syntax::scan_syntax(html, line_index, &mut scanned);
        if scanned.is_empty() {
            return;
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
