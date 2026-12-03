//! Port of the W3C CSS Validator (`org.w3c.css`) as the Nu HTML Checker uses it:
//! profile `css3svg`, medium `all`, errors only.

pub mod atrules;
pub mod lexer;
pub mod parser;
pub mod properties;
pub mod selectors;
pub mod util;
pub mod values;

pub use parser::{CssError, check_media_query, check_style_attribute, check_style_sheet};
