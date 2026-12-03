//! Port of the htmlunit-csp 4.22.0 library (`org.htmlunit.csp`) that the Nu HTML
//! Checker uses to parse Content Security Policies and to match resources against
//! them. Only the parts the checker reaches are ported: policy parsing with all of
//! its diagnostics, and the queries `CspEnforcementChecker` asks.

mod directive;
mod fetch;
mod matching;
mod patterns;
mod policy;
mod url;
mod utils;
mod values;

pub use fetch::FetchDirectiveKind;
pub use policy::{Diagnostic, Policy, Severity, parse_serialized_csp, parse_serialized_csp_list};
pub use url::Url;
pub use values::Hash;

use std::fmt;

/// The exceptions htmlunit-csp throws while parsing a policy or a URL. Java
/// signals each with an unchecked exception; here they are ordinary errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CspError {
    /// `IllegalArgumentException("string is not ascii: \"...\"")` from
    /// `Policy.enforceAscii`.
    NotAscii(String),
    /// The `IllegalArgumentException` `parseSerializedCSP` throws for a comma.
    Comma,
    /// The `NumberFormatException` (an `IllegalArgumentException`) that
    /// `Integer.parseInt` throws for a port that does not fit an `int`.
    InvalidPort(String),
    /// The `StringIndexOutOfBoundsException` `Hash.parseHash` throws for a
    /// too-short `'sha...'` token. It is not an `IllegalArgumentException`, so
    /// in Java it escapes every caller as an internal error.
    HashOutOfBounds {
        begin: usize,
        end: usize,
        length: usize,
    },
}

impl fmt::Display for CspError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CspError::NotAscii(s) => write!(f, "string is not ascii: \"{s}\""),
            CspError::Comma => f.write_str(
                "Serialized CSPs cannot contain commas - you may have wanted parseSerializedCSPList",
            ),
            CspError::InvalidPort(s) => write!(f, "For input string: \"{s}\""),
            CspError::HashOutOfBounds { begin, end, length } => {
                write!(f, "begin {begin}, end {end}, length {length}")
            }
        }
    }
}

impl std::error::Error for CspError {}
