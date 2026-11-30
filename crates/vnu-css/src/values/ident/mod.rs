//! Identifier and string-like values: idents, `#hash`, `--dashed`, strings,
//! `U+` ranges and `url()`, plus the escape helpers they share.

pub mod string_utils;

mod css_dashed_ident;
mod css_hash_ident;
mod css_ident;
mod css_string;
mod css_unicode_range;
mod css_url;

pub use css_dashed_ident::CssDashedIdent;
pub use css_hash_ident::CssHashIdent;
pub use css_ident::CssIdent;
pub use css_string::CssString;
pub use css_unicode_range::CssUnicodeRange;
pub use css_url::CssURL;
