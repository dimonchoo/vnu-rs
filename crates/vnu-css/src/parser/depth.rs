//! Not in Java: a guard against nesting so deep that the recursive descent
//! parser, its syntactic lookahead included, would overflow the stack. Java's
//! parser has no limit and fails with a `StackOverflowError` instead.

use super::{ErrKind, PErr, Parser, RawError};
use crate::util::InvalidParam;

/// Text nested deeper than this is not parsed. Safe on a 2 MiB thread stack
/// in a debug build, where `f(` nesting overflows past about 80 levels.
pub(super) const MAX_NESTING: usize = 64;

/// Not in Java either: a selector is a linked list of compound selectors that
/// is dropped, compared and printed recursively, so a selector with more
/// combinators than this is reported and skipped.
pub(super) const MAX_COMBINATORS: usize = 64;

pub(super) fn too_many_combinators() -> PErr {
    PErr::Invalid(InvalidParam {
        error_type: "combinators".to_string(),
        message: format!(
            "Parse Error. Selectors with more than {MAX_COMBINATORS} combinators are not checked."
        ),
    })
}

/// The index of the `(`, `[` or `{` that opens nesting level
/// `MAX_NESTING + 1`, outside comments and strings.
fn too_deep_at(chars: &[char]) -> Option<usize> {
    let mut depth = 0usize;
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '\\' => i += 1,
            '/' if chars.get(i + 1) == Some(&'*') => {
                i += 2;
                while i < chars.len() && !(chars[i] == '*' && chars.get(i + 1) == Some(&'/')) {
                    i += 1;
                }
                i += 1;
            }
            quote @ ('"' | '\'') => {
                i += 1;
                while i < chars.len() && chars[i] != quote && chars[i] != '\n' {
                    if chars[i] == '\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            '(' | '[' | '{' => {
                depth += 1;
                if depth > MAX_NESTING {
                    return Some(i);
                }
            }
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            _ => {}
        }
        i += 1;
    }
    None
}

impl Parser {
    /// Reports nesting deeper than [`MAX_NESTING`] as one error at the
    /// opener that goes too deep; `true` when the text must not be parsed.
    pub(super) fn nesting_too_deep(&mut self) -> bool {
        let Some(at) = too_deep_at(self.lexer.chars()) else {
            return false;
        };
        let (line, column) = self.lexer.char_position(at);
        self.errors.push(RawError {
            begin_line: line,
            begin_column: column,
            end_line: line,
            end_column: column,
            kind: ErrKind::Direct(Some(format!(
                "Parse Error. Nesting deeper than {MAX_NESTING} levels is not checked."
            ))),
        });
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deep(text: &str) -> Option<usize> {
        too_deep_at(&text.chars().collect::<Vec<_>>())
    }

    #[test]
    fn counts_only_real_nesting() {
        let open = "(".repeat(MAX_NESTING);
        assert_eq!(deep(&open), None);
        assert_eq!(deep(&format!("{open}(")), Some(MAX_NESTING));
        assert_eq!(deep(&"()".repeat(MAX_NESTING * 2)), None);
        assert_eq!(deep(&format!("{open}/* ( */\"(\"'['\\{{")), None);
    }
}
