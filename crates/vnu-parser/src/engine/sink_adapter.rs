use super::dispatch::StreamingValidator;
use crate::treebuilder::TokenizerState;
use html5ever::tokenizer::states::RawKind;
use html5ever::tokenizer::{TagKind, Token, TokenSink, TokenSinkResult};
use std::cell::RefCell;

pub struct StreamingSink<'a> {
    pub inner: RefCell<StreamingValidator<'a>>,
}

impl<'a> TokenSink for StreamingSink<'a> {
    type Handle = ();

    fn adjusted_current_node_present_but_not_in_html_namespace(&self) -> bool {
        self.inner.borrow().in_foreign_content()
    }

    fn process_token(&self, token: Token, line_number: u64) -> TokenSinkResult<()> {
        let mut raw_kind = None;
        let line = line_number as usize;
        match token {
            Token::DoctypeToken(d) => {
                let mut inner = self.inner.borrow_mut();
                let (line, col) = inner.locate_doctype(line);
                inner.on_doctype(d, line, col);
            }
            Token::TagToken(tag) => match tag.kind {
                TagKind::StartTag => {
                    let attrs: Vec<(String, String)> = tag
                        .attrs
                        .into_iter()
                        .map(|a| (String::from(&*a.name.local), String::from(&*a.value)))
                        .collect();

                    let mut inner = self.inner.borrow_mut();
                    inner.end_text_chunk();
                    let (start_line, col) = inner.locate_start_tag(line, tag.name.as_ref());
                    let state = inner.on_start_tag(
                        String::from(&*tag.name),
                        attrs,
                        tag.self_closing,
                        start_line,
                        col,
                    );
                    // The tree builder knows the insertion mode and namespace, so it
                    // picks the tokenizer state.
                    raw_kind = state.map(|s| match s {
                        TokenizerState::Rcdata => TokenSinkResult::RawData(RawKind::Rcdata),
                        TokenizerState::Rawtext => TokenSinkResult::RawData(RawKind::Rawtext),
                        TokenizerState::ScriptData => TokenSinkResult::RawData(RawKind::ScriptData),
                        TokenizerState::Plaintext => TokenSinkResult::Plaintext,
                    });
                }
                TagKind::EndTag => {
                    let mut inner = self.inner.borrow_mut();
                    inner.end_text_chunk();
                    let col = inner.locate_end_tag(line, tag.name.as_ref());
                    inner.on_end_tag(tag.name.as_ref(), line, col);
                }
            },
            Token::CharacterTokens(text) => {
                self.inner.borrow_mut().on_characters(&text, line, 1);
            }
            Token::CommentToken(c) => {
                let mut inner = self.inner.borrow_mut();
                inner.end_text_chunk();
                inner.skip_comment(line);
                inner.on_comment(&c, line, 1);
            }
            Token::NullCharacterToken => {
                self.inner.borrow_mut().on_null_character(line, 1);
            }
            Token::ParseError(err) => {
                self.inner.borrow_mut().on_parse_error(err, line, 1);
            }
            Token::EOFToken => self.inner.borrow_mut().end_text_chunk(),
        }

        raw_kind.unwrap_or(TokenSinkResult::Continue)
    }
}
