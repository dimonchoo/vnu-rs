use crate::context::LineIndex;
use vnu_core::VNuMessage;

pub fn handle_comment(
    bytes: &[u8],
    start: usize,
    open_comments: &mut usize,
    close_comments: &mut usize,
    line_index: &LineIndex,
    msgs: &mut Vec<VNuMessage>,
) -> usize {
    *open_comments += 1;
    let after_open = &bytes[start + 4..];

    // Find end of comment
    let end_pos = after_open.windows(3).position(|w| w == b"-->");

    if let Some(pos) = end_pos {
        *close_comments += 1;
        let comment_body = &after_open[..pos];
        if let Some(at) = consecutive_hyphens(&after_open[..pos + 2]) {
            let loc = line_index.location(start + 4 + at);
            let mut msg = VNuMessage::warning(
                "The document is not mappable to XML 1.0 due to two consecutive hyphens in a comment.",
                loc.line,
                loc.col,
            );
            msg.first_line = None;
            msg.first_column = None;
            msgs.push(msg);
        }
        if comment_body.windows(4).any(|w| w == b"<!--") {
            msgs.push(VNuMessage::error(
                "Saw “<!--” within a comment. Probable cause: Nested comment (not allowed)."
                    .to_string(),
                1,
                1,
            ));
        }
        if comment_body.windows(4).any(|w| w == b"--!>")
            || after_open.windows(4).any(|w| w == b"--!>")
        {
            msgs.push(VNuMessage::error(
                "Premature end of comment. Use “-->” to end a comment properly.".to_string(),
                1,
                1,
            ));
        }
        4 + pos + 3
    } else {
        // EOF inside comment
        if after_open.windows(4).any(|w| w == b"<!--") {
            msgs.push(VNuMessage::error(
                "Saw “<!--” within a comment. Probable cause: Nested comment (not allowed)."
                    .to_string(),
                1,
                1,
            ));
        }
        bytes.len() - start
    }
}

/// Offset in `body` (the comment after `<!--`, up to its closing `>`) of the
/// character that Java's tokenizer sees after `--` inside the comment, where it
/// warns once per comment.
fn consecutive_hyphens(body: &[u8]) -> Option<usize> {
    enum State {
        Comment,
        EndDash,
        End,
        EndBang,
    }
    let mut state = State::Comment;
    for (i, &b) in body.iter().enumerate() {
        state = match (state, b) {
            (State::End, b'!') => State::EndBang,
            (State::End, _) => return Some(i),
            (State::EndDash, b'-') => State::End,
            (_, b'-') => State::EndDash,
            _ => State::Comment,
        };
    }
    None
}
