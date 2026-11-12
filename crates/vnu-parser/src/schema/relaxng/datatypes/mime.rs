//! `MimeType`, `ScriptType` and `MimeTypeList`.

use super::{Html5Datatype, bad, bad_literal, is_whitespace};
use vnu_relaxng::DatatypeException;

/// `isTokenChar`.
fn is_token_char(c: char) -> bool {
    matches!(c, '!'..='~')
        && !matches!(
            c,
            '(' | ')'
                | '<'
                | '>'
                | '@'
                | ','
                | ';'
                | ':'
                | '\\'
                | '"'
                | '/'
                | '['
                | ']'
                | '?'
                | '='
                | '{'
                | '}'
        )
}

/// `MimeType.isQDTextChar`.
fn is_qdtext_char(c: char) -> bool {
    matches!(c, ' '..='~' | '\n' | '\r' | '\t')
}

const JAVASCRIPT_MIME_TYPES: &[&str] = &[
    "application/ecmascript",
    "application/javascript",
    "application/x-ecmascript",
    "application/x-javascript",
    "text/ecmascript",
    "text/javascript",
    "text/javascript1.0",
    "text/javascript1.1",
    "text/javascript1.2",
    "text/javascript1.3",
    "text/javascript1.4",
    "text/javascript1.5",
    "text/jscript",
    "text/livescript",
    "text/x-ecmascript",
    "text/x-javascript",
];

#[derive(Clone, Copy)]
enum Mime {
    AtStart,
    InSupertype,
    AtSubtypeStart,
    InSubtype,
    SemicolonSeen,
    WsBeforeSemicolon,
    InParamName,
    EqualsSeen,
    InQuotedString,
    InUnquotedString,
    InQuotedPair,
    CloseQuoteSeen,
}

/// `MimeType.checkValid`; `script` is `isScriptType()`.
fn check_mime_type(name: &str, s: &str, script: bool) -> Result<(), DatatypeException> {
    let saw = |head: &str, c: char| Err(bad_literal(name, head, c, " instead."));
    let mut state = Mime::AtStart;
    for (i, c) in s.char_indices() {
        state = match state {
            Mime::AtStart if is_token_char(c) => Mime::InSupertype,
            Mime::AtStart => return saw("Expected a token character but saw ", c),
            Mime::InSupertype if is_token_char(c) => state,
            Mime::InSupertype if c == '/' => Mime::AtSubtypeStart,
            Mime::InSupertype => {
                return saw("Expected a token character or “/” but saw ", c);
            }
            Mime::AtSubtypeStart if is_token_char(c) => Mime::InSubtype,
            Mime::AtSubtypeStart => return saw("Expected a token character but saw ", c),
            Mime::InSubtype if is_token_char(c) => state,
            Mime::InSubtype if script && JAVASCRIPT_MIME_TYPES.contains(&&s[..i]) => {
                return Err(bad(
                    name,
                    "A JavaScript MIME type must not contain any characters after the subtype.",
                ));
            }
            Mime::InSubtype | Mime::InUnquotedString if c == ';' => Mime::SemicolonSeen,
            Mime::InSubtype | Mime::InUnquotedString if is_whitespace(c) => Mime::WsBeforeSemicolon,
            Mime::InSubtype => {
                return saw(
                    "Expected a token character, whitespace or a semicolon but saw ",
                    c,
                );
            }
            Mime::WsBeforeSemicolon if is_whitespace(c) => state,
            Mime::WsBeforeSemicolon if c == ';' => Mime::SemicolonSeen,
            Mime::WsBeforeSemicolon => {
                return saw("Expected whitespace or a semicolon but saw ", c);
            }
            Mime::SemicolonSeen if is_whitespace(c) => state,
            Mime::SemicolonSeen if is_token_char(c) => Mime::InParamName,
            Mime::SemicolonSeen => {
                return saw("Expected whitespace or a token character but saw ", c);
            }
            Mime::InParamName if is_token_char(c) => state,
            Mime::InParamName if c == '=' => Mime::EqualsSeen,
            // Java falls through from IN_PARAM_NAME into EQUALS_SEEN.
            Mime::InParamName | Mime::EqualsSeen if c == '"' => Mime::InQuotedString,
            Mime::InParamName | Mime::EqualsSeen if is_token_char(c) => Mime::InUnquotedString,
            Mime::InParamName | Mime::EqualsSeen => {
                return saw("Expected a double quote or a token character but saw ", c);
            }
            Mime::InQuotedString if c == '\\' => Mime::InQuotedPair,
            Mime::InQuotedString if c == '"' => Mime::CloseQuoteSeen,
            Mime::InQuotedString if is_qdtext_char(c) => state,
            Mime::InQuotedString => {
                return saw("Expected a non-control ASCII character but saw ", c);
            }
            Mime::InQuotedPair if c.is_ascii() => Mime::InQuotedString,
            Mime::InQuotedPair => return saw("Expected an ASCII character but saw ", c),
            Mime::CloseQuoteSeen if c == ';' => Mime::SemicolonSeen,
            Mime::CloseQuoteSeen if is_whitespace(c) => Mime::WsBeforeSemicolon,
            Mime::CloseQuoteSeen => return saw("Expected an ASCII character but saw ", c),
            Mime::InUnquotedString if is_token_char(c) => state,
            Mime::InUnquotedString => {
                return saw(
                    "Expected a token character, whitespace or a semicolon but saw ",
                    c,
                );
            }
        };
    }
    let message = match state {
        Mime::InSubtype | Mime::InUnquotedString | Mime::CloseQuoteSeen => return Ok(()),
        Mime::AtStart => "Expected a MIME type but saw the empty string.",
        Mime::InSupertype | Mime::AtSubtypeStart => "Subtype missing.",
        Mime::EqualsSeen | Mime::InParamName => "Parameter value missing.",
        Mime::InQuotedPair | Mime::InQuotedString => "Unfinished quoted string.",
        Mime::SemicolonSeen => "Semicolon seen but there was no parameter following it.",
        Mime::WsBeforeSemicolon => "Extraneous trailing whitespace.",
    };
    Err(bad(name, message))
}

/// The `MimeType` check, for the hand-written rules.
pub fn is_valid_mime_type(s: &str) -> bool {
    check_mime_type("MIME type", s, false).is_ok()
}

pub struct MimeType;

impl Html5Datatype for MimeType {
    fn name(&self) -> &'static str {
        "MIME type"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        check_mime_type(self.name(), s, false)
    }
}

pub struct ScriptType;

impl Html5Datatype for ScriptType {
    fn name(&self) -> &'static str {
        "script type"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        check_mime_type(self.name(), s, true)
    }
}

#[derive(Clone, Copy)]
enum List {
    WsBeforeType,
    InType,
    WsBeforeComma,
    SlashSeen,
    InSubtype,
    BeforeExtension,
    InExtension,
}

pub struct MimeTypeList;

impl Html5Datatype for MimeTypeList {
    fn name(&self) -> &'static str {
        "MIME type list"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        let name = self.name();
        let saw = |head: &str, c: char| Err(bad_literal(name, head, c, " instead."));
        let mut state = List::WsBeforeType;
        for c in s.chars() {
            state = match state {
                List::WsBeforeType if is_whitespace(c) => state,
                // Java does not `continue` here: "*" falls through to
                // ASTERISK_TYPE_SEEN, which wants "/", so "*/*" never gets further
                // and that state and ASTERISK_AND_SLASH_SEEN are left out.
                List::WsBeforeType if c == '*' => {
                    return saw("Expected “/” but saw ", c);
                }
                List::WsBeforeType if c == '.' => List::BeforeExtension,
                List::WsBeforeType if is_token_char(c) => List::InType,
                List::WsBeforeType => {
                    return saw("Expected whitespace, a token character or “*” but saw ", c);
                }
                List::InType if c == '/' => List::SlashSeen,
                List::InType if is_token_char(c) => state,
                List::InType => return saw("Expected a token character or “/” but saw ", c),
                List::BeforeExtension if is_token_char(c) => List::InExtension,
                List::BeforeExtension => return saw("Expected a token character but saw ", c),
                List::InExtension | List::InSubtype if is_whitespace(c) => List::WsBeforeComma,
                List::InExtension | List::InSubtype if c == ',' => List::WsBeforeType,
                List::InExtension | List::InSubtype if is_token_char(c) => state,
                List::InExtension | List::InSubtype => {
                    return saw(
                        "Expected a token character, whitespace or a comma but saw ",
                        c,
                    );
                }
                List::SlashSeen if c == '*' => List::WsBeforeComma,
                List::SlashSeen if is_token_char(c) => List::InSubtype,
                List::SlashSeen => return saw("Expected a token character or “*” but saw ", c),
                List::WsBeforeComma if c == ',' => List::WsBeforeType,
                List::WsBeforeComma if is_whitespace(c) => state,
                List::WsBeforeComma => return saw("Expected whitespace or a comma but saw ", c),
            };
        }
        let message = match state {
            List::InSubtype | List::InExtension | List::WsBeforeComma => return Ok(()),
            List::InType => "Expected “/” but the literal ended.",
            List::SlashSeen => "Expected subtype but the literal ended.",
            List::WsBeforeType => "Expected a MIME type but the literal ended.",
            List::BeforeExtension => "Expected a file extension but the literal ended.",
        };
        Err(bad(name, message))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mime_types() {
        assert!(is_valid_mime_type("text/html; charset=\"utf-8\""));
        assert!(!is_valid_mime_type("text/html "));
        assert_eq!(
            ScriptType
                .check("text/javascript;x=y")
                .unwrap_err()
                .message
                .as_deref(),
            Some(
                "Bad script type: A JavaScript MIME type must not contain any characters after the subtype."
            )
        );
        assert!(MimeTypeList.check("image/*, .png").is_ok());
        assert!(MimeTypeList.check("*/*").is_err());
    }
}
