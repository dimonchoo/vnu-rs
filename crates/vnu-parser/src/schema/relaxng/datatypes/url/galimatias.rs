//! A port of the parts of galimatias 0.2 (`io.mola.galimatias`, as vendored by v.Nu)
//! that `IriRef` relies on: `URLParser.parse` with the `StrictErrorHandler`, which
//! fails on the first error (host parsing is in `host`). Only what the checks need
//! is kept from the parsed URL: the scheme data and the fragment.
//!
//! The parser walks byte offsets of the input. galimatias walks UTF-16 units but
//! only ever steps over whole code points, and its look-aheads (`at(idx + 1)`)
//! follow ASCII characters, so the two agree. Its "`idx--`, then step" and
//! "`decrIdx()`, then step" pairs reconsume the current character.

use super::host::parse_host;

/// The parts of a parsed URL that `DataUri` looks at (the scheme is "data").
#[derive(Debug, Default)]
pub struct Url {
    pub scheme_data: String,
    pub fragment: Option<String>,
}

/// `GalimatiasParseException.getMessage()`; `None` stands for Java's `null`.
pub type ParseError = Option<String>;

pub(super) fn err<T>(message: impl Into<String>) -> Result<T, ParseError> {
    Err(Some(message.into()))
}

const INVALID_PERCENT: &str = "Percentage (\"%\") is not followed by two hexadecimal digits";
const BACKSLASH: &str = "Backslash (\"\\\") used as path segment delimiter";
const WHITESPACE: &str = "Tab, new line or carriage return found";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    SchemeStart,
    Scheme,
    SchemeData,
    NoScheme,
    RelativeOrAuthority,
    Relative,
    RelativeSlash,
    AuthorityFirstSlash,
    AuthoritySecondSlash,
    AuthorityIgnoreSlashes,
    Authority,
    FileHost,
    Host,
    Port,
    RelativePathStart,
    RelativePath,
    Query,
    Fragment,
}

/// What the main loop does after a state has handled the current character.
enum Step {
    Next,
    /// The same character again (galimatias' `idx--` or `decrIdx()`).
    Reconsume,
    /// Back to the start of the input (galimatias' `idx = -1`).
    Restart,
    /// Continue at this byte offset.
    Jump(usize),
}

type StepResult = Result<Step, ParseError>;

/// `URLUtils.isURLCodePoint`.
fn is_url_code_point(c: char) -> bool {
    let cp = c as u32;
    c.is_ascii_alphanumeric()
        || "!$&'()*+,-./:;=?@_~".contains(c)
        || (0xA0..=0xD7FF).contains(&cp)
        || (0xE000..=0xFDCF).contains(&cp)
        || (0xFDF0..=0xFFEF).contains(&cp)
        || (cp >= 0x10000 && (cp & 0xFFFF) <= 0xFFFD)
}

/// `Character.isWhitespace`.
fn is_java_whitespace(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | '\u{1c}'..='\u{1f}'
    ) || (c.is_whitespace() && !matches!(c, '\u{a0}' | '\u{2007}' | '\u{202f}' | '\u{85}'))
}

fn is_tab_or_newline(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r')
}

fn is_relative_scheme(scheme: &str) -> bool {
    matches!(scheme, "ftp" | "file" | "http" | "https" | "ws" | "wss")
}

fn default_port(scheme: &str) -> Option<&'static str> {
    match scheme {
        "ftp" => Some("21"),
        "gopher" => Some("70"),
        "http" | "ws" => Some("80"),
        "https" | "wss" => Some("443"),
        _ => None,
    }
}

/// `handleIllegalCharacterError`.
fn illegal_character<T>(message: &str, c: char) -> Result<T, ParseError> {
    let what = match c {
        ' ' => "Space is not allowed".to_string(),
        '\t' => "Tab is not allowed".to_string(),
        '\n' => "Line break is not allowed".to_string(),
        '\r' => "Carriage return is not allowed".to_string(),
        _ => format!("“{c}” is not allowed"),
    };
    err(format!("{message}. {what}"))
}

/// `utf8PercentEncode` with the simple encode set.
fn push_simple_encoded(c: char, out: &mut String) {
    if (' '..='~').contains(&c) {
        out.push(c);
    } else {
        let mut buf = [0; 4];
        for b in c.encode_utf8(&mut buf).bytes() {
            out.push_str(&format!("%{b:02X}"));
        }
    }
}

struct Parser<'a> {
    input: &'a str,
    base_scheme: Option<&'a str>,
    start: usize,
    end: usize,
    idx: usize,
    c: char,
    eof: bool,
    state: State,
    buffer: String,
    scheme: String,
    brackets: bool,
    url: Url,
}

/// `URL.parse(settings, [base,] input)` with the strict error handler. `base_scheme`
/// is the scheme of the base URL (always a hierarchical one here).
pub fn parse(base_scheme: Option<&str>, input: &str) -> Result<Url, ParseError> {
    let trimmed = input.trim_start_matches(is_java_whitespace);
    let start = input.len() - trimmed.len();
    let end = start + trimmed.trim_end_matches(is_java_whitespace).len();
    let mut p = Parser {
        input,
        base_scheme,
        start,
        end,
        idx: start,
        c: '\0',
        eof: false,
        state: State::SchemeStart,
        buffer: String::new(),
        scheme: String::new(),
        brackets: false,
        url: Url::default(),
    };
    p.set_idx(start);
    while p.idx <= p.end {
        match p.step()? {
            Step::Next => p.set_idx(p.idx + p.c.len_utf8()),
            Step::Reconsume => {}
            Step::Restart => p.set_idx(p.start),
            Step::Jump(to) => p.set_idx(to),
        }
    }
    Ok(p.url)
}

impl Parser<'_> {
    fn set_idx(&mut self, i: usize) {
        self.idx = i;
        self.eof = i >= self.end;
        self.c = if self.eof {
            '\0'
        } else {
            self.input[i..].chars().next().unwrap_or('\0')
        };
    }

    /// `at(i)` for an offset that follows ASCII characters: a non-ASCII byte reads as
    /// U+0080, which no caller accepts.
    fn at(&self, i: usize) -> char {
        match self.input.as_bytes().get(i) {
            Some(&b) if i < self.end && b.is_ascii() => b as char,
            Some(_) if i < self.end => '\u{80}',
            _ => '\0',
        }
    }

    /// A valid "%XX" escape at the current "%", uppercased, or the error.
    fn percent_escape(&self) -> Result<[char; 3], ParseError> {
        let (h1, h2) = (self.at(self.idx + 1), self.at(self.idx + 2));
        if h1.is_ascii_hexdigit() && h2.is_ascii_hexdigit() {
            Ok(['%', h1.to_ascii_uppercase(), h2.to_ascii_uppercase()])
        } else {
            err(INVALID_PERCENT)
        }
    }

    fn step(&mut self) -> StepResult {
        match self.state {
            State::SchemeStart | State::Scheme => self.scheme_state(),
            State::SchemeData => self.scheme_data(),
            State::NoScheme
            | State::RelativeOrAuthority
            | State::Relative
            | State::RelativeSlash => self.relative_state(),
            State::AuthorityFirstSlash
            | State::AuthoritySecondSlash
            | State::AuthorityIgnoreSlashes
            | State::Authority => self.authority_state(),
            State::FileHost | State::Host | State::Port => self.host_state(),
            State::RelativePathStart | State::RelativePath => self.path_state(),
            State::Query | State::Fragment => self.query_or_fragment(),
        }
    }

    /// SCHEME_START and SCHEME.
    fn scheme_state(&mut self) -> StepResult {
        let c = self.c;
        if self.state == State::SchemeStart {
            if c.is_ascii_alphabetic() {
                self.buffer.push(c.to_ascii_lowercase());
                self.state = State::Scheme;
                return Ok(Step::Next);
            }
            self.state = State::NoScheme;
            return Ok(Step::Reconsume);
        }
        if c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.') {
            self.buffer.push(c.to_ascii_lowercase());
            return Ok(Step::Next);
        }
        if c != ':' {
            self.buffer.clear();
            self.state = State::NoScheme;
            return Ok(Step::Restart);
        }
        self.scheme = std::mem::take(&mut self.buffer);
        let relative = is_relative_scheme(&self.scheme);
        self.state = if self.scheme == "file" {
            if self.at(self.idx + 1) != '/' || self.at(self.idx + 2) != '/' {
                return err("\"file\" scheme is not followed by \"//\"");
            }
            State::Relative
        } else if relative && self.base_scheme == Some(self.scheme.as_str()) {
            State::RelativeOrAuthority
        } else if relative {
            State::AuthorityFirstSlash
        } else {
            State::SchemeData
        };
        Ok(Step::Next)
    }

    fn scheme_data(&mut self) -> StepResult {
        let c = self.c;
        match c {
            '?' => self.state = State::Query,
            '#' => {
                self.url.fragment = Some(String::new());
                self.state = State::Fragment;
            }
            _ if self.eof => {}
            '%' => {
                self.url.scheme_data.extend(self.percent_escape()?);
                return Ok(Step::Jump(self.idx + 3));
            }
            _ if !is_url_code_point(c) => {
                // `scheme.substring(2)`: meant for the "x-" prefix of unknown
                // schemes, applied to every scheme.
                let shown = self.scheme.get(2..).unwrap_or("");
                return illegal_character(&format!("Illegal character after “{shown}:”"), c);
            }
            _ if is_tab_or_newline(c) => {}
            _ => push_simple_encoded(c, &mut self.url.scheme_data),
        }
        Ok(Step::Next)
    }

    /// NO_SCHEME, RELATIVE_OR_AUTHORITY, RELATIVE and RELATIVE_SLASH.
    fn relative_state(&mut self) -> StepResult {
        let c = self.c;
        match self.state {
            State::NoScheme => {
                if !self.base_scheme.is_some_and(is_relative_scheme) {
                    return err("Missing scheme");
                }
                self.state = State::Relative;
                Ok(Step::Reconsume)
            }
            State::RelativeOrAuthority => {
                if c == '/' && self.at(self.idx + 1) == '/' {
                    self.state = State::AuthorityIgnoreSlashes;
                    return Ok(Step::Jump(self.idx + 2));
                }
                err(format!(
                    "Relative scheme ({}) is not followed by \"://\"",
                    self.scheme
                ))
            }
            State::Relative => {
                if self.scheme != "file" {
                    self.scheme = self.base_scheme.unwrap_or_default().to_string();
                }
                match c {
                    _ if self.eof => {}
                    '\\' => return err(BACKSLASH),
                    '/' => self.state = State::RelativeSlash,
                    '?' => self.state = State::Query,
                    '#' => {
                        self.url.fragment = Some(String::new());
                        self.state = State::Fragment;
                    }
                    _ => {
                        self.state = State::RelativePath;
                        return Ok(Step::Reconsume);
                    }
                }
                Ok(Step::Next)
            }
            _ => match c {
                '\\' => err(BACKSLASH),
                '/' if self.scheme == "file" => {
                    self.state = State::FileHost;
                    Ok(Step::Next)
                }
                '/' => {
                    self.state = State::AuthorityIgnoreSlashes;
                    Ok(Step::Next)
                }
                _ => {
                    self.state = State::RelativePath;
                    Ok(Step::Reconsume)
                }
            },
        }
    }

    /// AUTHORITY_FIRST_SLASH, AUTHORITY_SECOND_SLASH, AUTHORITY_IGNORE_SLASHES and
    /// AUTHORITY.
    fn authority_state(&mut self) -> StepResult {
        let c = self.c;
        match self.state {
            State::AuthorityFirstSlash | State::AuthoritySecondSlash => {
                if c != '/' {
                    return err("Expected a slash (\"/\")");
                }
                self.state = if self.state == State::AuthorityFirstSlash {
                    State::AuthoritySecondSlash
                } else {
                    State::AuthorityIgnoreSlashes
                };
                Ok(Step::Next)
            }
            State::AuthorityIgnoreSlashes => {
                if c == '/' || c == '\\' {
                    return err("Unexpected slash or backslash");
                }
                self.state = State::Authority;
                Ok(Step::Reconsume)
            }
            _ => {
                if c == '@' {
                    // The first "@" is already an error for the strict handler.
                    return err("URL includes credentials");
                }
                if self.eof || matches!(c, '/' | '\\' | '?' | '#') {
                    // Back to the start of the authority, which the host state reads.
                    let back = self.idx - self.buffer.len();
                    self.buffer.clear();
                    self.state = State::Host;
                    return Ok(Step::Jump(back));
                }
                self.buffer.push(c);
                Ok(Step::Next)
            }
        }
    }

    /// FILE_HOST, HOST and PORT.
    fn host_state(&mut self) -> StepResult {
        let c = self.c;
        let at_end = self.eof || matches!(c, '/' | '\\' | '?' | '#');
        match self.state {
            State::FileHost if at_end => {
                let mut chars = self.buffer.chars();
                let drive = match (chars.next(), chars.next(), chars.next()) {
                    (Some(l), Some(sep @ (':' | '|')), None) if l.is_ascii_alphabetic() => {
                        Some(sep)
                    }
                    _ => None,
                };
                if drive == Some('|') {
                    return err("Windows drive letter uses \"|\" instead of \":\"");
                }
                self.state = if drive.is_some() {
                    State::RelativePath
                } else {
                    State::RelativePathStart
                };
                if drive.is_none() && !self.buffer.is_empty() {
                    parse_host(&self.buffer).map_err(invalid_host)?;
                }
                self.buffer.clear();
                Ok(Step::Reconsume)
            }
            State::Host if c == ':' && !self.brackets => {
                parse_host(&self.buffer).map_err(invalid_host)?;
                self.buffer.clear();
                self.state = State::Port;
                Ok(Step::Next)
            }
            State::Host if at_end => {
                parse_host(&self.buffer).map_err(invalid_host)?;
                self.buffer.clear();
                self.state = State::RelativePathStart;
                Ok(Step::Reconsume)
            }
            State::Port if c.is_ascii_digit() => {
                self.buffer.push(c);
                Ok(Step::Next)
            }
            State::Port if at_end => {
                let port = match self.buffer.trim_start_matches('0') {
                    "" if !self.buffer.is_empty() => "0",
                    digits => digits,
                };
                let out_of_range = !port.is_empty()
                    && Some(port) != default_port(&self.scheme)
                    && port.parse::<i32>().map_or(true, |p| p > 65535);
                if out_of_range {
                    return err("Port number must be less than 65536");
                }
                self.buffer.clear();
                self.state = State::RelativePathStart;
                Ok(Step::Reconsume)
            }
            _ if is_tab_or_newline(c) => err(WHITESPACE),
            State::Port => err(format!("Illegal character in port: “{c}” is not allowed")),
            _ => {
                if c == '[' {
                    self.brackets = true;
                } else if c == ']' {
                    self.brackets = false;
                }
                self.buffer.push(c);
                Ok(Step::Next)
            }
        }
    }

    /// RELATIVE_PATH_START and RELATIVE_PATH.
    fn path_state(&mut self) -> StepResult {
        let c = self.c;
        if self.state == State::RelativePathStart {
            if c == '\\' {
                return err(BACKSLASH);
            }
            self.state = State::RelativePath;
            return Ok(if c == '/' {
                Step::Next
            } else {
                Step::Reconsume
            });
        }
        match c {
            _ if self.eof => {}
            '\\' => return err(BACKSLASH),
            '/' => {}
            '?' => self.state = State::Query,
            '#' => {
                self.url.fragment = Some(String::new());
                self.state = State::Fragment;
            }
            _ if is_tab_or_newline(c) => return err(WHITESPACE),
            '%' => {
                self.percent_escape()?;
                return Ok(Step::Jump(self.idx + 3));
            }
            _ if !is_url_code_point(c) => {
                return illegal_character("Illegal character in path segment", c);
            }
            _ => {}
        }
        Ok(Step::Next)
    }

    /// QUERY and FRAGMENT; only the fragment is kept.
    fn query_or_fragment(&mut self) -> StepResult {
        let c = self.c;
        let fragment = self.state == State::Fragment;
        match c {
            _ if self.eof => {}
            '#' if !fragment => {
                self.url.fragment = Some(String::new());
                self.state = State::Fragment;
            }
            _ if is_tab_or_newline(c) => return err(WHITESPACE),
            '%' => {
                let escape = self.percent_escape()?;
                if fragment {
                    self.url
                        .fragment
                        .get_or_insert_with(String::new)
                        .extend(escape);
                }
                return Ok(Step::Jump(self.idx + 3));
            }
            _ if !is_url_code_point(c) => {
                let what = if fragment { "fragment" } else { "query" };
                return illegal_character(&format!("Illegal character in {what}"), c);
            }
            _ if fragment => {
                push_simple_encoded(c, self.url.fragment.get_or_insert_with(String::new));
            }
            _ => {}
        }
        Ok(Step::Next)
    }
}

/// `handleFatalInvalidHostError`.
fn invalid_host(e: ParseError) -> ParseError {
    Some(format!("Invalid host: {}", e.as_deref().unwrap_or("null")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(base: Option<&str>, s: &str) -> Option<String> {
        parse(base, s).err().flatten()
    }

    #[test]
    fn errors() {
        assert_eq!(
            message(Some("http"), "a b.html").as_deref(),
            Some("Illegal character in path segment. Space is not allowed")
        );
        assert_eq!(message(Some("http"), "a/b.html?x=1#y"), None);
        assert_eq!(message(Some("http"), "  a/ü.html  "), None);
        assert_eq!(message(None, "http://example.org/"), None);
        assert_eq!(message(None, "http://ex.org:080/a"), None);
        assert_eq!(message(None, "http://[::1]:8080/"), None);
        assert_eq!(message(None, "file:///C:/a"), None);
        assert_eq!(
            message(None, "http://exa mple.org/").as_deref(),
            Some("Invalid host: Illegal character in domain: space is not allowed")
        );
        assert_eq!(
            message(None, "http://").as_deref(),
            Some("Invalid host: empty host")
        );
        assert_eq!(
            message(None, "http:example.org").as_deref(),
            Some("Expected a slash (\"/\")")
        );
        assert_eq!(
            message(None, "http://a:99999/").as_deref(),
            Some("Port number must be less than 65536")
        );
        assert_eq!(message(None, "http://a/b\\c").as_deref(), Some(BACKSLASH));
        assert_eq!(
            message(Some("http"), "%zz").as_deref(),
            Some(INVALID_PERCENT)
        );
        assert_eq!(
            message(Some("http"), "a#b c").as_deref(),
            Some("Illegal character in fragment. Space is not allowed")
        );
        let url = parse(None, "data:text/html,te%c3%a9st#te%2As t").err();
        assert!(url.is_some());
        let url = parse(None, "data:text/html,test#test").unwrap();
        assert_eq!(url.scheme_data, "text/html,test");
        assert_eq!(url.fragment.as_deref(), Some("test"));
        let url = parse(None, "data:a,%c3%A9").unwrap();
        assert_eq!(url.scheme_data, "a,%C3%A9");
        assert_eq!(
            message(None, "data:a b").as_deref(),
            Some("Illegal character after “ta:”. Space is not allowed")
        );
    }
}
