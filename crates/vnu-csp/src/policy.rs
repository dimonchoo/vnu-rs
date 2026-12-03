//! `org.htmlunit.csp.Policy`: parsing a serialized policy and the diagnostics
//! `Policy.add` reports for each directive.

use crate::CspError;
use crate::directive::{
    SandboxDirective, SourceExpressionDirective, check_frame_ancestors, check_plugin_types,
    check_report_uri, check_require_trusted_types_for, check_trusted_types,
};
use crate::fetch::FetchDirectiveKind;
use crate::patterns::{is_csp_whitespace, is_directive_name, is_rfc7230_token};
use crate::utils::split_on_ascii_whitespace;

/// `Policy.Severity`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Info,
    Warning,
    Error,
}

/// One message of a `PolicyErrorConsumer`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub message: String,
}

impl Diagnostic {
    pub(crate) fn new(severity: Severity, message: impl Into<String>) -> Diagnostic {
        Diagnostic {
            severity,
            message: message.into(),
        }
    }

    pub(crate) fn error(message: impl Into<String>) -> Diagnostic {
        Diagnostic::new(Severity::Error, message)
    }

    pub(crate) fn warning(message: impl Into<String>) -> Diagnostic {
        Diagnostic::new(Severity::Warning, message)
    }
}

/// A parsed policy: the directives the checker's queries read, and which of
/// the others are set, which `Policy.add` needs to report duplicates.
#[derive(Debug, Default)]
pub struct Policy {
    /// `fetchDirectives_`: the first directive of each kind.
    pub(crate) fetch_directives: Vec<(FetchDirectiveKind, SourceExpressionDirective)>,
    pub(crate) sandbox: Option<SandboxDirective>,
    /// The other directives `Policy.add` stores, by lowercase name.
    seen: Vec<&'static str>,
}

/// `Policy.parseSerializedCSP`. `Err` for what Java throws: a policy that is
/// not ASCII or has a comma, a port too large for an `int`, or a too-short
/// `'sha...'` token.
pub fn parse_serialized_csp(serialized: &str) -> Result<(Policy, Vec<Diagnostic>), CspError> {
    enforce_ascii(serialized)?;
    if serialized.contains(',') {
        return Err(CspError::Comma);
    }
    let mut policy = Policy::default();
    let mut diagnostics = Vec::new();
    for token in serialized.split(';') {
        let stripped = token.trim_matches(is_csp_whitespace);
        if stripped.is_empty() {
            continue;
        }
        let name_end = stripped.find(is_csp_whitespace).unwrap_or(stripped.len());
        let (name, rest) = stripped.split_at(name_end);
        let values = split_on_ascii_whitespace(rest);
        policy.add(name, &values, &mut diagnostics)?;
    }
    Ok((policy, diagnostics))
}

/// `Policy.parseSerializedCSPList`, for its diagnostics: the datatype asks for
/// nothing else.
pub fn parse_serialized_csp_list(serialized: &str) -> Result<Vec<Diagnostic>, CspError> {
    enforce_ascii(serialized)?;
    let mut diagnostics = Vec::new();
    for token in serialized.split(',') {
        let (_, policy_diagnostics) = parse_serialized_csp(token)?;
        diagnostics.extend(policy_diagnostics);
    }
    Ok(diagnostics)
}

/// `Policy.enforceAscii`.
fn enforce_ascii(s: &str) -> Result<(), CspError> {
    if s.is_ascii() {
        Ok(())
    } else {
        Err(CspError::NotAscii(s.to_string()))
    }
}

/// The directives `Policy.add` stores once and reports again as duplicates,
/// other than the fetch directives and `sandbox`.
const SINGLE_DIRECTIVES: [&str; 11] = [
    "base-uri",
    "block-all-mixed-content",
    "form-action",
    "frame-ancestors",
    "navigate-to",
    "plugin-types",
    "report-to",
    "report-uri",
    "trusted-types",
    "require-trusted-types-for",
    "upgrade-insecure-requests",
];

impl Policy {
    /// `Policy.add`. Each directive reports its own diagnostics first, then
    /// `Duplicate directive` follows when the policy already had it.
    fn add(
        &mut self,
        name: &str,
        values: &[&str],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), CspError> {
        let lowcase_name = name.to_ascii_lowercase();
        let single = SINGLE_DIRECTIVES
            .iter()
            .copied()
            .find(|&n| n == lowcase_name);
        let already_set = single.is_some_and(|n| self.seen.contains(&n));
        let stored = match lowcase_name.as_str() {
            "base-uri" | "form-action" | "navigate-to" => {
                SourceExpressionDirective::new(values, diagnostics)?;
                true
            }
            "block-all-mixed-content" | "upgrade-insecure-requests" => {
                if !already_set && !values.is_empty() {
                    diagnostics.push(Diagnostic::error(format!(
                        "The {lowcase_name} directive does not support values"
                    )));
                }
                true
            }
            "frame-ancestors" => {
                check_frame_ancestors(values, diagnostics)?;
                true
            }
            "plugin-types" => {
                diagnostics.push(Diagnostic::warning(
                    "The plugin-types directive has been deprecated",
                ));
                check_plugin_types(values, diagnostics);
                true
            }
            "report-to" => already_set || check_report_to(values, diagnostics),
            "referrer" => {
                diagnostics.push(Diagnostic::warning(
                    "The referrer directive has been deprecated in favor of the Referrer-Policy header",
                ));
                false
            }
            "report-uri" => {
                diagnostics.push(Diagnostic::warning(
                    "The report-uri directive has been deprecated in favor of the new report-to directive",
                ));
                check_report_uri(values, diagnostics);
                true
            }
            "sandbox" => {
                let sandbox = SandboxDirective::new(values, diagnostics);
                if self.sandbox.is_some() {
                    add_duplicate(&lowcase_name, diagnostics);
                } else {
                    self.sandbox = Some(sandbox);
                }
                return Ok(());
            }
            "trusted-types" => {
                check_trusted_types(values, diagnostics);
                true
            }
            "require-trusted-types-for" => {
                check_require_trusted_types_for(values, diagnostics);
                true
            }
            _ => return self.add_other(name, &lowcase_name, values, diagnostics),
        };
        if let Some(single) = single {
            if already_set {
                add_duplicate(&lowcase_name, diagnostics);
            } else if stored {
                self.seen.push(single);
            }
        }
        Ok(())
    }

    /// The `default` branch of `Policy.add`: fetch directives and names it does
    /// not know.
    fn add_other(
        &mut self,
        name: &str,
        lowcase_name: &str,
        values: &[&str],
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<(), CspError> {
        if !is_directive_name(name) {
            diagnostics.push(Diagnostic::error(format!(
                "Directive name {name} contains characters outside the range ALPHA / DIGIT / \"-\""
            )));
            return Ok(());
        }
        let Some(kind) = FetchDirectiveKind::from_name(lowcase_name) else {
            diagnostics.push(Diagnostic::warning(format!(
                "Unrecognized directive {lowcase_name}"
            )));
            return Ok(());
        };
        if kind == FetchDirectiveKind::PrefetchSrc {
            diagnostics.push(Diagnostic::warning(
                "The prefetch-src directive has been deprecated",
            ));
        }
        let directive = SourceExpressionDirective::new(values, diagnostics)?;
        if self.fetch_directive(kind).is_some() {
            add_duplicate(lowcase_name, diagnostics);
        } else {
            self.fetch_directives.push((kind, directive));
        }
        Ok(())
    }

    pub(crate) fn fetch_directive(
        &self,
        kind: FetchDirectiveKind,
    ) -> Option<&SourceExpressionDirective> {
        self.fetch_directives
            .iter()
            .find(|(k, _)| *k == kind)
            .map(|(_, directive)| directive)
    }
}

/// The `report-to` branch of `Policy.add` for a policy without one: whether
/// the value was a valid token, which is when Java stores it.
fn check_report_to(values: &[&str], diagnostics: &mut Vec<Diagnostic>) -> bool {
    match values {
        [] => {
            diagnostics.push(Diagnostic::error(
                "The report-to directive requires a value",
            ));
            false
        }
        [token] if is_rfc7230_token(token) => true,
        [token] => {
            diagnostics.push(Diagnostic::error(format!(
                "Expecting RFC 7230 token but found \"{token}\""
            )));
            false
        }
        _ => {
            diagnostics.push(Diagnostic::error(format!(
                "The report-to directive requires exactly one value (found {})",
                values.len()
            )));
            false
        }
    }
}

fn add_duplicate(lowcase_name: &str, diagnostics: &mut Vec<Diagnostic>) {
    diagnostics.push(Diagnostic::warning(format!(
        "Duplicate directive {lowcase_name}"
    )));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn messages(policy: &str) -> Vec<String> {
        match parse_serialized_csp(policy) {
            Ok((_, diagnostics)) => diagnostics.into_iter().map(|d| d.message).collect(),
            Err(e) => vec![format!("Err: {e}")],
        }
    }

    #[test]
    fn duplicates_follow_the_directive_diagnostics() {
        assert_eq!(
            messages("img-src a b; IMG-SRC 'self' 'self'"),
            vec![
                "Duplicate source-expression 'self'".to_string(),
                "Duplicate directive img-src".to_string()
            ]
        );
        assert_eq!(
            messages("report-to a b; report-to c"),
            vec!["The report-to directive requires exactly one value (found 2)".to_string()]
        );
        assert_eq!(
            messages("upgrade-insecure-requests x; upgrade-insecure-requests y"),
            vec![
                "The upgrade-insecure-requests directive does not support values".to_string(),
                "Duplicate directive upgrade-insecure-requests".to_string()
            ]
        );
    }

    #[test]
    fn unknown_and_bad_names() {
        assert_eq!(
            messages("foo-bar x; f@o x"),
            vec![
                "Unrecognized directive foo-bar".to_string(),
                "Directive name f@o contains characters outside the range ALPHA / DIGIT / \"-\""
                    .to_string()
            ]
        );
    }

    #[test]
    fn thrown_errors() {
        assert_eq!(messages("a, b"), vec![format!("Err: {}", CspError::Comma)]);
        assert_eq!(
            messages("img-src https://a.com:99999999999"),
            vec!["Err: For input string: \"99999999999\"".to_string()]
        );
    }
}
