//! Jing's XML Schema datatype library (`com.thaiopensource.datatype.xsd`): the types
//! the HTML, SVG and MathML schemas use, with the `pattern`, bound, length and digits
//! facets.
//!
//! As in Jing, an invalid literal fails with a `DatatypeException` without a message.
//! A type or facet this port cannot build (an unsupported regex, an unknown type) is
//! `None`, and the caller falls back to accepting every string.

mod naming_tables;
mod regex;

use super::datatype::{Datatype, DatatypeException, normalize_whitespace};
use naming_tables::{NAME_ONLY, NAME_START};
use std::cmp::Ordering;
use std::sync::OnceLock;

fn in_table(table: &[(char, char)], c: char) -> bool {
    table.iter().any(|&(a, b)| a <= c && c <= b)
}

/// `Naming.isNameStartChar` (BMP only, as Jing works on UTF-16 units).
fn is_name_start(c: char) -> bool {
    in_table(NAME_START, c)
}

/// `Naming.isNameChar`.
fn is_name_char(c: char) -> bool {
    is_name_start(c) || in_table(NAME_ONLY, c)
}

/// XML 1.0 `Name` (`Naming.isName`); also used for v.Nu's `XmlName` datatype.
pub fn is_name(s: &str) -> bool {
    let mut chars = s.chars();
    chars.next().is_some_and(is_name_start) && chars.all(is_name_char)
}

/// Namespaces in XML `NCName` (`Naming.isNcname`).
pub fn is_ncname(s: &str) -> bool {
    !s.contains(':') && is_name(s)
}

fn is_nmtoken(s: &str) -> bool {
    !s.is_empty() && s.chars().all(is_name_char)
}

fn is_qname(s: &str) -> bool {
    match s.split_once(':') {
        Some((prefix, local)) => is_ncname(prefix) && is_ncname(local),
        None => is_ncname(s),
    }
}

/// The `language` pattern: `[a-zA-Z]{1,8}(-[a-zA-Z0-9]{1,8})*`.
fn is_language(s: &str) -> bool {
    let mut parts = s.split('-');
    let ok = |p: &str, first: bool| {
        (1..=8).contains(&p.len())
            && p.chars().all(|c| {
                if first {
                    c.is_ascii_alphabetic()
                } else {
                    c.is_ascii_alphanumeric()
                }
            })
    };
    parts.next().is_some_and(|p| ok(p, true)) && parts.all(|p| ok(p, false))
}

/// `com.thaiopensource.util.Uri.isValid`.
fn is_uri(s: &str) -> bool {
    let bytes = s.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'%'
            && !(bytes.get(i + 1).is_some_and(u8::is_ascii_hexdigit)
                && bytes.get(i + 2).is_some_and(u8::is_ascii_hexdigit))
        {
            return false;
        }
    }
    if s.matches('#').count() > 1 {
        return false;
    }
    let Some(colon) = s.find([':', '/', '?', '#']).filter(|&i| bytes[i] == b':') else {
        return true;
    };
    colon != 0
        && colon != s.len() - 1
        && bytes[0].is_ascii_alphabetic()
        && bytes[..colon]
            .iter()
            .all(|&b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
}

/// `Base64BinaryDatatype.byteCount`, `None` for an invalid literal.
fn base64_byte_count(s: &str) -> Option<usize> {
    let mut chars = 0usize;
    let mut padding = 0usize;
    let mut last_weight = 0u8;
    for c in s.chars() {
        let weight = match c {
            'A'..='Z' => c as u8 - b'A',
            'a'..='z' => c as u8 - b'a' + 26,
            '0'..='9' => c as u8 - b'0' + 52,
            '+' => 62,
            '/' => 63,
            ' ' | '\t' | '\n' | '\r' => continue,
            '=' => {
                padding += 1;
                if padding > 2 {
                    return None;
                }
                continue;
            }
            _ => return None,
        };
        if padding > 0 {
            return None;
        }
        last_weight = weight;
        chars += 1;
    }
    if !(chars + padding).is_multiple_of(4)
        || (padding == 1 && last_weight & 0x3 != 0)
        || (padding == 2 && last_weight & 0xF != 0)
    {
        return None;
    }
    Some((chars + padding) / 4 * 3 - padding)
}

/// `DecimalDatatype.lexicallyAllows`.
fn is_decimal(s: &str) -> bool {
    let digits = s.strip_prefix(['+', '-']).unwrap_or(s);
    let mut points = 0;
    !digits.is_empty()
        && digits != "."
        && digits.chars().all(|c| {
            if c == '.' {
                points += 1;
            }
            c.is_ascii_digit() || (c == '.' && points == 1)
        })
}

/// `DoubleDatatype.lexicallyAllows`.
fn is_double(s: &str) -> bool {
    if matches!(s, "INF" | "-INF" | "NaN") {
        return true;
    }
    let (mut sign, mut point, mut digit, mut e) = (false, false, false, false);
    for c in s.chars() {
        match c {
            '+' | '-' => {
                if digit || point || sign {
                    return false;
                }
                sign = true;
            }
            '0'..='9' => digit = true,
            'e' | 'E' => {
                if e || !digit {
                    return false;
                }
                (digit, e, sign, point) = (false, true, false, false);
            }
            '.' => {
                if point || e {
                    return false;
                }
                point = true;
            }
            _ => return false,
        }
    }
    digit
}

/// A `BigDecimal` without its scale: sign, integer digits without leading zeros and
/// fraction digits without trailing zeros.
#[derive(Debug, Clone, PartialEq)]
struct Decimal {
    negative: bool,
    int: String,
    frac: String,
    /// `BigDecimal.scale()` of the literal.
    scale: usize,
}

impl Decimal {
    fn parse(s: &str) -> Decimal {
        let negative = s.starts_with('-');
        let s = s.trim_start_matches(['+', '-']);
        let (int, frac) = s.split_once('.').unwrap_or((s, ""));
        let int = int.trim_start_matches('0').to_string();
        let scale = frac.len();
        let frac = frac.trim_end_matches('0').to_string();
        let zero = int.is_empty() && frac.is_empty();
        Decimal {
            negative: negative && !zero,
            int,
            frac,
            scale,
        }
    }

    fn cmp(&self, other: &Decimal) -> Ordering {
        let magnitude = || {
            self.int
                .len()
                .cmp(&other.int.len())
                .then_with(|| self.int.cmp(&other.int))
                .then_with(|| self.frac.cmp(&other.frac))
        };
        match (self.negative, other.negative) {
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
            (false, false) => magnitude(),
            (true, true) => magnitude().reverse(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Value {
    Decimal(Decimal),
    Double(f64),
    /// The whitespace-normalized literal, with its length for the length facets.
    Text(String, usize),
}

impl Value {
    /// `OrderRelation.isLessThan`, `None` when unordered (NaN).
    fn partial_cmp(&self, other: &Value) -> Option<Ordering> {
        match (self, other) {
            (Value::Decimal(a), Value::Decimal(b)) => Some(a.cmp(b)),
            (Value::Double(a), Value::Double(b)) => a.partial_cmp(b),
            _ => None,
        }
    }

    fn canonical(&self) -> String {
        match self {
            Value::Decimal(d) => {
                format!("{}{}.{}", if d.negative { "-" } else { "" }, d.int, d.frac)
            }
            // NaN equals NaN; 0 and -0 differ as in `Double.equals`.
            Value::Double(f) if f.is_nan() => "NaN".into(),
            Value::Double(f) => f.to_bits().to_string(),
            Value::Text(s, _) => s.clone(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Base {
    String,
    NormalizedString,
    Token,
    Name,
    NCName,
    QName,
    Nmtoken,
    Nmtokens,
    Language,
    AnyUri,
    Base64Binary,
    Boolean,
    Decimal,
    /// `IntegerRestrictDatatype`.
    Integer,
    Double,
    Float,
}

impl Base {
    fn from_name(name: &str) -> Option<(Base, Option<&'static str>, Option<&'static str>)> {
        const LONG: (&str, &str) = ("-9223372036854775808", "9223372036854775807");
        let int = |min, max| Some((Base::Integer, min, max));
        Some(match name {
            "string" => (Base::String, None, None),
            "normalizedString" => (Base::NormalizedString, None, None),
            "token" => (Base::Token, None, None),
            "Name" => (Base::Name, None, None),
            "NCName" | "ID" | "IDREF" | "ENTITY" => (Base::NCName, None, None),
            "QName" | "NOTATION" => (Base::QName, None, None),
            "NMTOKEN" => (Base::Nmtoken, None, None),
            "NMTOKENS" => (Base::Nmtokens, None, None),
            "language" => (Base::Language, None, None),
            "anyURI" => (Base::AnyUri, None, None),
            "base64Binary" => (Base::Base64Binary, None, None),
            "boolean" => (Base::Boolean, None, None),
            "decimal" => (Base::Decimal, None, None),
            "double" => (Base::Double, None, None),
            "float" => (Base::Float, None, None),
            "integer" => return int(None, None),
            "nonPositiveInteger" => return int(None, Some("0")),
            "negativeInteger" => return int(None, Some("-1")),
            "nonNegativeInteger" => return int(Some("0"), None),
            "positiveInteger" => return int(Some("1"), None),
            "long" => return int(Some(LONG.0), Some(LONG.1)),
            "int" => return int(Some("-2147483648"), Some("2147483647")),
            "short" => return int(Some("-32768"), Some("32767")),
            "byte" => return int(Some("-128"), Some("127")),
            "unsignedLong" => return int(Some("0"), Some("18446744073709551615")),
            "unsignedInt" => return int(Some("0"), Some("4294967295")),
            "unsignedShort" => return int(Some("0"), Some("65535")),
            "unsignedByte" => return int(Some("0"), Some("255")),
            _ => return None,
        })
    }

    fn normalize(self, s: &str) -> String {
        match self {
            Base::String => s.to_string(),
            Base::NormalizedString => s.replace(['\t', '\n', '\r'], " "),
            _ => normalize_whitespace(s),
        }
    }

    /// `lexicallyAllows` and `getValue` of the normalized literal.
    fn value(self, s: &str) -> Option<Value> {
        let text = |ok: bool, len: usize| ok.then(|| Value::Text(s.to_string(), len));
        let chars = s.chars().count();
        match self {
            Base::String | Base::NormalizedString | Base::Token => text(true, chars),
            Base::Name => text(is_name(s), chars),
            Base::NCName => text(is_ncname(s), chars),
            Base::QName => text(is_qname(s), chars),
            Base::Nmtoken => text(is_nmtoken(s), chars),
            Base::Nmtokens => {
                let tokens: Vec<&str> = s.split(' ').filter(|t| !t.is_empty()).collect();
                text(tokens.iter().all(|t| is_nmtoken(t)), tokens.len())
            }
            Base::Language => text(is_language(s), chars),
            Base::AnyUri => text(is_uri(s), chars),
            Base::Base64Binary => base64_byte_count(s).map(|n| Value::Text(s.to_string(), n)),
            Base::Boolean => matches!(s, "true" | "false" | "1" | "0")
                .then(|| Value::Text(matches!(s, "true" | "1").to_string(), 0)),
            Base::Decimal => is_decimal(s).then(|| Value::Decimal(Decimal::parse(s))),
            Base::Integer => {
                let d = (is_decimal(s) && !s.ends_with('.')).then(|| Decimal::parse(s))?;
                (d.scale == 0).then_some(Value::Decimal(d))
            }
            Base::Double | Base::Float => {
                if !is_double(s) {
                    return None;
                }
                let f: f64 = s.replace("INF", "inf").parse().ok()?;
                Some(Value::Double(if self == Base::Float {
                    f64::from(f as f32)
                } else {
                    f
                }))
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Bound {
    MinInclusive,
    MaxInclusive,
    MinExclusive,
    MaxExclusive,
}

/// A `pattern` facet. The regex is compiled on first use: compiling every pattern of
/// the schema took most of the time to set up a validator, and a document uses few.
struct PatternFacet {
    source: String,
    /// The translation is compact: the input goes through `regex::compact_input`.
    compact: bool,
    regex: OnceLock<Option<::regex::Regex>>,
}

impl PatternFacet {
    /// `None` when the regex does not compile.
    fn regex(&self) -> Option<&::regex::Regex> {
        self.regex
            .get_or_init(|| ::regex::Regex::new(&self.source).ok())
            .as_ref()
    }

    /// `None` when the regex does not compile.
    fn is_match(&self, s: &str) -> Option<bool> {
        let re = self.regex()?;
        Some(if self.compact {
            re.is_match(&regex::compact_input(s))
        } else {
            re.is_match(s)
        })
    }
}

enum Facet {
    Pattern(PatternFacet),
    Bound(Bound, Value),
    Length(usize),
    MinLength(usize),
    MaxLength(usize),
    FractionDigits(usize),
    TotalDigits(usize),
}

pub(crate) struct XsdDatatype {
    base: Base,
    facets: Vec<Facet>,
    /// How many of `facets` come with the type itself rather than from the params.
    type_facets: usize,
}

impl XsdDatatype {
    /// The type `name` restricted by `params`, as `DatatypeBuilderImpl` builds it.
    pub(crate) fn new(name: &str, params: &[(String, String)]) -> Option<XsdDatatype> {
        let (base, min, max) = Base::from_name(name)?;
        let mut dt = XsdDatatype {
            base,
            facets: Vec::new(),
            type_facets: 0,
        };
        let bound = |kind, literal: &str| {
            let value = base.value(&base.normalize(literal))?;
            Some(Facet::Bound(kind, value))
        };
        if let Some(min) = min {
            dt.facets.push(bound(Bound::MinInclusive, min)?);
        }
        if let Some(max) = max {
            dt.facets.push(bound(Bound::MaxInclusive, max)?);
        }
        if base == Base::Nmtokens {
            dt.facets.push(Facet::MinLength(1));
        }
        dt.type_facets = dt.facets.len();
        for (param, literal) in params {
            let number = || literal.trim().parse::<usize>().ok();
            let facet = match param.as_str() {
                "pattern" => {
                    let (source, compact) = regex::translate(literal)?;
                    Facet::Pattern(PatternFacet {
                        source,
                        compact,
                        regex: OnceLock::new(),
                    })
                }
                "minInclusive" => bound(Bound::MinInclusive, literal)?,
                "maxInclusive" => bound(Bound::MaxInclusive, literal)?,
                "minExclusive" => bound(Bound::MinExclusive, literal)?,
                "maxExclusive" => bound(Bound::MaxExclusive, literal)?,
                "length" => Facet::Length(number()?),
                "minLength" => Facet::MinLength(number()?),
                "maxLength" => Facet::MaxLength(number()?),
                "fractionDigits" => Facet::FractionDigits(number()?),
                "totalDigits" => Facet::TotalDigits(number()?),
                _ => return None,
            };
            dt.facets.push(facet);
        }
        Some(dt)
    }

    /// The facets in force: a pattern that does not compile drops the params, as
    /// `BuiltinDatatypeLibraryFactory` does with a facet it cannot build.
    fn facets(&self) -> &[Facet] {
        let compiles = self.facets.iter().all(|f| match f {
            Facet::Pattern(p) => p.regex().is_some(),
            _ => true,
        });
        if compiles {
            &self.facets
        } else {
            &self.facets[..self.type_facets]
        }
    }

    fn value(&self, s: &str) -> Option<Value> {
        let s = self.base.normalize(s);
        let facets = self.facets();
        let lexical = facets.iter().all(|f| match f {
            Facet::Pattern(p) => p.is_match(&s) == Some(true),
            _ => true,
        });
        let value = self.base.value(&s).filter(|_| lexical)?;
        let allowed = facets.iter().all(|f| match (f, &value) {
            (Facet::Bound(kind, limit), _) => {
                let ord = limit.partial_cmp(&value);
                match kind {
                    Bound::MinInclusive => matches!(ord, Some(Ordering::Less | Ordering::Equal)),
                    Bound::MaxInclusive => {
                        matches!(ord, Some(Ordering::Greater | Ordering::Equal))
                    }
                    Bound::MinExclusive => ord == Some(Ordering::Less),
                    Bound::MaxExclusive => ord == Some(Ordering::Greater),
                }
            }
            (Facet::Length(n), Value::Text(_, len)) => len == n,
            (Facet::MinLength(n), Value::Text(_, len)) => len >= n,
            (Facet::MaxLength(n), Value::Text(_, len)) => len <= n,
            (Facet::FractionDigits(n), Value::Decimal(d)) => d.frac.len() <= *n,
            (Facet::TotalDigits(n), Value::Decimal(d)) => (d.int.len() + d.frac.len()).max(1) <= *n,
            _ => true,
        });
        allowed.then_some(value)
    }
}

impl Datatype for XsdDatatype {
    fn check_valid(&self, s: &str) -> Result<(), DatatypeException> {
        match self.value(s) {
            Some(_) => Ok(()),
            None => Err(DatatypeException::default()),
        }
    }

    fn create_value(&self, s: &str) -> Option<String> {
        self.value(s).map(|v| v.canonical())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid(name: &str, params: &[(&str, &str)], s: &str) -> bool {
        let params: Vec<(String, String)> = params
            .iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect();
        XsdDatatype::new(name, &params)
            .expect(name)
            .check_valid(s)
            .is_ok()
    }

    #[test]
    fn numbers() {
        assert!(valid("decimal", &[], " -.5 "));
        assert!(valid("decimal", &[], "5."));
        assert!(!valid("decimal", &[], "."));
        assert!(!valid("decimal", &[], "1e3"));
        assert!(valid("integer", &[], "+0012"));
        assert!(!valid("integer", &[], "1.0"));
        assert!(!valid("integer", &[], "1."));
        assert!(valid("nonNegativeInteger", &[], "-0"));
        assert!(!valid("nonNegativeInteger", &[], "-1"));
        assert!(!valid("positiveInteger", &[], "0"));
        assert!(valid("unsignedLong", &[], "18446744073709551615"));
        assert!(!valid("unsignedLong", &[], "18446744073709551616"));
        let percent = [("minInclusive", "0"), ("maxInclusive", "100")];
        assert!(valid("double", &percent, "100"));
        assert!(valid("double", &percent, "1.5e1"));
        assert!(!valid("double", &percent, "100.5"));
        assert!(!valid("double", &percent, "NaN"));
        assert!(!valid("double", &[], "1e"));
        assert!(valid("double", &[], "-INF"));
    }

    #[test]
    fn strings() {
        assert!(valid("NCName", &[], " a-b "));
        assert!(!valid("NCName", &[], "a:b"));
        assert!(valid("NMTOKENS", &[], " a  b "));
        assert!(!valid("NMTOKENS", &[], "  "));
        assert!(valid("language", &[], "en-US"));
        assert!(!valid("language", &[], "toolongtag"));
        assert!(valid("anyURI", &[], "http://a/%20#x"));
        assert!(!valid("anyURI", &[], "a%2"));
        assert!(!valid("anyURI", &[], "1a:b"));
        assert!(!valid("anyURI", &[], "a#b#c"));
        assert!(valid("base64Binary", &[], "iVBO Rw0K Gg=="));
        assert!(!valid("base64Binary", &[], "iVB"));
        assert!(!valid("base64Binary", &[], "iVBORw0KGh=="));
        let ws = [("pattern", "[ \n-\r]*")];
        assert!(valid("string", &ws, " \n "));
        assert!(!valid("string", &ws, "x"));
        let prefix = [("pattern", "[\\i-[:]][\\c-[:]]*"), ("minLength", "2")];
        assert!(valid("string", &prefix, "ab"));
        assert!(!valid("string", &prefix, "a"));
        assert!(valid("token", &[("pattern", "[0-9]+\\*")], " 3* "));
    }

    #[test]
    fn values() {
        let dt = XsdDatatype::new("decimal", &[]).unwrap();
        assert_eq!(dt.create_value("1.50"), dt.create_value("+01.5"));
        assert_eq!(dt.create_value("-0"), dt.create_value("0.0"));
        let dt = XsdDatatype::new("double", &[]).unwrap();
        assert_eq!(dt.create_value("NaN"), dt.create_value("NaN"));
        assert_ne!(dt.create_value("0"), dt.create_value("-0"));
    }
}
