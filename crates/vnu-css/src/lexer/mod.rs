//! The token manager of `org/w3c/css/parser/analyzer/CssParser.jj`.
//!
//! JavaCC picks the longest match over all tokens and, among equally long
//! matches, the token declared first. Every token is case-insensitive
//! (`IGNORE_CASE = true`). Each token is written here as a small regular
//! expression evaluated over sets of end positions, which gives exactly the
//! longest match without building the DFA.
//!
//! Positions follow `SimpleCharStream`: lines and columns start at 1, a tab is
//! one column, and columns count UTF-16 code units.

mod re;
mod tokens;

use std::sync::OnceLock;
use tokens::tokens;

/// Token kinds, with the ordinals of `CssParserConstants`.
pub mod kind {
    pub const EOF: u16 = 0;
    pub const COMMENT: u16 = 1;
    pub const S: u16 = 21;
    pub const SCO: u16 = 22;
    pub const CDO: u16 = 23;
    pub const CDC: u16 = 24;
    pub const INCLUDES: u16 = 25;
    pub const DASHMATCH: u16 = 26;
    pub const LBRACE: u16 = 27;
    pub const PLUS: u16 = 28;
    pub const MINUS: u16 = 29;
    pub const GREATER: u16 = 30;
    pub const GREATEREQ: u16 = 31;
    pub const COMMA: u16 = 32;
    pub const TILDE: u16 = 33;
    pub const TWOPIPES: u16 = 34;
    pub const AND: u16 = 35;
    pub const OR: u16 = 36;
    pub const ONLY: u16 = 37;
    pub const NOT: u16 = 38;
    pub const STRING: u16 = 39;
    pub const INVALID: u16 = 40;
    pub const IDENT: u16 = 41;
    pub const HASHIDENT: u16 = 42;
    pub const HASH: u16 = 43;
    pub const PROGID: u16 = 44;
    pub const DASHED_IDENT: u16 = 45;
    pub const RBRACE: u16 = 46;
    pub const PREFIXMATCH: u16 = 47;
    pub const SUFFIXMATCH: u16 = 48;
    pub const SUBSTRINGMATCH: u16 = 49;
    pub const EQ: u16 = 50;
    pub const SEMICOLON: u16 = 51;
    pub const DIV: u16 = 52;
    pub const LBRACKET: u16 = 53;
    pub const RBRACKET: u16 = 54;
    pub const ANY: u16 = 55;
    pub const DOT: u16 = 56;
    pub const RPAREN: u16 = 57;
    pub const LPAREN: u16 = 58;
    pub const COLON: u16 = 59;
    pub const URL: u16 = 60;
    pub const RELFONTLENGTH: u16 = 61;
    pub const RELVIEWLENGTH: u16 = 62;
    pub const ABSOLUTLENGTH: u16 = 63;
    pub const FLEX: u16 = 64;
    pub const ANGLE: u16 = 65;
    pub const SPL: u16 = 66;
    pub const ST: u16 = 67;
    pub const TIME: u16 = 68;
    pub const FREQ: u16 = 69;
    pub const RESOLUTION: u16 = 70;
    pub const AN: u16 = 71;
    pub const DIMEN_9: u16 = 72;
    pub const DIMEN: u16 = 73;
    pub const PERCENTAGE: u16 = 74;
    pub const NUMBER: u16 = 75;
    pub const IMPORTANT_SYM: u16 = 76;
    pub const IMPORTANT_NOT: u16 = 77;
    pub const PSEUDOELEMENT_SYM: u16 = 78;
    pub const CHARSET_SYM: u16 = 79;
    pub const PAGE_SYM: u16 = 80;
    pub const PAGE_TOP_LEFT_CORNER: u16 = 81;
    pub const PAGE_RIGHT_BOTTOM: u16 = 96;
    pub const FONT_FACE_SYM: u16 = 97;
    pub const FONT_FEATURE_VALUES_SYM: u16 = 98;
    pub const FONT_PALETTE_VALUES_SYM: u16 = 99;
    pub const POSITION_TRY_SYM: u16 = 100;
    pub const STYLISTIC_SYM: u16 = 101;
    pub const HISTORICAL_FORMS_SYM: u16 = 102;
    pub const STYLESET_SYM: u16 = 103;
    pub const CHARACTER_VARIANT_SYM: u16 = 104;
    pub const SWASH_SYM: u16 = 105;
    pub const ORNAMENTS_SYM: u16 = 106;
    pub const ANNOTATION_SYM: u16 = 107;
    pub const IMPORT_SYM: u16 = 108;
    pub const NAMESPACE_SYM: u16 = 109;
    pub const MEDIA_SYM: u16 = 110;
    pub const KEYFRAMES_SYM: u16 = 111;
    pub const PREF_SYM: u16 = 112;
    pub const COLOR_PROFILE: u16 = 113;
    pub const A_COUNTER: u16 = 114;
    pub const COUNTER_STYLE_SYM: u16 = 115;
    pub const LAYER_SYM: u16 = 116;
    pub const SCOPE_SYM: u16 = 117;
    pub const PHONETIC_ALPHABET_SYM: u16 = 118;
    pub const SUPPORTS_SYM: u16 = 119;
    pub const VIEWPORT_SYM: u16 = 120;
    pub const ATKEYWORD: u16 = 121;
    pub const UNICODERANGE: u16 = 131;
    pub const FUNCTIONLANG: u16 = 132;
    pub const FUNCTIONDIR: u16 = 133;
    pub const FUNCTIONIS: u16 = 134;
    pub const FUNCTIONWHERE: u16 = 135;
    pub const FUNCTIONHAS: u16 = 136;
    pub const FUNCTIONSLOTTED: u16 = 137;
    pub const FUNCTIONHOST: u16 = 138;
    pub const FUNCTIONHOSTCONTEXT: u16 = 139;
    pub const FUNCTIONNTHCHILD: u16 = 140;
    pub const FUNCTIONNTHLASTCHILD: u16 = 141;
    pub const FUNCTIONNTHCOL: u16 = 142;
    pub const FUNCTIONNTHLASTCOL: u16 = 143;
    pub const FUNCTIONNTHOFTYPE: u16 = 144;
    pub const FUNCTIONNTHLASTOFTYPE: u16 = 145;
    pub const FUNCTIONNOT: u16 = 146;
    pub const FUNCTIONCALC: u16 = 147;
    pub const FUNCTIONMATHN: u16 = 148;
    pub const FUNCTIONMATH1: u16 = 149;
    pub const FUNCTIONMATH2: u16 = 150;
    pub const FUNCTIONROUND: u16 = 151;
    pub const FUNCTIONCLAMP: u16 = 152;
    pub const FUNCTIONATTR: u16 = 153;
    pub const FUNCTIONVAR: u16 = 154;
    pub const FUNCTIONENV: u16 = 155;
    pub const FUNCTIONANCHOR: u16 = 156;
    pub const FUNCTIONANCHORSIZE: u16 = 157;
    pub const FUNCTIONLAYER: u16 = 158;
    pub const FUNCTIONSELECTOR: u16 = 159;
    pub const FUNCTIONATRULE: u16 = 160;
    pub const FUNCTION: u16 = 161;
    pub const HTMLSTARTTAG: u16 = 162;
    pub const HTMLENDTAG: u16 = 163;
    /// The literal `"layer"` of `importDeclaration`.
    pub const LAYER: u16 = 164;
    pub const EXCLAMATION: u16 = 165;
    pub const DOLLAR: u16 = 166;
    pub const PERCENT: u16 = 167;
    pub const AMPERSAND: u16 = 168;
    pub const BACKQUOTE: u16 = 169;
    pub const QUESTION: u16 = 170;
    pub const LESS: u16 = 171;
    pub const PIPE: u16 = 172;
    pub const LESSEQ: u16 = 173;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: u16,
    pub image: String,
    pub begin_line: u32,
    pub begin_column: u32,
    pub end_line: u32,
    pub end_column: u32,
    /// Comments right before this token (JavaCC `specialToken` chain).
    pub special: Vec<Token>,
}

/// JavaCC `TokenMgrError`: no token matches at the current position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LexError {
    pub message: String,
}

/// `TokenMgrError.addEscapes`.
fn add_escapes(s: &str) -> String {
    let mut out = String::new();
    for u in s.encode_utf16() {
        match u {
            0x08 => out.push_str("\\b"),
            0x09 => out.push_str("\\t"),
            0x0a => out.push_str("\\n"),
            0x0c => out.push_str("\\f"),
            0x0d => out.push_str("\\r"),
            0x22 => out.push_str("\\\""),
            0x27 => out.push_str("\\'"),
            0x5c => out.push_str("\\\\"),
            u if !(0x20..=0x7e).contains(&u) => out.push_str(&format!("\\u{u:04x}")),
            u => out.push(u as u8 as char),
        }
    }
    out
}

/// For each ASCII char, the indices into [`tokens`] of the tokens that can
/// start with it, in declaration order.
fn ascii_candidates() -> &'static [Vec<usize>] {
    static TABLE: OnceLock<Vec<Vec<usize>>> = OnceLock::new();
    TABLE.get_or_init(|| {
        (0..128u8)
            .map(|b| {
                let all = tokens().iter().enumerate();
                all.filter(|(_, (_, re))| re.can_start(b as char))
                    .map(|(i, _)| i)
                    .collect()
            })
            .collect()
    })
}

#[derive(Debug)]
pub struct Lexer {
    chars: Vec<char>,
    /// Line and first/last UTF-16 column of every char.
    line: Vec<u32>,
    col: Vec<u32>,
    col_end: Vec<u32>,
    pos: usize,
}

impl Lexer {
    pub fn new(text: &str) -> Lexer {
        let chars: Vec<char> = text.chars().collect();
        let mut line = Vec::with_capacity(chars.len());
        let mut col = Vec::with_capacity(chars.len());
        let mut col_end = Vec::with_capacity(chars.len());
        let (mut l, mut c) = (1u32, 0u32);
        let (mut prev_cr, mut prev_lf) = (false, false);
        for &ch in &chars {
            let units = ch.len_utf16() as u32;
            // SimpleCharStream.UpdateLineColumn, run once per UTF-16 unit.
            c += 1;
            if prev_lf {
                prev_lf = false;
                l += 1;
                c = 1;
            } else if prev_cr {
                prev_cr = false;
                if ch == '\n' {
                    prev_lf = true;
                } else {
                    l += 1;
                    c = 1;
                }
            }
            match ch {
                '\r' => prev_cr = true,
                '\n' => prev_lf = true,
                _ => {}
            }
            line.push(l);
            col.push(c);
            c += units - 1;
            col_end.push(c);
        }
        Lexer {
            chars,
            line,
            col,
            col_end,
            pos: 0,
        }
    }

    pub fn chars(&self) -> &[char] {
        &self.chars
    }

    pub fn position(&self) -> usize {
        self.pos
    }

    pub fn set_position(&mut self, pos: usize) {
        self.pos = pos;
    }

    /// Line and first column of the char at `pos`.
    pub fn char_position(&self, pos: usize) -> (u32, u32) {
        (self.line[pos], self.col[pos])
    }

    fn last_char_position(&self) -> (u32, u32) {
        match self.chars.len() {
            0 => (0, 0),
            n => (self.line[n - 1], self.col_end[n - 1]),
        }
    }

    /// Longest match at `start`: `(kind, end)`, or the furthest char any
    /// partial match reached when nothing matches.
    ///
    /// Only the tokens that can start with the char at `start` are run (see
    /// [`re::Re::can_start`]), in declaration order.
    fn longest(&self, start: usize) -> Result<(u16, usize), usize> {
        let mut best: Option<(u16, usize)> = None;
        let mut reach = start;
        let mut try_token = |(k, re): &(u16, re::Re)| {
            let ends = re.run(&self.chars, &[start], &mut reach);
            if let Some(&end) = ends.last()
                && end > start
                && best.is_none_or(|(_, e)| end > e)
            {
                best = Some((*k, end));
            }
        };
        let c = self.chars[start];
        let all = tokens();
        if c.is_ascii() {
            for &i in &ascii_candidates()[c as usize] {
                try_token(&all[i]);
            }
        } else {
            all.iter()
                .filter(|(_, re)| re.can_start(c))
                .for_each(try_token);
        }
        best.ok_or(reach)
    }

    fn make(&self, kind: u16, start: usize, end: usize) -> Token {
        Token {
            kind,
            image: self.chars[start..end].iter().collect(),
            begin_line: self.line[start],
            begin_column: self.col[start],
            end_line: self.line[end - 1],
            end_column: self.col_end[end - 1],
            special: Vec::new(),
        }
    }

    /// `CssParserTokenManager.getNextToken`.
    pub fn next_token(&mut self) -> Result<Token, LexError> {
        let mut special = Vec::new();
        loop {
            let start = self.pos;
            if start >= self.chars.len() {
                let (l, c) = self.last_char_position();
                return Ok(Token {
                    kind: kind::EOF,
                    image: String::new(),
                    begin_line: l,
                    begin_column: c,
                    end_line: l,
                    end_column: c,
                    special,
                });
            }
            match self.longest(start) {
                Ok((k, end)) => {
                    let token = self.make(k, start, end);
                    self.pos = end;
                    if k == kind::COMMENT {
                        special.push(token);
                        continue;
                    }
                    return Ok(Token { special, ..token });
                }
                Err(reach) => return Err(self.lex_error(start, reach)),
            }
        }
    }

    /// The `TokenMgrError` of `getNextToken`. `reach` is the char that killed
    /// every match (or the input length). JavaCC then tries to read one more
    /// char: when the failing char is the last one, that read hits EOF and the
    /// error is reported as `<EOF>` one column after it.
    fn lex_error(&mut self, start: usize, reach: usize) -> LexError {
        let len = self.chars.len();
        let (line, column, encountered, cur_pos);
        if reach + 1 >= len {
            let last = len - 1;
            let ch = self.chars[last];
            if ch == '\n' || ch == '\r' {
                (line, column) = (self.line[last] + 1, 0);
            } else {
                (line, column) = (self.line[last], self.col_end[last] + 1);
            }
            encountered = "<EOF>".to_string();
            cur_pos = len - start;
            self.pos = len;
        } else {
            let ch = self.chars[reach];
            (line, column) = (self.line[reach], self.col[reach]);
            encountered = format!("'{}' ({}),", add_escapes(&ch.to_string()), ch as u32);
            cur_pos = reach - start + 1;
            self.pos = reach;
        }
        let mut message =
            format!("Lexical error at line {line}, column {column}.  Encountered: {encountered}");
        if cur_pos > 1 {
            let after: String = self.chars[start..self.pos.max(start)].iter().collect();
            if !after.is_empty() {
                message.push_str(&format!(" after prefix \"{}\"", add_escapes(&after)));
            }
        }
        LexError { message }
    }
}

#[cfg(test)]
mod tests {
    use super::kind::*;
    use super::*;

    fn kinds(text: &str) -> Vec<(u16, String)> {
        let mut lx = Lexer::new(text);
        let mut out = Vec::new();
        loop {
            let t = lx.next_token().unwrap();
            if t.kind == EOF {
                return out;
            }
            out.push((t.kind, t.image));
        }
    }

    #[test]
    fn longest_match_and_priority() {
        let k = kinds("p { color : red ; }");
        let got: Vec<u16> = k.iter().map(|x| x.0).collect();
        assert_eq!(
            got,
            [
                IDENT, LBRACE, S, IDENT, S, COLON, S, IDENT, S, SEMICOLON, S, RBRACE
            ]
        );
        assert_eq!(kinds("AND")[0].0, AND);
        assert_eq!(kinds("layer")[0].0, IDENT);
        assert_eq!(kinds("10px")[0].0, ABSOLUTLENGTH);
        assert_eq!(kinds("10foo")[0].0, DIMEN);
        assert_eq!(kinds("1e3")[0].0, DIMEN);
        assert_eq!(kinds("1.5")[0].0, NUMBER);
        assert_eq!(kinds("calc(")[0].0, FUNCTIONCALC);
        assert_eq!(kinds("foo(")[0].0, FUNCTION);
        assert_eq!(kinds("url( a.png )")[0].0, URL);
        assert_eq!(kinds("! important")[0].0, IMPORTANT_SYM);
        assert_eq!(kinds("#fff")[0].0, HASHIDENT);
        assert_eq!(kinds("#123")[0].0, HASH);
        assert_eq!(kinds("--x")[0].0, DASHED_IDENT);
        assert_eq!(kinds("U+0-7F")[0].0, UNICODERANGE);
        assert_eq!(kinds("\"abc")[0].0, INVALID);
        assert_eq!(kinds("@media")[0].0, MEDIA_SYM);
        assert_eq!(kinds("@foo")[0].0, ATKEYWORD);
    }

    #[test]
    fn first_char_filter_keeps_the_longest_match() {
        let text = "a{b:c}@media x{} url( a ) 1e3px #fff --v:calc(1+2) U+0-7F \
                    /* c */ \"s\" 'u \\41 \u{e9}t\u{fc} \u{1}^ <!-- --> ~= |= !important";
        let lx = Lexer::new(text);
        for start in 0..lx.chars.len() {
            let mut best: Option<(u16, usize)> = None;
            let mut reach = start;
            for (k, re) in tokens() {
                let ends = re.run(&lx.chars, &[start], &mut reach);
                if let Some(&end) = ends.last()
                    && end > start
                    && best.is_none_or(|(_, e)| end > e)
                {
                    best = Some((*k, end));
                }
            }
            assert_eq!(lx.longest(start), best.ok_or(reach), "at {start}");
        }
    }

    #[test]
    fn comments_are_special_tokens() {
        let mut lx = Lexer::new("/* a */b");
        let t = lx.next_token().unwrap();
        assert_eq!(t.kind, IDENT);
        assert_eq!(t.special.len(), 1);
        assert_eq!((t.begin_line, t.begin_column), (1, 8));
    }

    #[test]
    fn positions_follow_simple_char_stream() {
        let mut lx = Lexer::new("a\r\nb\n\tc");
        let a = lx.next_token().unwrap();
        let s = lx.next_token().unwrap();
        let b = lx.next_token().unwrap();
        assert_eq!((a.begin_line, a.begin_column), (1, 1));
        assert_eq!((s.end_line, s.end_column), (1, 3));
        assert_eq!((b.begin_line, b.begin_column), (2, 1));
        lx.next_token().unwrap();
        let c = lx.next_token().unwrap();
        assert_eq!((c.begin_line, c.begin_column), (3, 2));
    }

    #[test]
    fn lexical_errors() {
        let mut lx = Lexer::new("a ^b ");
        lx.next_token().unwrap();
        lx.next_token().unwrap();
        let e = lx.next_token().unwrap_err();
        assert_eq!(
            e.message,
            "Lexical error at line 1, column 4.  Encountered: 'b' (98), after prefix \"^\""
        );
        assert_eq!(lx.position(), 3);
        let mut lx = Lexer::new("\u{1}");
        assert_eq!(
            lx.next_token().unwrap_err().message,
            "Lexical error at line 1, column 2.  Encountered: <EOF>"
        );
        let e = Lexer::new("#").next_token().unwrap_err();
        assert_eq!(
            e.message,
            "Lexical error at line 1, column 2.  Encountered: <EOF>"
        );
    }
}
