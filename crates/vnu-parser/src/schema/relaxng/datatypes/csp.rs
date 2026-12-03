//! `ContentSecurityPolicy`: hands the policy to htmlunit-csp (`vnu_csp`) and
//! reports its diagnostics, reworded the way v.Nu rewords them.

use super::{Html5Datatype, bad, warning};
use regex::Regex;
use std::sync::LazyLock;
use vnu_csp::{CspError, Diagnostic, Severity, parse_serialized_csp, parse_serialized_csp_list};
use vnu_relaxng::DatatypeException;

/// `ContentSecurityPolicy.SANDBOX_KEYWORDS`.
const SANDBOX_KEYWORDS: &str = concat!(
    "(allow-forms|allow-modals|allow-pointer-lock",
    "|allow-downloads|allow-orientation-lock|allow-presentation",
    "|allow-popups-to-escape-sandbox|allow-popups|allow-same-origin",
    "|allow-scripts|allow-top-navigation",
    "|allow-top-navigation-by-user-activation",
    "|allow-top-navigation-to-custom-protocols)",
);

/// `ContentSecurityPolicy.DIRECTIVE_NAME`.
const DIRECTIVE_NAME: &str = concat!(
    r" \b(child-src|connect-src|default-src|font-src|frame-src|img-src",
    "|manifest-src|media-src|object-src|prefetch-src|script-src",
    "|style-src|worker-src|allow|options|referrer|report-uri",
    "|upgrade-insecure-requests|block-all-mixed-content|report-to)",
);

/// The patterns are constants, so compiling them cannot fail at run time; the
/// `patterns_compile` test guards that.
static SANDBOX_KEYWORD_RE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(SANDBOX_KEYWORDS).ok());
static DIRECTIVE_NAME_RE: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(DIRECTIVE_NAME).ok());

pub struct ContentSecurityPolicy;

impl Html5Datatype for ContentSecurityPolicy {
    fn name(&self) -> &'static str {
        "content security policy"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        let name = self.name();
        // As in Java: htmlunit-csp does not know these two sandbox keywords, so
        // they are removed before parsing instead of being reported.
        let policy_text = s
            .replace("allow-downloads", "")
            .replace("allow-presentation", "");
        let parsed = if policy_text.contains(',') {
            parse_serialized_csp_list(&policy_text)
        } else {
            parse_serialized_csp(&policy_text).map(|(_, diagnostics)| diagnostics)
        };
        let diagnostics = parsed.map_err(|e| bad(name, parse_failure(&e)))?;
        let (mut errors, mut warnings, mut others) = (String::new(), String::new(), String::new());
        for Diagnostic { severity, message } in &diagnostics {
            if message.contains("experimental directive") {
                continue;
            }
            let target = match severity {
                Severity::Error => &mut errors,
                Severity::Warning => &mut warnings,
                Severity::Info => &mut others,
            };
            target.push_str(&reword(message));
            target.push(' ');
        }
        if !errors.is_empty() {
            Err(bad(name, errors))
        } else if !warnings.is_empty() {
            Err(warning(bad(name, warnings)))
        } else if !others.is_empty() {
            Err(warning(bad(name, others)))
        } else {
            Ok(())
        }
    }
}

/// The `catch (IllegalArgumentException e)` of `checkValid`. Java lets the
/// `StringIndexOutOfBoundsException` of a too-short hash escape as an internal
/// error; here it is reported with its message like the others.
fn parse_failure(e: &CspError) -> String {
    match e {
        CspError::NotAscii(_) => {
            "Content Security Policy must contain only ASCII characters.".into()
        }
        _ => e.to_string(),
    }
}

/// `message.replaceAll(SANDBOX_KEYWORDS, "“$1”").replaceAll(DIRECTIVE_NAME, " “$1” ")`.
fn reword(message: &str) -> String {
    let mut text = message.to_string();
    if let Some(re) = SANDBOX_KEYWORD_RE.as_ref() {
        text = re.replace_all(&text, "“${1}”").into_owned();
    }
    if let Some(re) = DIRECTIVE_NAME_RE.as_ref() {
        text = re.replace_all(&text, " “${1}” ").into_owned();
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(s: &str) -> Result<(), DatatypeException> {
        ContentSecurityPolicy.check(s)
    }

    fn message(r: Result<(), DatatypeException>) -> (bool, String) {
        let e = r.err().unwrap_or_else(|| DatatypeException {
            message: None,
            segments: Vec::new(),
            warning: false,
        });
        (e.warning, e.segments.concat())
    }

    #[test]
    fn patterns_compile() {
        assert!(SANDBOX_KEYWORD_RE.is_some());
        assert!(DIRECTIVE_NAME_RE.is_some());
    }

    #[test]
    fn messages() {
        assert!(check("default-src 'self'; img-src *").is_ok());
        assert_eq!(
            message(check("img-src https://a.com:99999999999")),
            (false, "For input string: \"99999999999\"".into())
        );
        assert_eq!(
            message(check("img-src *, b.com")).1,
            "Directive name b.com contains characters outside the range ALPHA / DIGIT / \"-\" "
        );
        assert_eq!(
            message(check("img-src \u{e9}")).1,
            "Content Security Policy must contain only ASCII characters."
        );
        assert_eq!(
            message(check("script-src 'sha256-abc'")),
            (true, "Wrong length for sha256: expected 44, got 3 ".into())
        );
    }

    #[test]
    fn reword_quotes_keywords_and_directive_names() {
        assert_eq!(
            reword("The sandbox keyword allow-scripts in script-src"),
            "The sandbox keyword “allow-scripts” in “script-src” "
        );
    }
}
