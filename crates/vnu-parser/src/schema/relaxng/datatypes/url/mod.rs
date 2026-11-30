//! The URL datatypes: `IriRef`, `Iri`, `IriRefHttpOrHttps`, `MicrodataProperty` and
//! `Refresh`, on top of a galimatias port, with `nu.validator.io.DataUri` for
//! `data:` URLs.

mod data_uri;
mod galimatias;
mod host;

use super::{Html5Datatype, bad, bad_literal};
use vnu_relaxng::DatatypeException;

fn is_html_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\u{c}' | '\r')
}

/// `IriRef.splitScheme`: the lowercased scheme, when the literal starts with one
/// (after HTML spaces) made of letters, digits, "+" and ".".
fn split_scheme(s: &str) -> Option<(String, &str)> {
    let mut scheme = String::new();
    for (i, c) in s.char_indices() {
        let c = c.to_ascii_lowercase();
        if scheme.is_empty() {
            if is_html_space(c) {
                continue;
            }
            if !c.is_ascii_lowercase() {
                return None;
            }
            scheme.push(c);
        } else if c.is_ascii_lowercase() || c.is_ascii_digit() || c == '+' || c == '.' {
            scheme.push(c);
        } else if c == ':' {
            return Some((scheme, &s[i + 1..]));
        } else {
            return None;
        }
    }
    None
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// `IriRef`: "URL".
    Ref,
    /// `Iri`: "absolute URL".
    Absolute,
    /// `IriRefHttpOrHttps`: "http or https URL".
    HttpOrHttps,
    /// `ImageCandidateURL`: a URL whose parse errors quote the literal.
    ImageCandidate,
}

/// `IriRef.checkValid` for the given variant, under the datatype name `name`
/// (subclasses such as `Refresh` and `MicrodataProperty` report under theirs).
fn check_iri(name: &str, kind: Kind, s: &str) -> Result<(), DatatypeException> {
    if s.trim_matches(is_html_space).is_empty() {
        return Err(bad(name, "Must be non-empty."));
    }
    let mut data = false;
    let parsed = match split_scheme(s) {
        None => {
            if kind == Kind::Absolute {
                return Err(bad(
                    name,
                    format!("The string “{s}” is not an absolute URL."),
                ));
            }
            if kind == Kind::HttpOrHttps {
                return Err(bad(name, "Must contain only “http” or “https” URLs."));
            }
            // Relative to "http://example.org/foo/bar".
            Some(galimatias::parse(Some("http"), s))
        }
        Some((scheme, tail)) => {
            if kind == Kind::HttpOrHttps && scheme != "http" && scheme != "https" {
                return Err(bad(name, "Must contain only “http” or “https” URLs."));
            }
            match scheme.as_str() {
                "http" | "https" | "ftp" | "mailto" | "file" | "ws" | "wss" => {
                    Some(galimatias::parse(None, s))
                }
                "javascript" => None,
                "data" => {
                    data = true;
                    Some(galimatias::parse(None, s))
                }
                "feed" | "webcal" => Some(galimatias::parse(None, &format!("http:{tail}"))),
                _ => Some(galimatias::parse(None, &format!("x-{s}"))),
            }
        }
    };
    let url = match parsed {
        None => return Ok(()),
        Some(Ok(url)) => url,
        Some(Err(message)) => {
            // `reportValue()`: the literal, elided, before the parse error.
            let prologue = if kind == Kind::ImageCandidate {
                format!("{}: ", super::image_candidates::elide(s))
            } else {
                String::new()
            };
            return Err(bad(
                name,
                format!("{prologue}{}.", message.as_deref().unwrap_or("null")),
            ));
        }
    };
    if data {
        data_uri::check(name, &url)?;
    }
    Ok(())
}

#[derive(Debug)]
pub struct IriRef;

impl Html5Datatype for IriRef {
    fn name(&self) -> &'static str {
        "URL"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        check_iri(self.name(), Kind::Ref, s)
    }
}

#[derive(Debug)]
pub struct ImageCandidateUrl;

impl Html5Datatype for ImageCandidateUrl {
    fn name(&self) -> &'static str {
        "image-candidate URL"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        check_iri(self.name(), Kind::ImageCandidate, s)
    }
}

#[derive(Debug)]
pub struct Iri;

impl Html5Datatype for Iri {
    fn name(&self) -> &'static str {
        "absolute URL"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        check_iri(self.name(), Kind::Absolute, s)
    }
}

#[derive(Debug)]
pub struct IriRefHttpOrHttps;

impl Html5Datatype for IriRefHttpOrHttps {
    fn name(&self) -> &'static str {
        "http or https URL"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        check_iri(self.name(), Kind::HttpOrHttps, s)
    }
}

/// `MicrodataProperty`: an absolute URL when it contains "." or ":".
#[derive(Debug)]
pub struct MicrodataProperty;

impl Html5Datatype for MicrodataProperty {
    fn name(&self) -> &'static str {
        "microdata property"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        if s.contains(['.', ':']) {
            return check_iri(self.name(), Kind::Absolute, s);
        }
        Ok(())
    }
}

/// `Refresh`: "<digits>[; url=<URL>]".
#[derive(Debug)]
pub struct Refresh;

impl Html5Datatype for Refresh {
    fn name(&self) -> &'static str {
        "refresh"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        #[derive(Clone, Copy)]
        enum R {
            AtStart,
            DigitSeen,
            SemicolonSeen,
            SpaceSeen,
            USeen,
            RSeen,
            LSeen,
            EqualsSeen,
        }
        let name = self.name();
        if s.is_empty() {
            return Err(bad(name, "Empty literal."));
        }
        let saw = |head: &str, c: char| Err(bad_literal(name, head, c, " instead."));
        let ws = |c: char| matches!(c, ' ' | '\t' | '\n' | '\u{c}' | '\r');
        let mut state = R::AtStart;
        for (i, c) in s.char_indices() {
            state = match state {
                R::AtStart if c.is_ascii_digit() => R::DigitSeen,
                R::AtStart => return saw("Expected a digit, but saw ", c),
                R::DigitSeen if c.is_ascii_digit() => state,
                R::DigitSeen if c == ';' => R::SemicolonSeen,
                R::DigitSeen => return saw("Expected a digit or a semicolon, but saw ", c),
                R::SemicolonSeen if ws(c) => R::SpaceSeen,
                R::SemicolonSeen => return saw("Expected a space character, but saw ", c),
                R::SpaceSeen if ws(c) => state,
                R::SpaceSeen if c == 'u' || c == 'U' => R::USeen,
                R::SpaceSeen => {
                    return saw("Expected a space character or the letter “u”, but saw ", c);
                }
                R::USeen if c == 'r' || c == 'R' => R::RSeen,
                R::USeen => return saw("Expected the letter “r”, but saw ", c),
                R::RSeen if c == 'l' || c == 'L' => R::LSeen,
                R::RSeen => return saw("Expected the letter “l”, but saw ", c),
                R::LSeen if c == '=' => R::EqualsSeen,
                R::LSeen => return saw("Expected “=”, but saw ", c),
                R::EqualsSeen => {
                    if c == '"' || c == '\'' {
                        return saw("Expected an unquoted IRI reference, but saw ", c);
                    }
                    if ws(c) {
                        return Err(bad(
                            name,
                            "Expected an IRI reference, but saw whitespace instead.",
                        ));
                    }
                    if s.ends_with(ws) {
                        return Err(bad(name, "Trailing whitespace."));
                    }
                    return check_iri(name, Kind::Ref, &s[i..]);
                }
            };
        }
        let message = match state {
            R::AtStart => "Expected a digit, but the literal ended.",
            R::DigitSeen => return Ok(()),
            R::SemicolonSeen => "Expected a space character, but the literal ended.",
            R::SpaceSeen => "Expected a space character or the letter “u”, but the literal ended.",
            R::USeen => "Expected the letter “r”, but the literal ended.",
            R::RSeen => "Expected the letter “l”, but the literal ended.",
            R::LSeen => "Expected “=”, but the literal ended.",
            R::EqualsSeen => "Expected an IRI reference, but the literal ended.",
        };
        Err(bad(name, message))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn result<T: Html5Datatype>(t: T, s: &str) -> Option<(String, bool)> {
        t.check(s)
            .err()
            .map(|e| (e.message.unwrap_or_default(), e.warning))
    }

    #[test]
    fn urls() {
        assert_eq!(
            result(IriRef, "a/b c.html").map(|r| r.0).as_deref(),
            Some("Bad URL: Illegal character in path segment. Space is not allowed.")
        );
        assert_eq!(result(IriRef, "https://example.org/a?b#c"), None);
        assert_eq!(result(IriRef, "javascript:void(0)"), None);
        assert_eq!(result(IriRef, "x-y:z"), None);
        assert_eq!(
            result(IriRef, "data:text/html,test#test"),
            Some((
                "Bad URL: Fragment is not allowed for data: URIs according to RFC 2397.".into(),
                true
            ))
        );
        assert_eq!(result(IriRef, "data:image/png;base64,iVBORw0KGgo="), None);
        assert_eq!(
            result(IriRef, "data:image/png;base64,iVB")
                .map(|r| r.0)
                .as_deref(),
            Some("Bad URL: null")
        );
        assert_eq!(
            result(IriRef, " ").map(|r| r.0).as_deref(),
            Some("Bad URL: Must be non-empty.")
        );
        assert_eq!(
            result(Iri, "foo").map(|r| r.0).as_deref(),
            Some("Bad absolute URL: The string “foo” is not an absolute URL.")
        );
        assert_eq!(result(Refresh, "5; url=http://example.org/"), None);
        assert_eq!(result(MicrodataProperty, "name"), None);
    }
}
