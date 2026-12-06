//! An XML 1.0 (Fifth Edition) and Namespaces in XML 1.0 parser, written from the
//! specifications, that reports the well-formedness diagnostics of the Java validator's
//! XML parser: the same messages, severities and positions.

mod encoding;
pub mod events;
mod messages;
pub mod names;
mod namespaces;
mod parser;

pub use parser::parse;
