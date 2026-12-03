//! The source-list directives of `org.htmlunit.csp.directive`:
//! `HostSourceDirective`, `SourceExpressionDirective` and
//! `FrameAncestorsDirective`. The constructors report what they find into the
//! policy's diagnostics, in Java's order.

mod other;

pub(crate) use other::{
    SandboxDirective, check_plugin_types, check_report_uri, check_require_trusted_types_for,
    check_trusted_types,
};

use crate::CspError;
use crate::patterns::is_unquoted_keyword;
use crate::policy::Diagnostic;
use crate::values::{Hash, Host, Nonce, Scheme};

/// The source expressions `HostSourceDirective` keeps.
#[derive(Debug, Default)]
pub(crate) struct HostSources {
    pub schemes: Vec<Scheme>,
    pub hosts: Vec<Host>,
    pub star: bool,
    pub self_: bool,
    /// `getNone()`: the `'none'` token as written.
    pub none: Option<String>,
}

impl HostSources {
    /// `HostSourceDirective.addHostOrSchemeDuringConstruction`. `kind` is
    /// `source-expression` or `ancestor-source`.
    fn add_host_or_scheme(
        &mut self,
        token: &str,
        lowcase_token: &str,
        kind: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), CspError> {
        if lowcase_token == "'none'" {
            if self.none.is_none() {
                self.none = Some(token.to_string());
            }
        } else if lowcase_token == "*" {
            if self.star {
                diagnostics.push(Diagnostic::warning(format!("Duplicate {kind} *")));
            } else {
                self.star = true;
            }
        } else if lowcase_token == "'self'" {
            if self.self_ {
                diagnostics.push(Diagnostic::warning(format!("Duplicate {kind} 'self'")));
            } else {
                self.self_ = true;
            }
        } else if let Some(scheme) = Scheme::parse(token) {
            if self.schemes.contains(&scheme) {
                diagnostics.push(Diagnostic::warning(format!("Duplicate scheme {scheme}")));
            } else {
                self.schemes.push(scheme);
            }
        } else {
            if is_unquoted_keyword(token) {
                diagnostics.push(Diagnostic::warning(format!(
                    "This host name is unusual, and likely meant to be a keyword that is \
                     missing the required quotes: '{token}'."
                )));
            }
            match Host::parse(token)? {
                Some(host) if self.hosts.contains(&host) => {
                    diagnostics.push(Diagnostic::warning(format!("Duplicate host {host}")));
                }
                Some(host) => self.hosts.push(host),
                None => {
                    diagnostics.push(Diagnostic::error(format!("Unrecognized {kind} {token}")));
                }
            }
        }
        Ok(())
    }

    /// The checks both constructors make once every token is read: `'none'`
    /// must stand alone, and the list must not be empty. `kind` is
    /// `source-expression` or `ancestor-source`.
    fn check_list(&self, len: usize, kind: &str, diagnostics: &mut Vec<Diagnostic>) {
        if self.none.is_some() && len > 1 {
            diagnostics.push(Diagnostic::error(format!(
                "'none' must not be combined with any other {kind}"
            )));
        }
        if len == 0 {
            let mut list = kind.to_string();
            list[..1].make_ascii_uppercase();
            diagnostics.push(Diagnostic::error(format!(
                "{list} lists cannot be empty (use 'none' instead)"
            )));
        }
    }
}

/// The keywords of `SourceExpressionDirective` that are flags, in the order
/// of its `switch`.
const FLAG_KEYWORDS: [&str; 7] = [
    "'unsafe-inline'",
    "'unsafe-eval'",
    "'strict-dynamic'",
    "'unsafe-hashes'",
    "'wasm-unsafe-eval'",
    "'report-sample'",
    "'unsafe-allow-redirects'",
];

/// `SourceExpressionDirective`.
#[derive(Debug, Default)]
pub(crate) struct SourceExpressionDirective {
    pub sources: HostSources,
    /// The flag keywords present, lowercase.
    flags: Vec<&'static str>,
    pub nonces: Vec<Nonce>,
    pub hashes: Vec<Hash>,
}

impl SourceExpressionDirective {
    pub(crate) fn new(
        values: &[&str],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<SourceExpressionDirective, CspError> {
        let mut directive = SourceExpressionDirective::default();
        for &token in values {
            let lowcase_token = token.to_ascii_lowercase();
            if let Some(&flag) = FLAG_KEYWORDS.iter().find(|&&k| k == lowcase_token) {
                if directive.flags.contains(&flag) {
                    diagnostics.push(Diagnostic::warning(format!(
                        "Duplicate source-expression {flag}"
                    )));
                } else {
                    directive.flags.push(flag);
                }
            } else if lowcase_token == "'unsafe-redirect'" {
                diagnostics.push(Diagnostic::error(
                    "'unsafe-redirect' has been removed from CSP as of version 2.0",
                ));
            } else if lowcase_token == "'unsafe-hashed-attributes'" {
                diagnostics.push(Diagnostic::error(
                    "'unsafe-hashed-attributes' was renamed to 'unsafe-hashes' in June 2018",
                ));
            } else if lowcase_token.starts_with("'nonce-") {
                match Nonce::parse(token) {
                    Some(nonce) if directive.nonces.contains(&nonce) => {
                        diagnostics.push(Diagnostic::warning(format!("Duplicate nonce {nonce}")));
                    }
                    Some(nonce) => directive.nonces.push(nonce),
                    None => {
                        diagnostics.push(Diagnostic::error(format!("Unrecognised nonce {token}")));
                    }
                }
            } else if lowcase_token.starts_with("'sha") {
                match Hash::parse(token)? {
                    Some(hash) => directive.add_hash(hash, diagnostics),
                    None => diagnostics.push(Diagnostic::error(
                        "'sha...' source-expression uses an unrecognized algorithm or does not \
                         match the base64-value grammar (or is missing its trailing \"'\")",
                    )),
                }
            } else {
                directive.sources.add_host_or_scheme(
                    token,
                    &lowcase_token,
                    "source-expression",
                    diagnostics,
                )?;
            }
        }
        directive
            .sources
            .check_list(values.len(), "source-expression", diagnostics);
        Ok(directive)
    }

    /// `SourceExpressionDirective.addHash`.
    fn add_hash(&mut self, hash: Hash, diagnostics: &mut Vec<Diagnostic>) {
        if self.hashes.contains(&hash) {
            diagnostics.push(Diagnostic::warning(format!("Duplicate hash {hash}")));
            return;
        }
        let expected = hash.algorithm.length();
        let got = hash.base64_len();
        if got != expected {
            diagnostics.push(Diagnostic::warning(format!(
                "Wrong length for {}: expected {expected}, got {got}",
                hash.algorithm.name()
            )));
        }
        if hash.base64_value.contains(['_', '-']) {
            diagnostics.push(Diagnostic::warning(
                "'_' and '-' in hashes can never match actual elements",
            ));
        }
        self.hashes.push(hash);
    }

    fn has_flag(&self, flag: &str) -> bool {
        self.flags.contains(&flag)
    }

    pub(crate) fn unsafe_inline(&self) -> bool {
        self.has_flag("'unsafe-inline'")
    }

    pub(crate) fn strict_dynamic(&self) -> bool {
        self.has_flag("'strict-dynamic'")
    }

    pub(crate) fn unsafe_hashes(&self) -> bool {
        self.has_flag("'unsafe-hashes'")
    }
}

/// `FrameAncestorsDirective`: only its diagnostics are needed.
pub(crate) fn check_frame_ancestors(
    values: &[&str],
    diagnostics: &mut Vec<Diagnostic>,
) -> Result<(), CspError> {
    let mut sources = HostSources::default();
    for &token in values {
        let lowcase_token = token.to_ascii_lowercase();
        sources.add_host_or_scheme(token, &lowcase_token, "ancestor-source", diagnostics)?;
    }
    sources.check_list(values.len(), "ancestor-source", diagnostics);
    Ok(())
}
