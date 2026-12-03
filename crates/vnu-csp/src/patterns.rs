//! The grammar of `org.htmlunit.csp.Constants`, `Directive`, `Utils` and
//! `TrustedTypesDirective`. The simple character-class patterns are spelled out
//! as functions; the URL grammar and the IP address patterns stay regexes.
//!
//! The regexes keep Java's semantics where the input may contain line
//! terminators (resource URLs come from attribute values): `$` also matches
//! before one final line terminator, and `.` does not match line terminators.

use regex::Regex;
use std::sync::LazyLock;

/// `Constants.SCHEME_PART`.
const SCHEME_PART: &str = r"[a-zA-Z][a-zA-Z0-9+\-.]*";
const HOST_PART: &str = r"\*|(?:\*\.)?[a-zA-Z0-9-]+(?:\.[a-zA-Z0-9-]+)*";
const PORT_PART: &str = r":(?:[0-9]+|\*)";
const PCHAR: &str = r"(?:[a-zA-Z0-9\-._~]|%[a-fA-F0-9]{2}|[!$&'()*+,;=]|[:@])";
/// Java's `.`: any character but a line terminator.
const JAVA_DOT: &str = r"[^\n\r\x{85}\x{2028}\x{2029}]";
/// Java's `$` without `MULTILINE`: the end of input, or before a final line
/// terminator.
const JAVA_END: &str = r"(?:\r\n|[\n\r\x{85}\x{2028}\x{2029}])?\z";
const IPV4: &str =
    r"(?:(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.){3}(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)";
const IPV6: &str = concat!(
    r"(?:(?:(?:[0-9A-Fa-f]{1,4}:){6}",
    r"|::(?:[0-9A-Fa-f]{1,4}:){5}",
    r"|(?:[0-9A-Fa-f]{1,4})?::(?:[0-9A-Fa-f]{1,4}:){4}",
    r"|(?:(?:[0-9A-Fa-f]{1,4}:){0,1}[0-9A-Fa-f]{1,4})?::(?:[0-9A-Fa-f]{1,4}:){3}",
    r"|(?:(?:[0-9A-Fa-f]{1,4}:){0,2}[0-9A-Fa-f]{1,4})?::(?:[0-9A-Fa-f]{1,4}:){2}",
    r"|(?:(?:[0-9A-Fa-f]{1,4}:){0,3}[0-9A-Fa-f]{1,4})?::[0-9A-Fa-f]{1,4}:",
    r"|(?:(?:[0-9A-Fa-f]{1,4}:){0,4}[0-9A-Fa-f]{1,4})?::)(?:[0-9A-Fa-f]{1,4}:[0-9A-Fa-f]{1,4}",
    r"|(?:(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.){3}(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?))",
    r"|(?:(?:[0-9A-Fa-f]{1,4}:){0,5}[0-9A-Fa-f]{1,4})?::[0-9A-Fa-f]{1,4}",
    r"|(?:(?:[0-9A-Fa-f]{1,4}:){0,6}[0-9A-Fa-f]{1,4})?::)",
);

/// The patterns are constants, so compiling them cannot fail at run time; the
/// `all_patterns_compile` test guards that. A pattern that did not compile would
/// match nothing.
fn compile(pattern: &str) -> Option<Regex> {
    Regex::new(pattern).ok()
}

/// `Constants.HOST_SOURCE_PATTERN`.
static HOST_SOURCE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    compile(&format!(
        "^(?<scheme>{SCHEME_PART}://)?(?<host>{HOST_PART})(?<port>{PORT_PART})?\
         (?<path>(?:/{PCHAR}*)+)?(?:\\?[^#]*)?(?:#{JAVA_DOT}*)?{JAVA_END}"
    ))
});
/// `Constants.MEDIA_TYPE_PATTERN`.
static MEDIA_TYPE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    let part = r"[a-zA-Z0-9!#$%^&*\-_+{}|'.`~]+";
    compile(&format!("^(?<type>{part})/(?<subtype>{part}){JAVA_END}"))
});
/// `Constants.IPv4address`.
static IPV4_ADDRESS: LazyLock<Option<Regex>> =
    LazyLock::new(|| compile(&format!("^{IPV4}{JAVA_END}")));
/// `Constants.IPv6addressWithOptionalBracket`.
static IPV6_ADDRESS: LazyLock<Option<Regex>> =
    LazyLock::new(|| compile(&format!(r"^(?:\[{IPV6}\]|{IPV6}){JAVA_END}")));
/// `Constants.IPV6loopback`.
static IPV6_LOOPBACK: LazyLock<Option<Regex>> =
    LazyLock::new(|| compile(&format!("^[0:]+:1{JAVA_END}")));

/// The named groups of a `HOST_SOURCE_PATTERN` match.
pub(crate) struct HostSourceParts<'a> {
    pub scheme: Option<&'a str>,
    pub host: &'a str,
    pub port: Option<&'a str>,
    pub path: Option<&'a str>,
}

/// `HOST_SOURCE_PATTERN.matcher(value).find()` and its groups.
pub(crate) fn host_source(value: &str) -> Option<HostSourceParts<'_>> {
    let caps = HOST_SOURCE.as_ref()?.captures(value)?;
    Some(HostSourceParts {
        scheme: caps.name("scheme").map(|m| m.as_str()),
        host: caps.name("host")?.as_str(),
        port: caps.name("port").map(|m| m.as_str()),
        path: caps.name("path").map(|m| m.as_str()),
    })
}

/// `MEDIA_TYPE_PATTERN.matcher(value).find()` and its `type` and `subtype`.
pub(crate) fn media_type(value: &str) -> Option<(&str, &str)> {
    let caps = MEDIA_TYPE.as_ref()?.captures(value)?;
    Some((caps.name("type")?.as_str(), caps.name("subtype")?.as_str()))
}

pub(crate) fn is_ipv4_address(s: &str) -> bool {
    IPV4_ADDRESS.as_ref().is_some_and(|re| re.is_match(s))
}

pub(crate) fn is_ipv6_address(s: &str) -> bool {
    IPV6_ADDRESS.as_ref().is_some_and(|re| re.is_match(s))
}

pub(crate) fn is_ipv6_loopback(s: &str) -> bool {
    IPV6_LOOPBACK.as_ref().is_some_and(|re| re.is_match(s))
}

/// `Constants.WHITESPACE_CHARS`: ASCII whitespace.
pub(crate) fn is_csp_whitespace(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\x0C' | '\r' | ' ')
}

/// `value.matches("^" + SCHEME_PART + ":$")`, as `Scheme.parseScheme` asks.
pub(crate) fn is_scheme(value: &str) -> bool {
    let Some(name) = value.strip_suffix(':') else {
        return false;
    };
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
}

/// `Constants.rfc7230TokenPattern`. Its inputs never hold line terminators.
pub(crate) fn is_rfc7230_token(value: &str) -> bool {
    !value.is_empty()
        && value.chars().all(|c| {
            c.is_ascii_alphanumeric()
                || matches!(
                    c,
                    '!' | '#'
                        | '$'
                        | '%'
                        | '&'
                        | '\''
                        | '*'
                        | '+'
                        | '-'
                        | '.'
                        | '^'
                        | '_'
                        | '`'
                        | '|'
                        | '~'
                )
        })
}

/// `Constants.UNQUOTED_KEYWORD_PATTERN`.
pub(crate) fn is_unquoted_keyword(value: &str) -> bool {
    matches!(
        value,
        "self"
            | "unsafe-inline"
            | "unsafe-eval"
            | "unsafe-redirect"
            | "none"
            | "strict-dynamic"
            | "unsafe-hashes"
            | "report-sample"
            | "unsafe-allow-redirects"
            | "wasm-unsafe-eval"
    )
}

/// `Directive.IS_DIRECTIVE_NAME`.
pub(crate) fn is_directive_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// `Utils.IS_BASE64_VALUE`: a `find`, so one base64 character anywhere is enough.
pub(crate) fn is_base64_value(value: &str) -> bool {
    value
        .chars()
        .any(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '-' | '_'))
}

/// `TrustedTypesDirective.TT_POLICY_NAME_PATTERN`.
pub(crate) fn is_tt_policy_name(value: &str) -> bool {
    !value.is_empty()
        && value.chars().all(|c| {
            c.is_ascii_alphanumeric() || matches!(c, '-' | '#' | '=' | '_' | '/' | '@' | '.' | '%')
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_patterns_compile() {
        assert!(HOST_SOURCE.is_some());
        assert!(MEDIA_TYPE.is_some());
        assert!(IPV4_ADDRESS.is_some());
        assert!(IPV6_ADDRESS.is_some());
        assert!(IPV6_LOOPBACK.is_some());
    }

    #[test]
    fn host_source_groups() {
        let p = host_source("https://*.Example.com:8080/a/b?q#f").expect("match");
        assert_eq!(p.scheme, Some("https://"));
        assert_eq!(p.host, "*.Example.com");
        assert_eq!(p.port, Some(":8080"));
        assert_eq!(p.path, Some("/a/b"));
        assert!(host_source("a.com/x y").is_none());
        assert!(host_source("a.com/x\n").is_some());
        assert!(host_source("a.com#x\n\n").is_none());
        assert!(host_source("'self'").is_none());
    }

    #[test]
    fn ip_addresses() {
        assert!(is_ipv4_address("127.0.0.1"));
        assert!(is_ipv4_address("001.2.3.4"));
        assert!(!is_ipv4_address("256.1.1.1"));
        assert!(is_ipv6_address("[::1]"));
        assert!(is_ipv6_loopback("0:0::1"));
    }

    #[test]
    fn base64_value_is_a_find() {
        assert!(is_base64_value("!!a!!"));
        assert!(!is_base64_value("==="));
        assert!(!is_base64_value(""));
    }
}
