//! `org.htmlunit.csp.url.URI`: the URLs the checker matches against a policy.

use crate::CspError;
use crate::patterns::host_source;

/// `Constants.EMPTY_PORT`.
pub(crate) const EMPTY_PORT: i32 = -1;
/// `Constants.WILDCARD_PORT`.
pub(crate) const WILDCARD_PORT: i32 = -200;

/// A URL with a scheme, its scheme and host lowercase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Url {
    pub(crate) scheme: String,
    pub(crate) host: String,
    pub(crate) port: i32,
    pub(crate) path: String,
}

impl Url {
    /// `URI.parseURI`. `Ok(None)` when the text is not an absolute URL of the
    /// host-source grammar; `Err` for a port too large for an `int`.
    pub fn parse(uri: &str) -> Result<Option<Url>, CspError> {
        let Some(parts) = host_source(uri) else {
            return Ok(None);
        };
        let Some(scheme) = parts.scheme else {
            return Ok(None);
        };
        let scheme = scheme[..scheme.len() - "://".len()].to_ascii_lowercase();
        let port = match parts.port {
            None => default_port_for_protocol(&scheme),
            Some(port) => parse_port(port)?,
        };
        Ok(Some(Url {
            scheme,
            host: parts.host.to_ascii_lowercase(),
            port,
            path: parts.path.unwrap_or("").to_string(),
        }))
    }
}

/// The `port` group of the host-source grammar, `:*` or `:` and digits, as
/// `Host.parseHost` and `URI.parseURI` read it with `Integer.parseInt`.
pub(crate) fn parse_port(port: &str) -> Result<i32, CspError> {
    let digits = &port[1..];
    if digits == "*" {
        return Ok(WILDCARD_PORT);
    }
    digits
        .parse::<i32>()
        .map_err(|_| CspError::InvalidPort(digits.to_string()))
}

/// `URI.defaultPortForProtocol`, for a lowercase scheme.
pub(crate) fn default_port_for_protocol(scheme: &str) -> i32 {
    match scheme {
        "ftp" => 21,
        "gopher" => 70,
        "http" | "ws" => 80,
        "https" | "wss" => 443,
        _ => EMPTY_PORT,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_absolute_urls_only() {
        assert_eq!(Url::parse("a.png"), Ok(None));
        assert_eq!(
            Url::parse("HTTPS://Example.com/a.png?x#y"),
            Ok(Some(Url {
                scheme: "https".to_string(),
                host: "example.com".to_string(),
                port: 443,
                path: "/a.png".to_string(),
            }))
        );
        assert_eq!(
            Url::parse("http://a.com:99999999999/"),
            Err(CspError::InvalidPort("99999999999".to_string()))
        );
    }
}
