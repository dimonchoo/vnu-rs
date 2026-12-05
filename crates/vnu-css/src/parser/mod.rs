//! `org.w3c.css.parser.analyzer.CssParser` (the JavaCC grammar
//! `CssParser.jj`), with the glue of `CssFouffa`, `StyleSheetParser` and the
//! way v.Nu (`Assertions`) turns a `CssError` into a message.
//!
//! The parser emulates the generated JavaCC runtime: a linked token list
//! (here an arena of slots), `jj_consume_token`, `getToken`, `jj_2_N`
//! syntactic lookahead and `LookaheadSuccess`, so that the error recovery
//! paths and the position of every error match the Java validator.

mod declaration;
mod declaration_functions;
mod declaration_values;
mod depth;
mod lookahead;
mod math;
mod math_functions;
mod selector;
mod skip;
mod stylesheet;
#[cfg(test)]
mod tests;
mod unescape;

use crate::atrules::AtRule;
use crate::lexer::{Lexer, Token, kind};
use crate::util::{ApplContext, InvalidParam};
use crate::values::ValueError;
use crate::values::string_utils::java_trim;

/// An error as v.Nu reports it, with positions relative to the CSS text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CssError {
    pub begin_line: u32,
    pub begin_column: u32,
    pub end_line: u32,
    pub end_column: u32,
    /// `CSS: ` followed by the text v.Nu builds from the exception.
    pub message: String,
}

/// Check the contents of a `style` element.
pub fn check_style_sheet(text: &str) -> Vec<CssError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let (text, line_offset) = match text.strip_prefix('\n') {
        Some(rest) => (rest, 1),
        None => (text, 0),
    };
    // v.Nu builds `new StyleSheetParser(ac, true)`: the text counts as
    // preprocessed, so no `UnescapeFilterReader` runs.
    let mut p = Parser::new(text, "file://localhost/StyleElement");
    p.parse_style();
    p.errors
        .into_iter()
        .filter_map(|e| {
            let begin_line = e.begin_line + line_offset;
            if begin_line == 0 {
                return None;
            }
            finish(e.kind).map(|message| CssError {
                begin_line,
                begin_column: e.begin_column,
                end_line: e.end_line + line_offset,
                end_column: e.end_column,
                message,
            })
        })
        .collect()
}

/// Check the value of a `style` attribute.
pub fn check_style_attribute(text: &str) -> Vec<CssError> {
    // v.Nu hands the parser the UTF-8 bytes, which it reads as ISO-8859-1.
    let text: String = text.bytes().map(char::from).collect();
    let mut p = Parser::new(&text, "file://localhost/StyleAttribute");
    p.parse_style_attribute();
    p.errors
        .into_iter()
        .filter_map(|e| {
            finish(e.kind).map(|message| CssError {
                begin_line: e.begin_line,
                begin_column: e.begin_column,
                end_line: e.end_line,
                end_column: e.end_column,
                message,
            })
        })
        .collect()
}

/// `nu.validator.datatype.MediaQuery`: the message of the first error in
/// `@media <text> {}`, `None` when the media query list is valid.
pub fn check_media_query(text: &str) -> Option<String> {
    // `new StyleSheetParser(ac)` leaves the text not preprocessed, so the
    // `UnescapeFilterReader` runs.
    let style = unescape::unescape(&format!("@media {text} {{}}"));
    let mut p = Parser::new(&style, "file://localhost/StyleElement");
    p.parse_style();
    p.errors
        .into_iter()
        .find_map(|e| media_query_message(e.kind))
}

/// `MediaQuery.checkValid`: unlike `Assertions`, the message is not trimmed
/// and always gets a full stop.
fn media_query_message(kind: ErrKind) -> Option<String> {
    let message = match kind {
        ErrKind::Wrapped {
            property,
            unrecognize,
            message,
        } => {
            let css = message.unwrap_or_else(|| {
                if unrecognize {
                    "Parse Error".to_string()
                } else {
                    String::new()
                }
            });
            if css.is_empty() {
                return None;
            }
            match property {
                Some(p) => format!("\u{201c}{p}\u{201d}: {css}."),
                None => format!("{css}."),
            }
        }
        ErrKind::Direct(message) => message?,
    };
    (!message.is_empty()).then_some(message)
}

/// `Assertions`: the message of a `CssError`, `None` when v.Nu drops it.
fn finish(kind: ErrKind) -> Option<String> {
    let message = match kind {
        ErrKind::Wrapped {
            property,
            unrecognize,
            message,
        } => {
            let css = message.unwrap_or_else(|| {
                if unrecognize {
                    "Parse Error".to_string()
                } else {
                    String::new()
                }
            });
            if css.is_empty() {
                return None;
            }
            let mut m = match property {
                Some(p) => format!("\u{201c}{p}\u{201d}: "),
                None => String::new(),
            };
            m.push_str(java_trim(&css));
            if !m.ends_with('.') {
                m.push('.');
            }
            m
        }
        ErrKind::Direct(message) => message?,
    };
    if message.is_empty() {
        return None;
    }
    Some(format!("CSS: {message}"))
}

/// How the error reaches v.Nu.
#[derive(Clone, Debug)]
enum ErrKind {
    /// `addError(e, ...)`: a `CssParseException` wrapping `e`.
    Wrapped {
        property: Option<String>,
        /// A plain `ParseException`: `generator.unrecognize`.
        unrecognize: bool,
        message: Option<String>,
    },
    /// A `CssError` built on an exception directly: its message as is.
    Direct(Option<String>),
}

#[derive(Clone, Debug)]
struct RawError {
    begin_line: u32,
    begin_column: u32,
    end_line: u32,
    end_column: u32,
    kind: ErrKind,
}

/// The exceptions a production can throw.
#[derive(Clone, Debug)]
pub(crate) enum PErr {
    /// `ParseException`; `None` for a generated one or `new ParseException()`.
    Parse(Option<String>),
    /// `InvalidParamException` (a `ParseException` subclass in the grammar's
    /// `catch` clauses) or a runtime exception carried as one.
    Invalid(InvalidParam),
    /// Any other runtime exception (`NullPointerException`, ...).
    Runtime(Option<String>),
    /// `TokenMgrError`, which only some productions catch.
    TokenMgr(String),
    /// `WarningParamException` (an `InvalidParamException`): `term` throws
    /// it for `PROGID` / `IMPORTANT_NOT`, `expr` catches it. v.Nu shows no
    /// warnings, so `add_error` drops it.
    Warning,
}

impl From<InvalidParam> for PErr {
    fn from(e: InvalidParam) -> Self {
        PErr::Invalid(e)
    }
}

impl From<ValueError> for PErr {
    fn from(e: ValueError) -> Self {
        PErr::Invalid(InvalidParam::from(e))
    }
}

impl PErr {
    /// Whether `catch (ParseException e)` catches it.
    fn is_parse(&self) -> bool {
        match self {
            PErr::Parse(_) | PErr::Warning => true,
            PErr::Invalid(e) => !e.is_java_runtime(),
            _ => false,
        }
    }
}

type PResult<T> = Result<T, PErr>;

/// `LookaheadSuccess` or a `TokenMgrError` during a syntactic lookahead.
#[derive(Debug)]
enum Stop {
    Success,
    Lex(String),
}

/// The result of a `jj_3_*` routine: `true` means the lookahead failed.
type La = Result<bool, Stop>;

/// A token in the arena; `next` is JavaCC's `Token.next`.
#[derive(Clone, Debug)]
struct Slot {
    tok: Token,
    /// `image == null` (the start token and `rejectToken`'s fake).
    null_image: bool,
    next: Option<usize>,
}

pub(crate) struct Parser {
    lexer: Lexer,
    slots: Vec<Slot>,
    token: usize,
    scanpos: usize,
    lastpos: usize,
    la: i32,
    looking_ahead: bool,
    errors: Vec<RawError>,
    ac: ApplContext,
    /// `currentProperty`.
    current_property: Option<String>,
    /// `getAtRule()` (`None` for a style sheet, `@media all` inside a
    /// `style` attribute).
    at_rule: Option<AtRule>,
    /// `nestingParents != null`.
    nesting_parents: bool,
    in_scope_body: bool,
    charset_declared: bool,
    reinited: bool,
    /// `markRule`.
    mark_rule: bool,
    /// `hasNestingSelector`.
    has_nesting_selector: bool,
    /// `validSelector`: `false` skips the next declaration block.
    valid_selector: bool,
    /// The namespace prefixes declared so far.
    namespaces: Vec<String>,
}

impl Parser {
    fn new(text: &str, fake_url: &str) -> Parser {
        let start = Slot {
            tok: Token {
                kind: 0,
                image: String::new(),
                begin_line: 0,
                begin_column: 0,
                end_line: 0,
                end_column: 0,
                special: Vec::new(),
            },
            null_image: true,
            next: None,
        };
        Parser {
            lexer: Lexer::new(text),
            slots: vec![start],
            token: 0,
            scanpos: 0,
            lastpos: 0,
            la: 0,
            looking_ahead: false,
            errors: Vec::new(),
            ac: ApplContext {
                fake_url: fake_url.to_string(),
                ..ApplContext::default()
            },
            current_property: None,
            at_rule: None,
            nesting_parents: false,
            in_scope_body: false,
            charset_declared: false,
            reinited: false,
            mark_rule: false,
            has_nesting_selector: false,
            valid_selector: true,
            namespaces: Vec::new(),
        }
    }

    // ---- JavaCC runtime -------------------------------------------------

    /// `t.next`, read from the token manager when not there yet.
    #[inline]
    fn next_of(&mut self, t: usize) -> Result<usize, String> {
        match self.slots[t].next {
            Some(n) => Ok(n),
            None => self.read_next(t),
        }
    }

    /// [`Parser::next_of`] for a `t` without `next` yet: kept out of line so
    /// that the lookahead's many calls for known tokens stay cheap.
    #[inline(never)]
    fn read_next(&mut self, t: usize) -> Result<usize, String> {
        let tok = self.lexer.next_token().map_err(|e| e.message)?;
        self.slots.push(Slot {
            tok,
            null_image: false,
            next: None,
        });
        let n = self.slots.len() - 1;
        self.slots[t].next = Some(n);
        Ok(n)
    }

    fn kind(&self, t: usize) -> u16 {
        self.slots[t].tok.kind
    }

    /// `t.image`, `""` for `null`.
    fn image(&self, t: usize) -> &str {
        &self.slots[t].tok.image
    }

    /// `t.image`, `None` for `null`.
    fn image_opt(&self, t: usize) -> Option<&str> {
        let s = &self.slots[t];
        (!s.null_image).then_some(s.tok.image.as_str())
    }

    /// `String.valueOf(t)` / `t.toString()`: the image, `"null"` for none.
    fn image_or_null(&self, t: usize) -> String {
        self.image_opt(t).unwrap_or("null").to_string()
    }

    fn has_special(&self, t: usize) -> bool {
        !self.slots[t].tok.special.is_empty()
    }

    /// `jj_ntk()`: the kind of the next token.
    fn ntk(&mut self) -> PResult<u16> {
        let n = self.next_of(self.token).map_err(PErr::TokenMgr)?;
        Ok(self.kind(n))
    }

    /// `getToken(i)`.
    fn get_token(&mut self, i: usize) -> PResult<usize> {
        let mut t = if self.looking_ahead {
            self.scanpos
        } else {
            self.token
        };
        for _ in 0..i {
            t = self.next_of(t).map_err(PErr::TokenMgr)?;
        }
        Ok(t)
    }

    /// `getToken(i).kind` in a semantic lookahead.
    fn kind_at(&mut self, i: usize) -> Result<u16, Stop> {
        match self.get_token(i) {
            Ok(t) => Ok(self.kind(t)),
            Err(PErr::TokenMgr(m)) => Err(Stop::Lex(m)),
            Err(_) => unreachable!(),
        }
    }

    /// `getNextToken()`.
    fn get_next_token(&mut self) -> PResult<usize> {
        self.token = self.next_of(self.token).map_err(PErr::TokenMgr)?;
        Ok(self.token)
    }

    /// `jj_consume_token(kind)`.
    fn consume(&mut self, k: u16) -> PResult<usize> {
        let old = self.token;
        self.token = self.next_of(old).map_err(PErr::TokenMgr)?;
        if self.kind(self.token) == k {
            return Ok(self.token);
        }
        self.token = old;
        Err(PErr::Parse(None))
    }

    /// The `default: jj_consume_token(-1); throw new ParseException();` of a
    /// choice.
    fn fail<T>(&mut self) -> PResult<T> {
        // `jj_consume_token(-1)` fetches the next token, then fails.
        self.next_of(self.token).map_err(PErr::TokenMgr)?;
        Err(PErr::Parse(None))
    }

    /// `jj_scan_token(kind)`.
    fn scan(&mut self, k: u16) -> La {
        if self.scanpos == self.lastpos {
            self.la -= 1;
            let n = self.next_of(self.scanpos).map_err(Stop::Lex)?;
            self.scanpos = n;
            self.lastpos = n;
        } else {
            self.scanpos = self.next_of(self.scanpos).map_err(Stop::Lex)?;
        }
        if self.kind(self.scanpos) != k {
            return Ok(true);
        }
        if self.la == 0 && self.scanpos == self.lastpos {
            return Err(Stop::Success);
        }
        Ok(false)
    }

    /// `jj_2_N(xla)`.
    fn jj2(&mut self, xla: i32, f: fn(&mut Parser) -> La) -> PResult<bool> {
        self.la = xla;
        self.scanpos = self.token;
        self.lastpos = self.token;
        match f(self) {
            Ok(failed) => Ok(!failed),
            Err(Stop::Success) => Ok(true),
            Err(Stop::Lex(m)) => Err(PErr::TokenMgr(m)),
        }
    }

    /// `jj_input_stream.readChar()` after a `TokenMgrError`: `None` at the
    /// end of the input (`IOException`).
    fn read_char(&mut self) -> Option<char> {
        let pos = self.lexer.position();
        let c = self.lexer.chars().get(pos).copied()?;
        self.lexer.set_position(pos + 1);
        Some(c)
    }

    /// `rejectToken(t)`.
    fn reject_token(&mut self, t: usize) {
        let mut fake = self.slots[0].clone();
        fake.next = Some(t);
        self.slots[t].next = Some(self.token);
        self.slots.push(fake);
        self.token = self.slots.len() - 1;
    }

    /// `isNestedRuleAhead()`.
    fn is_nested_rule_ahead(&mut self) -> La {
        let t = match self.get_token(1) {
            Ok(t) => t,
            Err(PErr::TokenMgr(m)) => return Err(Stop::Lex(m)),
            Err(_) => unreachable!(),
        };
        if self.kind(t) == kind::DASHED_IDENT
            || self.image_opt(t).is_some_and(|i| i.starts_with('@'))
        {
            return Ok(false);
        }
        Ok(self.is_block_ahead())
    }

    /// `isBlockAhead()`. Java calls `getToken(i)` for `i = 1, 2, ...`, which
    /// walks the chain from the start each time; stepping one link per
    /// iteration visits the same tokens without the quadratic rescans.
    fn is_block_ahead(&mut self) -> bool {
        let mut parens = 0;
        let Ok(mut t) = self.get_token(0) else {
            return false;
        };
        loop {
            let Ok(next) = self.next_of(t) else {
                return false;
            };
            t = next;
            match self.kind(t) {
                kind::EOF => return false,
                kind::LBRACE if parens == 0 => return true,
                kind::SEMICOLON | kind::RBRACE if parens == 0 => return false,
                kind::LBRACE | kind::SEMICOLON | kind::RBRACE => {}
                kind::RPAREN => parens -= 1,
                _ => {
                    if self.image_opt(t).is_some_and(|i| i.ends_with('(')) {
                        parens += 1;
                    }
                }
            }
        }
    }

    // ---- errors ---------------------------------------------------------

    fn push_error(&mut self, kind: ErrKind) {
        let t = &self.slots[self.token].tok;
        self.errors.push(RawError {
            begin_line: t.begin_line,
            begin_column: t.begin_column,
            end_line: t.end_line,
            end_column: t.end_column,
            kind,
        });
    }

    /// `addError(e, skipped)`: a `CssParseException` at the current token.
    fn add_error(&mut self, e: PErr) {
        let property = self.current_property.clone();
        let kind = match e {
            PErr::Parse(message) => ErrKind::Wrapped {
                property,
                unrecognize: true,
                message,
            },
            PErr::Invalid(e) => ErrKind::Wrapped {
                property,
                unrecognize: false,
                message: (!e.is_java_runtime()).then_some(e.message),
            },
            PErr::Runtime(message) => ErrKind::Wrapped {
                property,
                unrecognize: false,
                message,
            },
            PErr::TokenMgr(message) => ErrKind::Wrapped {
                property,
                unrecognize: false,
                message: Some(message),
            },
            PErr::Warning => return,
        };
        self.push_error(kind);
    }

    /// `ac.getFrame().addError(new CssError(..., e))`: the message as is.
    fn add_direct_error(&mut self, message: Option<String>) {
        self.push_error(ErrKind::Direct(message));
    }

    /// `new ParseException(ac.getMsg().getString(key))`.
    fn parse_msg(key: &str) -> PErr {
        PErr::Parse(crate::util::messages::get_string(key).map(str::to_string))
    }
}
