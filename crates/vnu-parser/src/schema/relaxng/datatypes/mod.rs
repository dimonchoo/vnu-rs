//! The datatype libraries of the HTML schema, as v.Nu's
//! `Html5DatatypeLibraryFactory` provides them: a port of `nu.validator.datatype`.
//!
//! Every datatype is an [`Html5Datatype`] (`AbstractDatatype`): a name and a
//! `checkValid` that fails with an `Html5DatatypeException`, built by [`bad`] or
//! [`bad_literal`] ("Bad <name>: <message>", with the message as segments).
//! `createValue` returns the literal unless the type says otherwise.
//! Only the types the schema uses are ported; any other local name accepts every
//! string.

mod autocomplete;
mod charset_data;
pub(crate) mod csp;
mod datetime;
mod image_candidates;
mod language;
pub mod media_query;
pub mod mime;
mod misc;
mod numbers;
mod rel_value;
mod simple;
mod source_size_list;
mod svg_path_data;
mod url;
mod xml_name;

pub use autocomplete::AutocompleteDetails;
pub use image_candidates::{check_image_candidate_strings, check_image_candidate_strings_width};
use vnu_core::VNuMessage;
use vnu_relaxng::{
    AnyStringDatatype, BuiltinDatatypeLibraryFactory, Datatype, DatatypeException,
    DatatypeLibraryFactory, DatatypeRef,
};

pub const HTML5_DATATYPES: &str = "http://whattf.org/datatype-draft";

/// `nu.validator.datatype.AbstractDatatype`.
pub(crate) trait Html5Datatype: Send + Sync {
    /// `getName()`, used in "Bad <name>: …".
    fn name(&self) -> &'static str;

    /// `checkValid(CharSequence)`.
    fn check(&self, s: &str) -> Result<(), DatatypeException>;

    /// `createValue`: the literal itself.
    fn value(&self, s: &str) -> String {
        s.to_string()
    }
}

struct Html5<T>(T);

impl<T: Html5Datatype> Datatype for Html5<T> {
    fn check_valid(&self, s: &str) -> Result<(), DatatypeException> {
        self.0.check(s)
    }

    fn create_value(&self, s: &str) -> Option<String> {
        Some(self.0.value(s))
    }
}

/// `newDatatypeException(message)`.
pub(crate) fn bad(name: &str, message: impl Into<String>) -> DatatypeException {
    let message = message.into();
    DatatypeException {
        message: Some(format!("Bad {name}: {message}")),
        segments: vec![message],
        warning: false,
    }
}

/// `newDatatypeException(head, literal, tail)`.
pub(crate) fn bad_literal(
    name: &str,
    head: &str,
    literal: impl Into<String>,
    tail: &str,
) -> DatatypeException {
    let literal = literal.into();
    DatatypeException {
        message: Some(format!("Bad {name}: {head}“{literal}”{tail}")),
        segments: vec![head.to_string(), literal, tail.to_string()],
        warning: false,
    }
}

/// The `warning` variants of `newDatatypeException`.
pub(crate) fn warning(mut e: DatatypeException) -> DatatypeException {
    e.warning = true;
    e
}

/// The order in which a `java.util.HashMap<String, _>` (or `HashSet<String>`) with
/// `capacity` buckets, filled with `keys` in insertion order (all distinct),
/// iterates: by bucket, then by insertion within a bucket. The table doubles past a
/// 0.75 load factor.
pub(crate) fn java_hash_order<'a>(
    keys: impl Iterator<Item = &'a str>,
    mut capacity: usize,
) -> Vec<usize> {
    let hashes: Vec<u32> = keys
        .map(|k| {
            let h = k
                .encode_utf16()
                .fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(i32::from(c)))
                as u32;
            h ^ (h >> 16)
        })
        .collect();
    while hashes.len() * 4 > capacity * 3 {
        capacity *= 2;
    }
    let mut order: Vec<usize> = (0..hashes.len()).collect();
    order.sort_by_key(|&i| hashes[i] as usize & (capacity - 1));
    order
}

/// True when `label` (lowercase) is a WHATWG encoding label (`CharsetData`).
pub fn is_encoding_label(label: &str) -> bool {
    charset_data::LABELS
        .binary_search_by(|(l, _)| (*l).cmp(label))
        .is_ok()
}

/// `AbstractDatatype.isWhitespace`.
pub(crate) fn is_whitespace(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\u{c}' | '\n' | '\r')
}

/// `TextContentChecker.errBadTextContent` for the text of a `time` element without
/// `datetime`, located at its end tag.
pub fn text_content_datatype_error(
    element: &str,
    text: &str,
    line: usize,
    col: usize,
) -> Option<VNuMessage> {
    let e = datetime::TIME_DATETIME_TYPE.check(text).err()?;
    let message = e.message.unwrap_or_default();
    // `e.getMessage().split(": ")[1]`
    let detail = message.split(": ").nth(1).unwrap_or("");
    Some(if e.warning {
        VNuMessage::warning(
            format!("Double-check the text content of element “{element}”: {detail}"),
            line,
            col,
        )
    } else {
        VNuMessage::error(
            format!(
                "The text content of element “{element}” was not in the required format: {detail}"
            ),
            line,
            col,
        )
    })
}

pub struct Html5DatatypeLibraryFactory;

impl DatatypeLibraryFactory for Html5DatatypeLibraryFactory {
    fn create_datatype(&self, dt: &DatatypeRef) -> Box<dyn Datatype> {
        if dt.library != HTML5_DATATYPES {
            return BuiltinDatatypeLibraryFactory.create_datatype(dt);
        }
        use datetime::*;
        use numbers::*;
        use simple::*;
        match dt.name.as_str() {
            "ID" => Box::new(Html5(Id("id"))),
            "IDREF" => Box::new(Html5(Id("id reference"))),
            "IDREFS" => Box::new(Html5(Idrefs)),
            "string" => Box::new(Html5(AsciiCaseInsensitiveString)),
            "non-empty-string" => Box::new(Html5(NonEmptyString)),
            "string-without-line-breaks" => Box::new(Html5(StringWithoutLineBreaks)),
            "hash-name" => Box::new(Html5(HashName)),
            "browsing-context" => Box::new(Html5(BrowsingContext)),
            "browsing-context-or-keyword" => Box::new(Html5(BrowsingContextOrKeyword)),
            "zero" => Box::new(Html5(Zero)),
            "simple-color" => Box::new(Html5(SimpleColor)),
            "color" => Box::new(Html5(AnyValue("color"))),
            "email-address" => Box::new(Html5(AnyValue("email address"))),
            "email-address-list" => Box::new(Html5(AnyValue("email address list"))),
            "keylabellist" => Box::new(Html5(KeyLabelList)),
            "integer" => Box::new(Html5(Int)),
            "integer-non-negative" => Box::new(Html5(IntNonNegative)),
            "integer-positive" => Box::new(Html5(IntPositive)),
            "float" => Box::new(Html5(FloatingPointExponent)),
            "float-non-negative" => Box::new(Html5(FloatingPointExponentNonNegative)),
            "float-positive" => Box::new(Html5(FloatingPointExponentPositive)),
            "circle" => Box::new(Html5(Circle)),
            "rectangle" => Box::new(Html5(Rectangle)),
            "polyline" => Box::new(Html5(Polyline)),
            "date" => Box::new(Html5(DATE_TYPE)),
            "datetime-tz" => Box::new(Html5(DATETIME_TZ_TYPE)),
            "datetime-local" => Box::new(Html5(DATETIME_LOCAL_TYPE)),
            "time-datetime" => Box::new(Html5(TIME_DATETIME_TYPE)),
            "time" => Box::new(Html5(Time)),
            "month" => Box::new(Html5(Month)),
            "week" => Box::new(Html5(Week)),
            "language" => Box::new(Html5(language::Language)),
            "charset" => Box::new(Html5(misc::Charset)),
            "meta-charset" => Box::new(Html5(misc::MetaCharset)),
            "sandbox-allow-list" => Box::new(Html5(misc::SandboxAllowList)),
            "integrity-metadata" => Box::new(Html5(misc::IntegrityMetadata)),
            "custom-element-name" => Box::new(Html5(misc::CustomElementName)),
            "content-security-policy" => Box::new(Html5(csp::ContentSecurityPolicy)),
            "rel-value" => Box::new(Html5(rel_value::RelValue)),
            "iri-ref" => Box::new(Html5(url::IriRef)),
            "iri" => Box::new(Html5(url::Iri)),
            "iri-ref-http-or-https" => Box::new(Html5(url::IriRefHttpOrHttps)),
            "microdata-property" => Box::new(Html5(url::MicrodataProperty)),
            "refresh" => Box::new(Html5(url::Refresh)),
            "mime-type" => Box::new(Html5(mime::MimeType)),
            "script-type" => Box::new(Html5(mime::ScriptType)),
            "mime-type-list" => Box::new(Html5(mime::MimeTypeList)),
            "xml-name" => Box::new(Html5(xml_name::XmlName)),
            "source-size-list" => Box::new(Html5(source_size_list::SourceSizeList)),
            "svg-pathdata" => Box::new(Html5(svg_path_data::SvgPathData)),
            _ => Box::new(AnyStringDatatype),
        }
    }
}
