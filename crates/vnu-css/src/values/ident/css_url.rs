//! `org.w3c.css.values.CssURL`.

use std::fmt;

use crate::util::{ApplContext, InvalidParam};
use crate::values::string_utils::{convert_ident, java_trim};
use crate::values::{fixed_type, types};

/// Protocols the JDK has a `URLStreamHandler` for: `new URL(base, spec)`
/// throws `MalformedURLException: unknown protocol` for any other.
const KNOWN_PROTOCOLS: &[&str] = &[
    "file", "ftp", "http", "https", "jar", "jmod", "jrt", "mailto",
];

#[derive(Clone, Debug, Default)]
pub struct CssURL {
    value: String,
    add_quotes: bool,
}

fixed_type!(CssURL, types::CSS_URL);

impl CssURL {
    pub fn new() -> CssURL {
        CssURL::default()
    }

    /// `set(s, ac, base)`: `s` is the whole `url(...)` token. `base` is the
    /// document URL the reference resolves against (Java's `URL base`).
    pub fn set(
        &mut self,
        s: &str,
        ac: &ApplContext,
        base: Option<&str>,
    ) -> Result<(), InvalidParam> {
        let err = || InvalidParam::new("url", &[s]);
        // Java throws StringIndexOutOfBoundsException on a malformed token;
        // the lexer never produces one.
        let ppos = s.find('(').ok_or_else(err)?;
        let url_heading = s[..ppos].to_lowercase();
        let inner = s.get(ppos + 1..s.len().saturating_sub(1)).unwrap_or("");
        let mut urlname = java_trim(inner);
        if let Some(firstc) = urlname.chars().next()
            && (firstc == '"' || firstc == '\'')
        {
            if urlname.len() > 1 && urlname.ends_with(firstc) {
                urlname = &urlname[1..urlname.len() - 1];
                self.add_quotes = true;
            } else {
                return Err(err());
            }
        }
        self.value = filter_url_data(urlname);
        let url_heading = convert_ident(&url_heading, ac)?.to_lowercase();
        if !url_heading.starts_with("url") {
            return Err(err());
        }
        if urlname.contains("data:") {
            return Ok(());
        }
        // `ac.addLinkedURI(getURL())`: only the MalformedURLException matters.
        if !resolves(base, &self.value) {
            return Err(err());
        }
        Ok(())
    }

    /// `get()`: the URL text, unquoted, with `<` and `>` escaped.
    pub fn get(&self) -> &str {
        &self.value
    }
}

/// `filterURLData`.
fn filter_url_data(source: &str) -> String {
    let mut sb = String::with_capacity(source.len());
    for c in source.chars() {
        match c {
            '<' => sb.push_str("%3c"),
            '>' => sb.push_str("%3e"),
            _ => sb.push(c),
        }
    }
    sb
}

/// The scheme `java.net.URL` finds at the start of `spec`, lowercased:
/// letters, digits, `+`, `-`, `.` up to a `:` before any `/`.
fn scheme(spec: &str) -> Option<String> {
    let end = spec.find(['/', ':'])?;
    if spec.as_bytes()[end] != b':' {
        return None;
    }
    let s = &spec[..end];
    let mut chars = s.chars();
    let first = chars.next()?;
    if !first.is_alphabetic() {
        return None;
    }
    if !chars.all(|c| c.is_alphanumeric() || matches!(c, '.' | '+' | '-')) {
        return None;
    }
    Some(s.to_lowercase())
}

/// Whether `new URL(base, spec)` succeeds. Only the protocol checks and the
/// `jar:` `!/` check are ported; bad ports or hosts are not detected.
fn resolves(base: Option<&str>, spec: &str) -> bool {
    let mut spec = java_trim(spec);
    if spec.len() >= 4 && spec[..4].eq_ignore_ascii_case("url:") {
        spec = &spec[4..];
    }
    let own = if spec.starts_with('#') {
        None
    } else {
        scheme(spec)
    };
    let has_own = own.is_some();
    let protocol = match own {
        Some(p) => p,
        None => match base.and_then(scheme) {
            Some(p) => p,
            None => return false,
        },
    };
    if !KNOWN_PROTOCOLS.contains(&protocol.as_str()) {
        return false;
    }
    if protocol == "jar" {
        let full = if has_own {
            spec.to_string()
        } else {
            format!("{}{spec}", base.unwrap_or(""))
        };
        return full.contains("!/");
    }
    true
}

impl fmt::Display for CssURL {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.add_quotes {
            write!(f, "url(\"{}\")", self.value)
        } else {
            write!(f, "url({})", self.value)
        }
    }
}

impl PartialEq for CssURL {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(s: &str) -> Result<CssURL, InvalidParam> {
        let mut u = CssURL::new();
        u.set(
            s,
            &ApplContext::default(),
            Some("file://localhost/StyleElement"),
        )?;
        Ok(u)
    }

    #[test]
    fn parses_urls() {
        assert_eq!(url("url( a.png )").unwrap().to_string(), "url(a.png)");
        assert_eq!(url("URL('a<b')").unwrap().to_string(), "url(\"a%3cb\")");
        assert_eq!(url("url(\"a')").unwrap_err().error_type, "url");
        assert!(url("url(foo:bar)").is_err());
        assert!(url("url(https://x/y)").is_ok());
        assert!(url("url(data:image/png;base64,xx)").is_ok());
        assert!(url("url(#frag)").is_ok());
        assert!(url("url(jar:file:/x)").is_err());
        assert!(url("url()").is_ok());
    }
}
