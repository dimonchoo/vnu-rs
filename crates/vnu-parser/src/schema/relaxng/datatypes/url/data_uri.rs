//! `nu.validator.io.DataUri` with `PercentDecodingReaderInputStream` and
//! `Base64InputStream`, as `IriRef` uses them: the exceptions become datatype
//! errors.

use super::super::{bad, bad_literal, warning};
use super::galimatias;
use vnu_relaxng::DatatypeException;

/// `new DataUri(url)` and reading its stream to the end, as `IriRef` does, with
/// the exceptions turned into datatype errors.
pub(super) fn check(name: &str, url: &galimatias::Url) -> Result<(), DatatypeException> {
    const FRAGMENT: &str = "Fragment is not allowed for data: URIs according to RFC 2397.";
    if url.fragment.is_some() {
        return Err(warning(bad(name, FRAGMENT)));
    }
    let io = |message: Option<String>| bad(name, message.as_deref().unwrap_or("null"));
    let mut rest = PercentDecoding(url.scheme_data.chars());
    let mut sb = String::new();
    let mut state = Data::AtStart;
    let saw = |head: &str, c: char| Err(bad_literal(name, head, c, " instead."));
    let base64 = loop {
        let Some(b) = rest.next() else {
            return Err(io(Some("Premature end of URI.".into())));
        };
        let b = b.map_err(|m| io(Some(m.into())))?;
        if b >= 0x80 {
            return Err(io(Some(
                "Non-ASCII character in MIME type part of the data URI.".into(),
            )));
        }
        let c = b as char;
        sb.push(c);
        state = match state {
            Data::AtStart if is_token_char(c) => Data::InSupertype,
            Data::AtStart if c == ';' => Data::SemicolonSeen,
            Data::AtStart if c == ',' => break false,
            Data::AtStart => {
                return saw("Expected a token character or a semicolon but saw ", c);
            }
            Data::InSupertype if is_token_char(c) => state,
            Data::InSupertype if c == '/' => Data::AtSubtypeStart,
            Data::InSupertype => return saw("Expected a token character or “/” but saw ", c),
            Data::AtSubtypeStart if is_token_char(c) => Data::InSubtype,
            Data::AtSubtypeStart => return saw("Expected a token character but saw ", c),
            Data::InSubtype if is_token_char(c) => state,
            Data::InSubtype if c == ';' => Data::SemicolonSeen,
            Data::InSubtype if is_ws(c) => Data::WsBeforeSemicolon,
            Data::InSubtype if c == ',' => break false,
            Data::InSubtype => {
                return saw(
                    "Expected a token character, whitespace, a semicolon or a comma but saw ",
                    c,
                );
            }
            Data::WsBeforeSemicolon if is_ws(c) => state,
            Data::WsBeforeSemicolon if c == ';' => Data::SemicolonSeen,
            Data::WsBeforeSemicolon => {
                return saw("Expected whitespace or a semicolon but saw ", c);
            }
            Data::SemicolonSeen if is_ws(c) => state,
            Data::SemicolonSeen if is_token_char(c) => Data::InParamName,
            Data::SemicolonSeen => {
                return saw("Expected whitespace or a token character but saw ", c);
            }
            Data::InParamName if is_token_char(c) => state,
            Data::InParamName if c == '=' => Data::EqualsSeen,
            Data::InParamName if c == ',' && sb.ends_with(";base64,") => break true,
            // A comma that does not end ";base64," falls through to EQUALS_SEEN.
            Data::InParamName if c != ',' => {
                return saw(
                    "Expected an equals sign, a comma or a token character but saw ",
                    c,
                );
            }
            Data::InParamName | Data::EqualsSeen if c == '"' => Data::InQuotedString,
            Data::InParamName | Data::EqualsSeen if is_token_char(c) => Data::InUnquotedString,
            Data::InParamName | Data::EqualsSeen => {
                return saw("Expected a double quote or a token character but saw ", c);
            }
            Data::InQuotedString if c == '\\' => Data::InQuotedPair,
            Data::InQuotedString if c == '"' => Data::CloseQuoteSeen,
            Data::InQuotedString if matches!(c, ' '..='~' | '\n' | '\r' | '\t') => state,
            Data::InQuotedString => {
                return saw("Expected a non-control ASCII character but saw ", c);
            }
            Data::InQuotedPair => Data::InQuotedString,
            Data::CloseQuoteSeen if c == ';' => Data::SemicolonSeen,
            Data::CloseQuoteSeen if is_ws(c) => Data::WsBeforeSemicolon,
            Data::CloseQuoteSeen if c == ',' => break false,
            Data::CloseQuoteSeen => return saw("Expected an ASCII character but saw ", c),
            Data::InUnquotedString if is_token_char(c) => state,
            Data::InUnquotedString if c == ';' => Data::SemicolonSeen,
            Data::InUnquotedString if is_ws(c) => Data::WsBeforeSemicolon,
            Data::InUnquotedString if c == ',' => break false,
            Data::InUnquotedString => {
                return saw(
                    "Expected a token character, whitespace, a semicolon, or a comma but saw ",
                    c,
                );
            }
        };
    };
    // `IriRef` reads the stream to the end.
    if base64 {
        check_base64(rest).map_err(io)?;
    } else {
        for b in rest {
            b.map_err(|m| io(Some(m.into())))?;
        }
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum Data {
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

/// `DataUri.isTokenChar`.
fn is_token_char(c: char) -> bool {
    matches!(c, '!'..='~') && !"()<>@,;:\\\"/[]?={}".contains(c)
}

/// `DataUri.isWhitespace`.
fn is_ws(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r')
}

/// `PercentDecodingReaderInputStream` over the scheme data: bytes, or the
/// `MalformedURLException` message.
struct PercentDecoding<'a>(std::str::Chars<'a>);

impl Iterator for PercentDecoding<'_> {
    type Item = Result<u8, &'static str>;

    fn next(&mut self) -> Option<Self::Item> {
        let c = self.0.next()?;
        Some(if c == '%' {
            let hi = self.0.next().and_then(|c| c.to_digit(16));
            let lo = hi.and_then(|_| self.0.next()).and_then(|c| c.to_digit(16));
            match (hi, lo) {
                (Some(hi), Some(lo)) => Ok((hi << 4 | lo) as u8),
                _ => Err("Malformed percent escape."),
            }
        } else if c.is_ascii() {
            Ok(c as u8)
        } else {
            Err("Unescaped non-ASCII character.")
        })
    }
}

/// Draining `Base64InputStream`; `Err(None)` is its message-less `EOFException`.
fn check_base64(
    mut input: impl Iterator<Item = Result<u8, &'static str>>,
) -> Result<(), Option<String>> {
    loop {
        let mut padding = false;
        for i in 0..4 {
            let Some(c) = input.next() else {
                return if i == 0 { Ok(()) } else { Err(None) };
            };
            let c = c.map_err(|m| Some(m.to_string()))?;
            if padding {
                if c != b'=' {
                    return Err(Some(
                        "Non-padding in Base64 stream after padding had started.".into(),
                    ));
                }
            } else if c == b'=' {
                if i <= 1 {
                    return Err(Some("Base 64 padding in a bad position.".into()));
                }
                padding = true;
            } else if !(c.is_ascii_alphanumeric() || c == b'+' || c == b'/') {
                return Err(Some(format!("Non-Base64 input: “0x{c:x}”.")));
            }
        }
    }
}
