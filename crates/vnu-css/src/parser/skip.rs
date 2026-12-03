//! The `JAVACODE` productions of `CssParser.jj` that skip input during error
//! recovery, and the string converters.

use super::{PErr, PResult, Parser};
use crate::lexer::kind;
use crate::values::string_utils::{self, java_trim};

/// The kinds `skip_to_matching_paren` and `pseudo_element_args` count as an
/// opening parenthesis.
pub(super) fn is_open_paren(k: u16) -> bool {
    matches!(
        k,
        kind::LPAREN
            | kind::FUNCTION
            | kind::FUNCTIONLANG
            | kind::FUNCTIONDIR
            | kind::FUNCTIONIS
            | kind::FUNCTIONWHERE
            | kind::FUNCTIONHAS
            | kind::FUNCTIONHOST
            | kind::FUNCTIONHOSTCONTEXT
            | kind::FUNCTIONSLOTTED
            | kind::FUNCTIONNTHCHILD
            | kind::FUNCTIONNTHLASTCHILD
            | kind::FUNCTIONNTHCOL
            | kind::FUNCTIONNTHLASTCOL
            | kind::FUNCTIONNTHOFTYPE
            | kind::FUNCTIONNTHLASTOFTYPE
            | kind::FUNCTIONNOT
            | kind::FUNCTIONCALC
            | kind::FUNCTIONMATHN
            | kind::FUNCTIONMATH1
            | kind::FUNCTIONMATH2
            | kind::FUNCTIONCLAMP
            | kind::FUNCTIONROUND
            | kind::FUNCTIONATTR
            | kind::FUNCTIONVAR
            | kind::FUNCTIONENV
    )
}

impl Parser {
    /// `skipStatement()`: `None` when there is nothing left (Java `null`).
    pub(super) fn skip_statement(&mut self) -> PResult<Option<String>> {
        let mut s = String::new();
        if let Some(i) = self.image_opt(self.token) {
            s.push_str(i);
        }
        let mut first = true;
        let mut tok;
        loop {
            match self.skip_statement_step(&mut s, first) {
                Ok(Step::Next) => {}
                Ok(Step::Null) => return Ok(None),
                Ok(Step::Done(t)) => {
                    tok = t;
                    break;
                }
                Err(PErr::TokenMgr(_)) => match self.read_char() {
                    Some(c) => {
                        s.push(c);
                        continue;
                    }
                    None => return Ok(Some(java_trim(&s).to_string())),
                },
                Err(e) => return Err(e),
            }
            first = false;
        }
        // Skip white space.
        while self.kind(tok) == kind::S {
            self.get_next_token()?;
            tok = self.get_token(1)?;
        }
        Ok(Some(java_trim(&s).to_string()))
    }

    fn skip_statement_step(&mut self, s: &mut String, first: bool) -> PResult<Step> {
        let tok = self.get_token(1)?;
        match self.kind(tok) {
            kind::EOF => {
                return Ok(if first { Step::Null } else { Step::Done(tok) });
            }
            kind::LBRACE => {
                s.push_str(self.image(tok));
                self.get_next_token()?;
                let inner = self.skip_to_matching_brace()?;
                s.push_str(&inner);
                self.get_next_token()?;
                return Ok(Step::Done(self.get_token(1)?));
            }
            kind::RBRACE | kind::SEMICOLON => {
                s.push_str(self.image(tok));
                self.get_next_token()?;
                return Ok(Step::Done(self.get_token(1)?));
            }
            kind::SCO => {
                // An unterminated comment: eat everything.
                loop {
                    let t = self.get_next_token()?;
                    if self.kind(t) == kind::EOF {
                        return Ok(Step::Done(t));
                    }
                }
            }
            _ => s.push_str(self.image(tok)),
        }
        self.get_next_token()?;
        Ok(Step::Next)
    }

    /// `skip_to_matching_brace()`.
    pub(super) fn skip_to_matching_brace(&mut self) -> PResult<String> {
        let mut s = String::new();
        let mut nesting = 1;
        loop {
            let tok = self.get_token(1)?;
            match self.kind(tok) {
                kind::EOF => break,
                kind::LBRACE => nesting += 1,
                kind::RBRACE => {
                    nesting -= 1;
                    if nesting == 0 {
                        s.push_str(self.image(tok));
                        break;
                    }
                }
                _ => {}
            }
            s.push_str(self.image(tok));
            self.get_next_token()?;
        }
        Ok(s)
    }

    /// `pseudo_element_args()`: the argument of a functional pseudo-element
    /// as written, up to the closing parenthesis (not consumed).
    pub(super) fn pseudo_element_args(&mut self) -> PResult<String> {
        let mut s = String::new();
        let mut prev = self.token;
        let mut nesting = 1;
        loop {
            let tok = self.get_token(1)?;
            let k = self.kind(tok);
            if matches!(k, kind::EOF | kind::LBRACE | kind::RBRACE | kind::SEMICOLON) {
                break;
            }
            if k == kind::RPAREN {
                nesting -= 1;
            } else if is_open_paren(k) {
                nesting += 1;
            }
            if nesting == 0 {
                break;
            }
            if k == kind::S {
                s.push(' ');
            } else {
                let (t, p) = (&self.slots[tok].tok, &self.slots[prev].tok);
                if t.begin_line != p.end_line || t.begin_column != p.end_column + 1 {
                    s.push_str("  ");
                }
                s.push_str(self.image(tok));
            }
            prev = tok;
            self.get_next_token()?;
        }
        Ok(s)
    }

    /// `skip_to_matching_paren()`.
    pub(super) fn skip_to_matching_paren(&mut self) -> PResult<String> {
        let mut s = String::new();
        let mut nesting = 1;
        while nesting > 0 {
            let tok = self.get_token(1)?;
            let k = self.kind(tok);
            if k == kind::EOF {
                break;
            }
            if is_open_paren(k) {
                s.push_str(self.image(tok));
                nesting += 1;
                self.get_next_token()?;
                continue;
            }
            if k == kind::RPAREN {
                nesting -= 1;
                if nesting == 0 {
                    break;
                }
            }
            s.push_str(self.image(tok));
            self.get_next_token()?;
        }
        Ok(s)
    }

    /// `skipAfterExpression(e)`: skip to the end of the declaration, then
    /// report `e`.
    pub(super) fn skip_after_expression(&mut self, e: PErr) -> PResult<()> {
        loop {
            match self.skip_after_expression_step() {
                Ok(true) => continue,
                Ok(false) => break,
                Err(PErr::TokenMgr(_)) => {
                    if self.read_char().is_none() {
                        break;
                    }
                }
                Err(e) => return Err(e),
            }
        }
        self.add_error(e);
        Ok(())
    }

    /// One turn of the `skipAfterExpression` loop: `false` at its end.
    fn skip_after_expression_step(&mut self) -> PResult<bool> {
        let t = self.get_token(1)?;
        match self.kind(t) {
            kind::LBRACE => {
                self.get_next_token()?;
                self.skip_to_matching_brace()?;
                self.get_next_token()?;
                self.get_token(1)?;
                Ok(true)
            }
            kind::SEMICOLON | kind::RBRACE | kind::EOF => Ok(false),
            _ => {
                self.get_next_token()?;
                self.get_token(1)?;
                Ok(true)
            }
        }
    }

    pub(super) fn convert_string_index(
        &self,
        s: &str,
        start: usize,
        len: usize,
        escape_first: bool,
    ) -> PResult<String> {
        string_utils::convert_string_index(s, start, len, escape_first, &self.ac)
            .map_err(|_| invalid_string())
    }

    pub(super) fn convert_ident(&self, s: &str) -> PResult<String> {
        string_utils::convert_ident(s, &self.ac).map_err(|_| invalid_string())
    }

    pub(super) fn convert_class_ident(&self, s: &str) -> PResult<String> {
        string_utils::convert_class_ident(s, &self.ac).map_err(|_| invalid_string())
    }
}

enum Step {
    Next,
    /// `return null` (end of input on the first turn).
    Null,
    /// The loop is over; the token is `tok` for the white space skip.
    Done(usize),
}

fn invalid_string() -> PErr {
    PErr::Parse(Some("invalid string".to_string()))
}

/// `hexEscapeFirst(s)`.
pub(super) fn hex_escape_first(s: &str) -> String {
    let mut chars = s.chars();
    let first = chars.next().unwrap_or_default();
    let rest: String = chars.collect();
    let mut sb = format!("\\{:x}", first as u32);
    if rest.starts_with(|c: char| c.is_ascii_hexdigit()) {
        sb.push(' ');
    }
    sb.push_str(&rest);
    sb
}
