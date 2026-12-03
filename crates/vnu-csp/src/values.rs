//! The source-expression values of `org.htmlunit.csp.value`: `Hash`, `Host`,
//! `MediaType`, `Nonce` and `Scheme`.

use crate::CspError;
use crate::patterns::{host_source, is_base64_value, is_scheme, media_type};
use crate::url::{EMPTY_PORT, WILDCARD_PORT, default_port_for_protocol, parse_port};
use std::fmt;

/// `Hash.Algorithm`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Algorithm {
    Sha256,
    Sha384,
    Sha512,
}

impl Algorithm {
    pub fn name(self) -> &'static str {
        match self {
            Algorithm::Sha256 => "sha256",
            Algorithm::Sha384 => "sha384",
            Algorithm::Sha512 => "sha512",
        }
    }

    /// The length of a base64 digest of this algorithm.
    pub fn length(self) -> usize {
        match self {
            Algorithm::Sha256 => 44,
            Algorithm::Sha384 => 64,
            Algorithm::Sha512 => 88,
        }
    }
}

/// `Hash`: a `'sha256-...'` source expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hash {
    pub algorithm: Algorithm,
    pub base64_value: String,
}

impl Hash {
    /// `Hash.parseHash`. Java slices the token by UTF-16 index without checking
    /// its length, so a token as short as `'sha1'` throws; that is the `Err`.
    pub fn parse(value: &str) -> Result<Option<Hash>, CspError> {
        let lower = value.to_lowercase();
        if !(lower.starts_with("'sha") && lower.ends_with('\'')) {
            return Ok(None);
        }
        let lower_units: Vec<u16> = lower.encode_utf16().collect();
        let algorithm = match String::from_utf16_lossy(java_substring(&lower_units, 4, 7)?).as_str()
        {
            "256" => Algorithm::Sha256,
            "384" => Algorithm::Sha384,
            "512" => Algorithm::Sha512,
            _ => return Ok(None),
        };
        let units: Vec<u16> = value.encode_utf16().collect();
        let hash = String::from_utf16_lossy(java_substring(&units, 8, units.len() - 1)?);
        if !is_base64_value(&hash) {
            return Ok(None);
        }
        Ok(Some(Hash {
            algorithm,
            base64_value: hash,
        }))
    }

    /// The length Java's `String.length()` reports for the base64 value.
    pub(crate) fn base64_len(&self) -> usize {
        self.base64_value.encode_utf16().count()
    }
}

impl fmt::Display for Hash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "'{}-{}'", self.algorithm.name(), self.base64_value)
    }
}

/// `String.substring(begin, end)` over UTF-16 units, with its bounds check.
fn java_substring(units: &[u16], begin: usize, end: usize) -> Result<&[u16], CspError> {
    units.get(begin..end).ok_or(CspError::HashOutOfBounds {
        begin,
        end,
        length: units.len(),
    })
}

/// `Nonce`: a `'nonce-...'` source expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Nonce {
    pub base64_value: String,
}

impl Nonce {
    /// `Nonce.parseNonce`. Policies are ASCII, so byte and UTF-16 indices agree.
    pub(crate) fn parse(value: &str) -> Option<Nonce> {
        let lower = value.to_ascii_lowercase();
        if !(lower.starts_with("'nonce-") && lower.ends_with('\'')) {
            return None;
        }
        let nonce = value.get(7..value.len() - 1)?;
        is_base64_value(nonce).then(|| Nonce {
            base64_value: nonce.to_string(),
        })
    }
}

impl fmt::Display for Nonce {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "'nonce-{}'", self.base64_value)
    }
}

/// `Scheme`: a `scheme:` source expression, stored lowercase without the colon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Scheme {
    pub value: String,
}

impl Scheme {
    /// `Scheme.parseScheme`.
    pub(crate) fn parse(value: &str) -> Option<Scheme> {
        if !is_scheme(value) {
            return None;
        }
        let name = &value[..value.len() - 1];
        Some(Scheme {
            value: name.to_ascii_lowercase(),
        })
    }
}

impl fmt::Display for Scheme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:", self.value)
    }
}

/// `Host`: a host source expression, with its scheme and host lowercase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Host {
    pub scheme: Option<String>,
    pub host: String,
    pub port: i32,
    pub path: Option<String>,
}

impl Host {
    /// `Host.parseHost`. A port too large for an `int` is the `Err`.
    pub(crate) fn parse(value: &str) -> Result<Option<Host>, CspError> {
        let Some(parts) = host_source(value) else {
            return Ok(None);
        };
        let scheme = parts
            .scheme
            .map(|s| s[..s.len() - "://".len()].to_ascii_lowercase());
        let port = match parts.port {
            None => EMPTY_PORT,
            Some(port) => parse_port(port)?,
        };
        Ok(Some(Host {
            scheme,
            host: parts.host.to_ascii_lowercase(),
            port,
            path: parts.path.map(str::to_string),
        }))
    }
}

impl fmt::Display for Host {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let is_default_port = self.port == EMPTY_PORT
            || self
                .scheme
                .as_deref()
                .is_some_and(|scheme| self.port == default_port_for_protocol(scheme));
        if let Some(scheme) = &self.scheme {
            write!(f, "{scheme}://")?;
        }
        f.write_str(&self.host)?;
        if !is_default_port {
            if self.port == WILDCARD_PORT {
                f.write_str(":*")?;
            } else {
                write!(f, ":{}", self.port)?;
            }
        }
        f.write_str(self.path.as_deref().unwrap_or(""))
    }
}

/// `MediaType`: a `type/subtype` value of `plugin-types`, lowercase.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MediaType {
    pub media_type: String,
    pub subtype: String,
}

impl MediaType {
    /// `MediaType.parseMediaType`.
    pub(crate) fn parse(value: &str) -> Option<MediaType> {
        let (media_type, subtype) = media_type(value)?;
        Some(MediaType {
            media_type: media_type.to_ascii_lowercase(),
            subtype: subtype.to_ascii_lowercase(),
        })
    }
}

impl fmt::Display for MediaType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.media_type, self.subtype)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_parse() {
        let hash = Hash::parse("'SHA256-abc='").unwrap_or(None);
        assert_eq!(
            hash,
            Some(Hash {
                algorithm: Algorithm::Sha256,
                base64_value: "abc=".to_string()
            })
        );
        assert_eq!(Hash::parse("'sha1-abc'"), Ok(None));
        assert_eq!(
            Hash::parse("'sha1'"),
            Err(CspError::HashOutOfBounds {
                begin: 4,
                end: 7,
                length: 6
            })
        );
        assert_eq!(
            Hash::parse("'sha256'"),
            Err(CspError::HashOutOfBounds {
                begin: 8,
                end: 7,
                length: 8
            })
        );
    }

    #[test]
    fn host_display() {
        let host = Host::parse("HTTPS://A.com:443/x").ok().flatten();
        assert_eq!(
            host.map(|h| h.to_string()).as_deref(),
            Some("https://a.com/x")
        );
        let host = Host::parse("a.com:*").ok().flatten();
        assert_eq!(host.map(|h| h.to_string()).as_deref(), Some("a.com:*"));
        assert_eq!(
            Host::parse("a.com:99999999999"),
            Err(CspError::InvalidPort("99999999999".to_string()))
        );
    }

    #[test]
    fn nonce_and_scheme() {
        assert!(Nonce::parse("'nonce-'").is_none());
        assert_eq!(
            Nonce::parse("'NONCE-ab'").map(|n| n.to_string()).as_deref(),
            Some("'nonce-ab'")
        );
        assert_eq!(
            Scheme::parse("HTTPS:").map(|s| s.value).as_deref(),
            Some("https")
        );
        assert!(Scheme::parse("1x:").is_none());
    }
}
