//! The directives of `org.htmlunit.csp.directive` that do not take source
//! lists: `plugin-types`, `report-uri`, `require-trusted-types-for`,
//! `sandbox` and `trusted-types`. Only `sandbox` matters to the queries; the
//! others are parsed for their diagnostics.

use crate::patterns::is_tt_policy_name;
use crate::policy::{Diagnostic, Severity};
use crate::values::MediaType;

/// `PluginTypesDirective`.
pub(crate) fn check_plugin_types(values: &[&str], diagnostics: &mut Vec<Diagnostic>) {
    let mut media_types: Vec<MediaType> = Vec::new();
    for &token in values {
        let Some(media_type) = MediaType::parse(token) else {
            diagnostics.push(Diagnostic::error(format!(
                "Expecting media-type but found \"{token}\""
            )));
            continue;
        };
        if media_types.contains(&media_type) {
            diagnostics.push(Diagnostic::warning(format!(
                "Duplicate media type {media_type}"
            )));
            continue;
        }
        if media_type.media_type == "*" || media_type.subtype == "*" {
            diagnostics.push(Diagnostic::warning(
                "Media types can only be matched literally. Make sure using `*` is not an oversight.",
            ));
        }
        media_types.push(media_type);
    }
}

/// `ReportUriDirective`.
pub(crate) fn check_report_uri(values: &[&str], diagnostics: &mut Vec<Diagnostic>) {
    for (index, uri) in values.iter().enumerate() {
        if values[..index].contains(uri) {
            diagnostics.push(Diagnostic::new(
                Severity::Info,
                "Duplicate report-to URI; are you sure you intend to get multiple copies of each report?",
            ));
        }
    }
    if values.is_empty() {
        diagnostics.push(Diagnostic::error(
            "The report-uri value requires at least one value",
        ));
    }
}

/// `RequireTrustedTypesForDirective`.
pub(crate) fn check_require_trusted_types_for(values: &[&str], diagnostics: &mut Vec<Diagnostic>) {
    if values.is_empty() {
        diagnostics.push(Diagnostic::error(
            "The require-trusted-types-for directive requires a value",
        ));
        return;
    }
    let mut script = false;
    for &token in values {
        if token.eq_ignore_ascii_case("'script'") {
            if script {
                diagnostics.push(Diagnostic::warning("Duplicate keyword 'script'"));
            }
            script = true;
        } else if is_quoted(token) {
            diagnostics.push(Diagnostic::error(format!(
                "Unrecognized require-trusted-types-for keyword {token}"
            )));
        } else {
            diagnostics.push(Diagnostic::error(format!(
                "Unrecognized require-trusted-types-for value {token} - keywords must be wrapped in single quotes"
            )));
        }
    }
}

/// `token.startsWith("'") && token.endsWith("'")`; a lone `'` counts.
fn is_quoted(token: &str) -> bool {
    token.starts_with('\'') && token.ends_with('\'')
}

/// `TrustedTypesDirective`.
pub(crate) fn check_trusted_types(values: &[&str], diagnostics: &mut Vec<Diagnostic>) {
    let mut none = false;
    let mut allow_duplicates = false;
    let mut star = false;
    let mut policy_names: Vec<&str> = Vec::new();
    for &token in values {
        match token.to_ascii_lowercase().as_str() {
            "'none'" => {
                if none {
                    diagnostics.push(Diagnostic::warning("Duplicate keyword 'none'"));
                }
                none = true;
            }
            "'allow-duplicates'" => {
                if allow_duplicates {
                    diagnostics.push(Diagnostic::warning("Duplicate keyword 'allow-duplicates'"));
                }
                allow_duplicates = true;
            }
            "*" => {
                if star {
                    diagnostics.push(Diagnostic::warning("Duplicate wildcard *"));
                } else {
                    diagnostics.push(Diagnostic::warning(
                        "Wildcard policy names (*) permit any policy name, which may reduce security",
                    ));
                }
                star = true;
            }
            _ if is_quoted(token) => {
                diagnostics.push(Diagnostic::error(format!(
                    "Unrecognized trusted-types keyword {token}"
                )));
            }
            _ if is_tt_policy_name(token) => {
                if policy_names.contains(&token) {
                    diagnostics.push(Diagnostic::warning(format!(
                        "Duplicate policy name {token}"
                    )));
                } else {
                    policy_names.push(token);
                }
            }
            _ => {
                diagnostics.push(Diagnostic::error(format!(
                    "Invalid trusted-types policy name {token}"
                )));
            }
        }
    }
    let has_names = !policy_names.is_empty();
    if values.is_empty() {
        diagnostics.push(Diagnostic::warning(
            "Empty trusted-types directive allows all policy names (use '*' or 'none' to be explicit)",
        ));
    }
    if none && (star || allow_duplicates || has_names) {
        diagnostics.push(Diagnostic::error(
            "'none' must not be combined with any other trusted-types expression",
        ));
    }
    if star && has_names {
        diagnostics.push(Diagnostic::warning(
            "Wildcard (*) permits any policy name, making specific policy names redundant",
        ));
    }
    if star && allow_duplicates {
        diagnostics.push(Diagnostic::warning(
            "'allow-duplicates' is redundant when wildcard (*) is present",
        ));
    }
    if allow_duplicates && !star && !has_names {
        diagnostics.push(Diagnostic::warning(
            "'allow-duplicates' has no effect without policy names or wildcard",
        ));
    }
}

/// The keywords of `SandboxDirective`, in the order of its `switch`.
const SANDBOX_KEYWORDS: [&str; 13] = [
    "allow-downloads",
    "allow-forms",
    "allow-modals",
    "allow-orientation-lock",
    "allow-pointer-lock",
    "allow-popups",
    "allow-popups-to-escape-sandbox",
    "allow-presentation",
    "allow-same-origin",
    "allow-scripts",
    "allow-storage-access-by-user-activation",
    "allow-top-navigation",
    "allow-top-navigation-by-user-activation",
];

/// `SandboxDirective`: the keywords present, lowercase.
#[derive(Debug, Default)]
pub(crate) struct SandboxDirective {
    keywords: Vec<&'static str>,
}

impl SandboxDirective {
    pub(crate) fn new(values: &[&str], diagnostics: &mut Vec<Diagnostic>) -> SandboxDirective {
        let mut directive = SandboxDirective::default();
        for &token in values {
            let lowcase_token = token.to_ascii_lowercase();
            match SANDBOX_KEYWORDS.iter().find(|&&k| k == lowcase_token) {
                Some(&keyword) if directive.keywords.contains(&keyword) => {
                    diagnostics.push(Diagnostic::warning(format!(
                        "Duplicate sandbox keyword {keyword}"
                    )));
                }
                Some(&keyword) => directive.keywords.push(keyword),
                None if token.starts_with('\'') => {
                    diagnostics.push(Diagnostic::error(format!(
                        "Unrecognized sandbox keyword {token} - note that sandbox keywords do not have \"'\"s"
                    )));
                }
                None => {
                    diagnostics.push(Diagnostic::error(format!(
                        "Unrecognized sandbox keyword {token}"
                    )));
                }
            }
        }
        directive
    }

    pub(crate) fn allow_scripts(&self) -> bool {
        self.keywords.contains(&"allow-scripts")
    }
}
