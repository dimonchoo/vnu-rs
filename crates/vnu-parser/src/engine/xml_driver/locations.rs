//! Java's `LocationRecorder` and `SourceCode.rangeEndingAt`: a message that names
//! one location gets the range from just past the last location recorded before
//! it.

use crate::context::LineIndex;
use std::collections::BTreeSet;
use vnu_core::VNuMessage;

/// The lengths of the source's lines in UTF-16 units, as `SourceCode` splits them:
/// at a line end, without an empty line after the last line end.
pub(super) struct SourceLines {
    lengths: Vec<usize>,
}

impl SourceLines {
    /// `source` has its line ends normalized to `\n`, `index` was built from it.
    pub(super) fn new(source: &str, index: &LineIndex) -> Self {
        let mut lengths = Vec::new();
        let mut start = 0;
        for line in source.split_inclusive('\n') {
            let end = start + line.trim_end_matches('\n').len();
            lengths.push(index.utf16_column(source, end) - 1);
            start += line.len();
        }
        Self { lengths }
    }

    fn len(&self, line: usize) -> Option<usize> {
        line.checked_sub(1)
            .and_then(|i| self.lengths.get(i))
            .copied()
    }

    /// `Location.next()`: the next column, or the start of the next line past the
    /// end of this one. The last location stays.
    fn next(&self, (line, col): (usize, usize)) -> (usize, usize) {
        match self.len(line) {
            Some(len) if col > len => {
                if line < self.lengths.len() {
                    (line + 1, 1)
                } else {
                    (line, col)
                }
            }
            _ => (line, col + 1),
        }
    }

    /// Whether the location is in the source: on a line, at most one column past it.
    fn contains(&self, (line, col): (usize, usize)) -> bool {
        self.len(line).is_some_and(|len| col <= len + 1)
    }
}

#[derive(Debug, Default)]
pub(super) struct LocationRecorder {
    recorded: BTreeSet<(usize, usize)>,
}

impl LocationRecorder {
    /// An event's location, recorded by `LocationRecorder`.
    pub(super) fn record(&mut self, at: (usize, usize)) {
        self.recorded.insert(at);
    }

    /// Gives each message that names one location the range from just past the
    /// greatest recorded location before it, (1, 1) when there is none. The
    /// message's location is recorded too.
    pub(super) fn range(&mut self, lines: &SourceLines, messages: &mut [VNuMessage]) {
        for m in messages {
            let (Some(line), Some(col)) = (m.last_line, m.last_column) else {
                continue;
            };
            let last = (line, col);
            let first = (m.first_line.zip(m.first_column)).unwrap_or(last);
            // A first line without a first column is a start the rule gave
            // (`errorWithStart`) at the last location: Java keeps that point.
            let given_point = m.first_line.is_some() && m.first_column.is_none();
            if first == last && !given_point {
                let start = if lines.contains(last) {
                    self.recorded
                        .range(..last)
                        .next_back()
                        .map_or((1, 1), |&before| lines.next(before))
                } else {
                    last
                };
                m.first_line = Some(start.0);
                m.first_column = Some(start.1);
            }
            self.recorded.insert(last);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ranged(source: &str, recorded: &[(usize, usize)], last: (usize, usize)) -> (usize, usize) {
        let index = LineIndex::new(source);
        let lines = SourceLines::new(source, &index);
        let mut recorder = LocationRecorder::default();
        for &at in recorded {
            recorder.record(at);
        }
        let mut messages = [VNuMessage::error("m", last.0, last.1)];
        recorder.range(&lines, &mut messages);
        (
            messages[0].first_line.unwrap_or(0),
            messages[0].first_column.unwrap_or(0),
        )
    }

    #[test]
    fn starts_past_the_previous_location() {
        assert_eq!(
            ranged("<a><b>x</b></a>\n", &[(1, 3), (1, 6)], (1, 11)),
            (1, 7)
        );
    }

    #[test]
    fn starts_on_the_next_line_past_a_line_end() {
        assert_eq!(ranged("<a>\n<b/></a>", &[(1, 4)], (2, 4)), (2, 1));
    }

    #[test]
    fn starts_at_the_first_location_with_nothing_recorded() {
        assert_eq!(ranged("<a>\n<b/></a>", &[], (2, 4)), (1, 1));
    }

    #[test]
    fn a_location_outside_the_source_stays_as_is() {
        assert_eq!(ranged("<a/>", &[(1, 2)], (3, 1)), (3, 1));
    }
}
