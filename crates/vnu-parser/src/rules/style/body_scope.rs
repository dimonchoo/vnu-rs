use super::tokenizer::{Token, TokenType, Tokenizer};
use crate::context::{LineIndex, Utf16Columns};
use vnu_core::VNuMessage;

/// Where the text of a `style` element starts in the document, so problems get
/// Java's range: the source of the selector or rule, in UTF-16 columns.
#[derive(Debug)]
pub struct StyleSource<'a> {
    pub source: &'a str,
    pub line_index: &'a LineIndex,
    pub offset: usize,
    pub columns: Utf16Columns,
    /// CSS byte offsets of the LFs that stand for a CRLF in the source.
    crlf: Vec<usize>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ProblemKind {
    StyleRule,
    ScopeStart,
    AtRule,
}

#[derive(Debug)]
pub struct BodyStyleProblem {
    pub kind: ProblemKind,
    pub text: String,
    pub line_offset: usize,
    pub col_offset: usize,
    /// Line and column offsets of the problem's last UTF-16 unit, which Java
    /// gives as the inclusive end.
    pub end_line_offset: usize,
    pub end_col_offset: usize,
    /// Byte range of the problem in the CSS text.
    pub start: usize,
    pub end: usize,
}

const GROUPING_RULES: &[&str] = &[
    "media",
    "supports",
    "container",
    "starting-style",
    "layer",
    "when",
    "else",
    "navigation",
];

pub struct BodyStyleTracker;

impl BodyStyleTracker {
    pub fn check(css: &str) -> Vec<BodyStyleProblem> {
        let mut tokenizer = Tokenizer::new(css);
        tokenizer.run();
        let tokens = tokenizer.tokens;
        let mut problems = Vec::new();

        Self::check_block(css, &tokens, 0, tokens.len(), &mut problems);
        Self::set_offsets(css, &mut problems);
        problems
    }

    /// Line and column offsets of each problem's start and end, in UTF-16
    /// units like Java's `lineAndColumn`. Problems come in source order, so one
    /// forward pass counts the starts; a start before the previous one
    /// restarts the count from the beginning.
    fn set_offsets(css: &str, problems: &mut [BodyStyleProblem]) {
        let (mut at, mut line_offset, mut col_offset) = (0, 0, 0);
        for p in problems {
            if p.start < at {
                (at, line_offset, col_offset) = (0, 0, 0);
            }
            (line_offset, col_offset) = advance(&css[at..p.start], line_offset, col_offset);
            at = p.start;
            p.line_offset = line_offset;
            p.col_offset = col_offset;
            let last = css[..p.end]
                .char_indices()
                .next_back()
                .map_or(p.start, |(i, _)| i.max(p.start));
            let (end_line, end_col) = advance(&css[p.start..last], line_offset, col_offset);
            let width = css[last..p.end].chars().next().map_or(1, char::len_utf16);
            p.end_line_offset = end_line;
            p.end_col_offset = end_col + width - 1;
        }
    }

    fn check_block(
        css: &str,
        tokens: &[Token],
        from: usize,
        to: usize,
        problems: &mut Vec<BodyStyleProblem>,
    ) {
        let mut i = from;
        while i < to {
            let token = &tokens[i];
            let ttype = token.token_type;

            if matches!(
                ttype,
                TokenType::Whitespace
                    | TokenType::Semicolon
                    | TokenType::RightBrace
                    | TokenType::Cdo
                    | TokenType::Cdc
            ) {
                i += 1;
                continue;
            }

            let scan_start = if matches!(ttype, TokenType::AtKeyword) {
                i + 1
            } else {
                i
            };
            let stop = Self::scan(tokens, scan_start, to);
            let has_block = stop < to && tokens[stop].token_type == TokenType::LeftBrace;
            let next = if has_block {
                Self::find_close(tokens, stop, to) + 1
            } else {
                stop + 1
            };

            match ttype {
                TokenType::AtKeyword => {
                    let name = token.value.to_ascii_lowercase();
                    if name == "import" {
                        problems.push(Self::make_problem(
                            css,
                            ProblemKind::AtRule,
                            token.start,
                            token.end,
                        ));
                    } else if name == "scope" {
                        let mut open = i + 1;
                        while open < stop && tokens[open].token_type == TokenType::Whitespace {
                            open += 1;
                        }
                        if open < stop && tokens[open].token_type == TokenType::LeftParen {
                            let close =
                                Self::find_close(tokens, open, stop).min(stop.saturating_sub(1));
                            let end_pos = tokens[close].end;
                            problems.push(Self::make_problem(
                                css,
                                ProblemKind::ScopeStart,
                                tokens[open].start,
                                end_pos,
                            ));
                        }
                    } else if GROUPING_RULES.contains(&name.as_str()) && has_block {
                        let inner_end = next.saturating_sub(1);
                        if stop + 1 < inner_end {
                            Self::check_block(css, tokens, stop + 1, inner_end, problems);
                        }
                    }
                }
                _ => {
                    // Style rule
                    if has_block && stop > i {
                        let end_offset = Self::last_non_whitespace(tokens, i, stop);
                        problems.push(Self::make_problem(
                            css,
                            ProblemKind::StyleRule,
                            token.start,
                            end_offset,
                        ));
                    }
                }
            }

            i = next;
        }
    }

    fn scan(tokens: &[Token], from: usize, to: usize) -> usize {
        let mut depth: usize = 0;
        for (i, tok) in tokens.iter().enumerate().take(to).skip(from) {
            let ttype = tok.token_type;
            if depth == 0 && (ttype == TokenType::Semicolon || ttype == TokenType::LeftBrace) {
                return i;
            }
            match ttype {
                TokenType::LeftBracket | TokenType::LeftParen | TokenType::Function => {
                    depth += 1;
                }
                TokenType::RightBracket | TokenType::RightParen => {
                    depth = depth.saturating_sub(1);
                }
                TokenType::RightBrace if depth == 0 => {
                    return i;
                }
                _ => {}
            }
        }
        to
    }

    fn find_close(tokens: &[Token], open: usize, to: usize) -> usize {
        let mut depth: usize = 0;
        for (i, tok) in tokens.iter().enumerate().take(to).skip(open) {
            match tok.token_type {
                TokenType::LeftBrace
                | TokenType::LeftBracket
                | TokenType::LeftParen
                | TokenType::Function => {
                    depth += 1;
                }
                TokenType::RightBrace | TokenType::RightBracket | TokenType::RightParen => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return i;
                    }
                }
                _ => {}
            }
        }
        to.saturating_sub(1)
    }

    fn last_non_whitespace(tokens: &[Token], from: usize, to: usize) -> usize {
        let mut last = to.saturating_sub(1);
        while last > from && tokens[last].token_type == TokenType::Whitespace {
            last -= 1;
        }
        tokens[last].end
    }

    fn make_problem(css: &str, kind: ProblemKind, start: usize, end: usize) -> BodyStyleProblem {
        let safe_end = end.min(css.len());
        let safe_start = start.min(safe_end);
        let raw = &css[safe_start..safe_end];
        let text = raw.split_whitespace().collect::<Vec<_>>().join(" ");

        // `set_offsets` fills in the line and column offsets.
        BodyStyleProblem {
            kind,
            text,
            line_offset: 0,
            col_offset: 0,
            end_line_offset: 0,
            end_col_offset: 0,
            start: safe_start,
            end: safe_end,
        }
    }

    pub fn to_messages(
        problems: Vec<BodyStyleProblem>,
        style_line: usize,
        style_col: usize,
        mut origin: Option<&mut StyleSource>,
    ) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        for p in problems {
            // Java `reportBodyStyleProblems`: the sheet's first line is offset
            // by the start tag's column.
            let place = |line_offset: usize, col_offset: usize| {
                let col = col_offset + 1 + if line_offset == 0 { style_col } else { 0 };
                (style_line + line_offset, col)
            };
            let (first_line, first_column, last_line, last_column) = origin
                .as_deref_mut()
                .and_then(|origin| origin.range(p.start, p.end))
                .unwrap_or_else(|| {
                    let (line, col) = place(p.line_offset, p.col_offset);
                    let (end_line, end_col) = place(p.end_line_offset, p.end_col_offset);
                    (line, col, end_line, end_col)
                });

            let text = match p.kind {
                ProblemKind::StyleRule => format!(
                    "Style rule “{}” not allowed outside an “@scope” rule in a “style” element in “body”.",
                    p.text
                ),
                ProblemKind::ScopeStart => format!(
                    "Rule “@scope” with a scope start (“{}”) not allowed outside another “@scope” rule in a “style” element in “body”.",
                    p.text
                ),
                ProblemKind::AtRule => format!(
                    "Rule “{}” not allowed in a “style” element in “body”.",
                    p.text
                ),
            };

            let mut msg = VNuMessage::error(text, last_line, last_column);
            msg.first_line = Some(first_line);
            // One character is a point: Java gives it only a last position.
            msg.first_column =
                ((first_line, first_column) != (last_line, last_column)).then_some(first_column);
            msgs.push(msg);
        }
        msgs
    }
}

/// The line and column offsets past `text`, from `line` and `col`.
fn advance(text: &str, mut line: usize, mut col: usize) -> (usize, usize) {
    for c in text.chars() {
        if c == '\n' {
            line += 1;
            col = 0;
        } else {
            col += c.len_utf16();
        }
    }
    (line, col)
}

impl StyleSource<'_> {
    /// (first line, first column, last line, last column) of the CSS bytes
    /// `start..end`, the last column at their last character.
    fn range(&mut self, start: usize, end: usize) -> Option<(usize, usize, usize, usize)> {
        let first = self.source_offset(start);
        let text = self.source.get(first..self.source_offset(end))?;
        let last = first + text.char_indices().next_back()?.0;
        let (first_line, first_column) = self.position(first);
        let (last_line, last_column) = self.position(last);
        Some((first_line, first_column, last_line, last_column))
    }

    /// Source offset of the CSS byte `css_offset`. The parser read each CRLF or
    /// CR of the source as one LF.
    fn source_offset(&self, css_offset: usize) -> usize {
        self.offset + css_offset + self.crlf.partition_point(|&p| p < css_offset)
    }

    /// The source from `offset` on, when it reads as `css`, each CRLF or CR as
    /// one LF.
    pub fn new<'a>(
        source: &'a str,
        line_index: &'a LineIndex,
        offset: usize,
        css: &str,
    ) -> Option<StyleSource<'a>> {
        let mut src = source
            .as_bytes()
            .get(offset..)
            .unwrap_or_default()
            .iter()
            .peekable();
        let mut crlf = Vec::new();
        for (i, &b) in css.as_bytes().iter().enumerate() {
            match src.next() {
                Some(b'\r') if b == b'\n' => {
                    if src.next_if_eq(&&b'\n').is_some() {
                        crlf.push(i);
                    }
                }
                Some(&s) if s == b => {}
                _ => return None,
            }
        }
        Some(StyleSource {
            source,
            line_index,
            offset,
            columns: Utf16Columns::default(),
            crlf,
        })
    }

    fn position(&mut self, offset: usize) -> (usize, usize) {
        let line = self.line_index.location(offset).line;
        let column = self.columns.column(self.line_index, self.source, offset);
        (line, column)
    }
}
