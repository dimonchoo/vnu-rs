//! The `Policy` queries `CspEnforcementChecker` asks, and the source-list
//! matching of `Policy.doesUrlMatchSourceListInOrigin`.

use crate::directive::{HostSources, SourceExpressionDirective};
use crate::fetch::FetchDirectiveKind;
use crate::patterns::{is_ipv4_address, is_ipv6_address, is_ipv6_loopback};
use crate::url::{EMPTY_PORT, Url, WILDCARD_PORT, default_port_for_protocol};
use crate::utils::{decode_string, split_on_ascii_whitespace, strictly_split};
use crate::values::{Algorithm, Hash};
use crate::{CspError, Policy};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use ring::digest;

/// `Policy.InlineType`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum InlineType {
    Script,
    ScriptAttribute,
    Style,
    StyleAttribute,
}

impl InlineType {
    fn effective_directive(self) -> FetchDirectiveKind {
        match self {
            InlineType::Script => FetchDirectiveKind::ScriptSrcElem,
            InlineType::ScriptAttribute => FetchDirectiveKind::ScriptSrcAttr,
            InlineType::Style => FetchDirectiveKind::StyleSrcElem,
            InlineType::StyleAttribute => FetchDirectiveKind::StyleSrcAttr,
        }
    }
}

impl Policy {
    /// `getGoverningDirectiveForEffectiveDirective`.
    fn governing_directive(&self, kind: FetchDirectiveKind) -> Option<&SourceExpressionDirective> {
        kind.fallback_list()
            .iter()
            .find_map(|&candidate| self.fetch_directive(candidate))
    }

    /// Whether a `sandbox` directive without `allow-scripts` blocks every script.
    fn sandbox_blocks_scripts(&self) -> bool {
        self.sandbox.as_ref().is_some_and(|s| !s.allow_scripts())
    }

    /// `allowsExternalScript`. `Err` when an `integrity` token is a
    /// too-short `sha...` value, which Java throws.
    pub fn allows_external_script(
        &self,
        nonce: Option<&str>,
        integrity: Option<&str>,
        script_url: Option<&Url>,
        parser_inserted: Option<bool>,
        origin: Option<&Url>,
    ) -> Result<bool, CspError> {
        if self.sandbox_blocks_scripts() {
            return Ok(false);
        }
        let Some(directive) = self.governing_directive(FetchDirectiveKind::ScriptSrcElem) else {
            return Ok(true);
        };
        if nonce_matches(directive, nonce) {
            return Ok(true);
        }
        if let Some(integrity) = integrity
            && !directive.hashes.is_empty()
            && integrity_matches(directive, integrity)?
        {
            return Ok(true);
        }
        if directive.strict_dynamic() {
            return Ok(!parser_inserted.unwrap_or(true));
        }
        Ok(script_url.is_some_and(|url| does_url_match(url, &directive.sources, origin)))
    }

    /// `allowsInlineScript`.
    pub fn allows_inline_script(
        &self,
        nonce: Option<&str>,
        source: Option<&str>,
        parser_inserted: Option<bool>,
    ) -> bool {
        !self.sandbox_blocks_scripts()
            && self.does_element_match(InlineType::Script, nonce, source, parser_inserted)
    }

    /// `allowsScriptAsAttribute`.
    pub fn allows_script_as_attribute(&self, source: Option<&str>) -> bool {
        !self.sandbox_blocks_scripts()
            && self.does_element_match(InlineType::ScriptAttribute, None, source, None)
    }

    /// `allowsExternalStyle`.
    pub fn allows_external_style(
        &self,
        nonce: Option<&str>,
        style_url: Option<&Url>,
        origin: Option<&Url>,
    ) -> bool {
        let Some(directive) = self.governing_directive(FetchDirectiveKind::StyleSrcElem) else {
            return true;
        };
        nonce_matches(directive, nonce)
            || style_url.is_some_and(|url| does_url_match(url, &directive.sources, origin))
    }

    /// `allowsInlineStyle`.
    pub fn allows_inline_style(&self, nonce: Option<&str>, source: Option<&str>) -> bool {
        self.does_element_match(InlineType::Style, nonce, source, None)
    }

    /// `allowsStyleAsAttribute`.
    pub fn allows_style_as_attribute(&self, source: Option<&str>) -> bool {
        self.does_element_match(InlineType::StyleAttribute, None, source, None)
    }

    /// `allowsFrame`, `allowsImage`, `allowsMedia`, `allowsObject` and the
    /// other fetches of a URL, by the effective directive they ask for.
    pub fn allows_fetch(
        &self,
        kind: FetchDirectiveKind,
        source: Option<&Url>,
        origin: Option<&Url>,
    ) -> bool {
        let Some(directive) = self.governing_directive(kind) else {
            return true;
        };
        source.is_some_and(|url| does_url_match(url, &directive.sources, origin))
    }

    /// `doesElementMatchSourceListForTypeAndSource`.
    fn does_element_match(
        &self,
        inline_type: InlineType,
        nonce: Option<&str>,
        source: Option<&str>,
        parser_inserted: Option<bool>,
    ) -> bool {
        let Some(directive) = self.governing_directive(inline_type.effective_directive()) else {
            return true;
        };
        let is_script = matches!(
            inline_type,
            InlineType::Script | InlineType::ScriptAttribute
        );
        let allow_all_inline = directive.nonces.is_empty()
            && directive.hashes.is_empty()
            && !(is_script && directive.strict_dynamic())
            && directive.unsafe_inline();
        if allow_all_inline || nonce_matches(directive, nonce) {
            return true;
        }
        if let Some(source) = source {
            let hashes_apply = matches!(inline_type, InlineType::Script | InlineType::Style)
                || directive.unsafe_hashes();
            if !directive.hashes.is_empty()
                && hashes_apply
                && source_hash_matches(directive, source)
            {
                return true;
            }
        }
        inline_type == InlineType::Script
            && directive.strict_dynamic()
            && !parser_inserted.unwrap_or(true)
    }
}

/// A non-empty nonce equal to one of the directive's.
fn nonce_matches(directive: &SourceExpressionDirective, nonce: Option<&str>) -> bool {
    nonce.is_some_and(|nonce| {
        !nonce.is_empty() && directive.nonces.iter().any(|n| n.base64_value == nonce)
    })
}

/// The `integrity` branch of `allowsExternalScript`: every hash the attribute
/// names is in the directive, and it names at least one.
fn integrity_matches(
    directive: &SourceExpressionDirective,
    integrity: &str,
) -> Result<bool, CspError> {
    let mut at_least_one = false;
    for source in split_on_ascii_whitespace(integrity) {
        let Some(hash) = Hash::parse(&format!("'{source}'"))? else {
            continue;
        };
        if !directive.hashes.contains(&hash) {
            return Ok(false);
        }
        at_least_one = true;
    }
    Ok(at_least_one)
}

/// The hash branch of `doesElementMatchSourceListForTypeAndSource`.
fn source_hash_matches(directive: &SourceExpressionDirective, source: &str) -> bool {
    directive.hashes.iter().any(|hash| {
        let algorithm = match hash.algorithm {
            Algorithm::Sha256 => &digest::SHA256,
            Algorithm::Sha384 => &digest::SHA384,
            Algorithm::Sha512 => &digest::SHA512,
        };
        let actual = STANDARD.encode(digest::digest(algorithm, source.as_bytes()));
        actual == hash.base64_value.replace('-', "+").replace('_', "/")
    })
}

/// `doesUrlMatchSourceListInOrigin`.
fn does_url_match(url: &Url, list: &HostSources, origin: Option<&Url>) -> bool {
    let url_scheme = url.scheme.as_str();
    if list.star
        && (matches!(url_scheme, "ftp" | "http" | "https")
            || origin.is_some_and(|o| o.scheme == url_scheme))
    {
        return true;
    }
    if list
        .schemes
        .iter()
        .any(|scheme| scheme_part_matches(&scheme.value, url_scheme))
    {
        return true;
    }
    for expression in &list.hosts {
        let scheme_matches = match (&expression.scheme, origin) {
            (Some(scheme), _) => scheme_part_matches(scheme, url_scheme),
            (None, Some(origin)) => scheme_part_matches(&origin.scheme, url_scheme),
            (None, None) => false,
        };
        if scheme_matches
            && host_part_matches(&expression.host, &url.host)
            && port_part_matches(expression.port, url.port, url_scheme)
            && path_part_matches(expression.path.as_deref().unwrap_or(""), &url.path)
        {
            return true;
        }
    }
    list.self_ && origin.is_some_and(|origin| self_matches(url, origin))
}

/// The `'self'` branch of `doesUrlMatchSourceListInOrigin`.
fn self_matches(url: &Url, origin: &Url) -> bool {
    let url_scheme = url.scheme.as_str();
    let origin_scheme = origin.scheme.as_str();
    origin.host == url.host
        && (origin.port == url.port
            || origin.port == default_port_for_protocol(origin_scheme)
                && url.port == default_port_for_protocol(url_scheme))
        && (url_scheme == "https"
            || url_scheme == "wss"
            || origin_scheme == "http" && (url_scheme == "http" || url_scheme == "ws"))
}

/// `schemePartMatches`.
fn scheme_part_matches(a: &str, b: &str) -> bool {
    a == b
        || a == "http" && b == "https"
        || a == "ws" && matches!(b, "wss" | "http" | "https")
        || a == "wss" && b == "https"
}

/// `hostPartMatches`.
fn host_part_matches(a: &str, b: &str) -> bool {
    if let Some(remaining) = a.strip_prefix('*') {
        return b
            .to_ascii_lowercase()
            .ends_with(&remaining.to_ascii_lowercase());
    }
    if !a.eq_ignore_ascii_case(b) {
        return false;
    }
    !((is_ipv4_address(a) && a != "127.0.0.1") || is_ipv6_address(a) || is_ipv6_loopback(a))
}

/// `portPartMatches`.
fn port_part_matches(a: i32, port_b: i32, scheme_b: &str) -> bool {
    if a == EMPTY_PORT {
        return port_b == default_port_for_protocol(scheme_b);
    }
    if a == WILDCARD_PORT || a == port_b {
        return true;
    }
    port_b == EMPTY_PORT && a == default_port_for_protocol(scheme_b)
}

/// `pathPartMatches`.
fn path_part_matches(path_a: &str, path_b: &str) -> bool {
    if path_a.is_empty() || path_a == "/" && path_b.is_empty() {
        return true;
    }
    let exact_match = !path_a.ends_with('/');
    let mut list_a = strictly_split(path_a, '/');
    let list_b = strictly_split(path_b, '/');
    if list_a.len() > list_b.len() || exact_match && list_a.len() != list_b.len() {
        return false;
    }
    if !exact_match {
        list_a.pop();
    }
    list_a
        .iter()
        .zip(&list_b)
        .all(|(a, b)| decode_string(a) == decode_string(b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse_serialized_csp;

    fn policy(text: &str) -> Policy {
        parse_serialized_csp(text)
            .map(|(p, _)| p)
            .unwrap_or_default()
    }

    fn url(text: &str) -> Option<Url> {
        Url::parse(text).ok().flatten()
    }

    #[test]
    fn image_matching() {
        let p = policy("default-src 'self'; img-src https://*.example.com/img/");
        let allows = |u: &str| p.allows_fetch(FetchDirectiveKind::ImgSrc, url(u).as_ref(), None);
        assert!(allows("https://cdn.example.com/img/a.png"));
        assert!(!allows("http://cdn.example.com/img/a.png"));
        assert!(!allows("https://cdn.example.com/other/a.png"));
        assert!(!allows("a.png"));
        assert!(!p.allows_fetch(FetchDirectiveKind::FontSrc, None, None));
        assert!(policy("img-src *").allows_fetch(
            FetchDirectiveKind::ImgSrc,
            url("http://x.y").as_ref(),
            None
        ));
    }

    #[test]
    fn inline_hashes_and_nonces() {
        // sha256 of "alert(1)".
        let p =
            policy("script-src 'sha256-bhHHL3z2vDgxUt0W3dWQOrprscmda2Y5pLsLg4GF+pI=' 'nonce-abc'");
        assert!(p.allows_inline_script(None, Some("alert(1)"), Some(true)));
        assert!(!p.allows_inline_script(None, Some("alert(2)"), Some(true)));
        assert!(p.allows_inline_script(Some("abc"), Some("alert(2)"), Some(true)));
        assert!(!p.allows_script_as_attribute(Some("alert(1)")));
        assert!(policy("script-src 'unsafe-inline'").allows_inline_script(
            None,
            Some("x"),
            Some(true)
        ));
        assert!(!policy("sandbox; script-src *").allows_inline_script(None, Some("x"), Some(true)));
    }

    #[test]
    fn integrity_bypass() {
        let p = policy("script-src 'sha256-bhHHL3z2vDgxUt0W3dWQOrprscmda2Y5pLsLg4GF+pI='");
        let integrity = Some("sha256-bhHHL3z2vDgxUt0W3dWQOrprscmda2Y5pLsLg4GF+pI=");
        assert_eq!(
            p.allows_external_script(None, integrity, None, Some(true), None),
            Ok(true)
        );
        assert_eq!(
            p.allows_external_script(None, Some("md5-x"), None, Some(true), None),
            Ok(false)
        );
        assert!(
            p.allows_external_script(None, Some("sha"), None, Some(true), None)
                .is_err()
        );
    }

    #[test]
    fn paths() {
        assert!(path_part_matches("/a/", "/a/b/c"));
        assert!(!path_part_matches("/a", "/a/b"));
        assert!(path_part_matches("/a%20b", "/a+b"));
        assert!(path_part_matches("/", ""));
    }
}
