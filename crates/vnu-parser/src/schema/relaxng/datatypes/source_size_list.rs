//! `SourceSizeList`: the `sizes` attribute of `img`, `source` and `link`
//! (`imagesizes`).

use super::media_query::media_query_list_error;
use super::numbers::CssNumberToken;
use super::{Html5Datatype, bad, is_whitespace};
use vnu_relaxng::DatatypeException;

const NAME: &str = "source size list";

/// `CLIP_LIMIT`, in UTF-16 code units.
const CLIP_LIMIT: usize = 25;

/// `LENGTH_UNITS`, in insertion order.
const LENGTH_UNITS: &[&str] = &[
    // font-relative lengths
    "em", "ex", "ch", "rem", "cap", "ic", // viewport-percentage lengths
    "vw", "svw", "lvw", "dvw", "vh", "svh", "lvh", "dvh", "vi", "svi", "lvi", "dvi", "vb", "svb",
    "lvb", "dvb", "vmin", "svmin", "lvmin", "dvmin", "vmax", "svmax", "lvmax", "dvmax",
    // absolute lengths
    "cm", "mm", "q", "in", "pc", "pt", "px",
];

/// `FUNCTION_NAMES`, in insertion order.
const FUNCTION_NAMES: &[&str] = &[
    "calc", "min", "max", "clamp", "sin", "cos", "tan", "asin", "acos", "atan", "atan2", "pow",
    "sqrt", "hypot", "log", "exp", "abs", "sign",
];

#[derive(Clone, Copy, PartialEq)]
enum State {
    InSize,
    AfterSlash,
    InComment,
    InCommentAfterAsterisk,
}

pub struct SourceSizeList;

impl Html5Datatype for SourceSizeList {
    fn name(&self) -> &'static str {
        NAME
    }

    fn check(&self, literal: &str) -> Result<(), DatatypeException> {
        if literal.is_empty() {
            return Err(err("Must not be empty."));
        }
        let remaining = match consume_auto_keyword(literal) {
            Some(rest) => rest,
            None => return Ok(()),
        };
        let mut offset = 0;
        let mut is_first = true;
        let mut extract = String::new();
        let mut paren_depth = 0i32;
        for (i, c) in remaining.char_indices() {
            extract.push(c);
            if c == '(' {
                paren_depth += 1;
            } else if c == ')' {
                paren_depth -= 1;
            } else if c == ',' && paren_depth == 0 {
                check_chunk(&remaining[offset..i], &extract, is_first, false)?;
                is_first = false;
                offset = i + 1;
            }
        }
        check_chunk(&remaining[offset..], &extract, is_first, true)
    }
}

/// One source size of the main loop: the comment checks, then `checkSize`.
fn check_chunk(
    chunk: &str,
    extract: &str,
    is_first: bool,
    is_last: bool,
) -> Result<(), DatatypeException> {
    check_for_invalid_comments(chunk, extract)?;
    let unparsed = remove_comments(chunk, extract)?;
    check_size(&unparsed, extract, is_first, is_last)
}

/// `checkAndConsumeAutoKeyword`: `None` for a lone "auto", the text after
/// "auto," or else the whole literal.
fn consume_auto_keyword(literal: &str) -> Option<&str> {
    let trimmed = literal.trim_start_matches(is_whitespace);
    let starts_with_auto = trimmed
        .get(..4)
        .map_or(false, |head| head.eq_ignore_ascii_case("auto"));
    if starts_with_auto {
        let after = trimmed[4..].trim_start_matches(is_whitespace);
        if after.is_empty() {
            return None;
        }
        if let Some(rest) = after.strip_prefix(',') {
            return Some(rest);
        }
    }
    Some(literal)
}

fn check_size(
    unparsed: &str,
    extract: &str,
    is_first: bool,
    is_last: bool,
) -> Result<(), DatatypeException> {
    let unparsed = unparsed.trim_matches(is_whitespace);
    if unparsed.is_empty() {
        return Err(err_empty(is_first, is_last, extract));
    }
    if unparsed.ends_with(')') {
        return check_function(unparsed, extract, is_last);
    }
    let size_value_start = last_space_index(unparsed);
    let size = &unparsed[size_value_start..];
    if java_parse_float(size) == Some(0.0) {
        return Ok(());
    }
    let units = get_units(size);
    let num = &size[..size.len() - units.len()];
    if let Err(e) = CssNumberToken.check(num) {
        return Err(err_from_other_datatype(
            &e.message.unwrap_or_default(),
            extract,
        ));
    }
    if java_parse_float(num).map_or(false, |n| n < 0.0) {
        return Err(err(format!(
            "Expected positive size value but found {} at {}.",
            code(size),
            clip(extract)
        )));
    }
    if !LENGTH_UNITS.contains(&units) {
        return Err(err_not_units(units, extract));
    }
    let condition = unparsed[..size_value_start].trim_end_matches(is_whitespace);
    if condition.is_empty() {
        if !is_last {
            return Err(err_no_media_condition(condition, extract));
        }
        return Ok(());
    }
    // `MediaCondition`: `MediaQuery` checking "@media all and <condition> {}".
    match media_query_list_error(&format!("all and {condition}")) {
        Some(message) => Err(err_from_other_datatype(
            &format!("Bad media condition: {message}"),
            extract,
        )),
        None => Ok(()),
    }
}

fn check_function(sb: &str, extract: &str, is_last: bool) -> Result<(), DatatypeException> {
    let bytes = sb.as_bytes();
    let mut first_paren = sb.len() - 1;
    let mut unmatched = 1;
    while unmatched > 0 {
        if first_paren == 0 {
            return Err(err(format!("Mismatched parentheses in {}.", clip(extract))));
        }
        first_paren -= 1;
        match bytes[first_paren] {
            b'(' => unmatched -= 1,
            b')' => unmatched += 1,
            _ => {}
        }
    }
    let head = &sb[..first_paren];
    // `extractFunctionNameFromTail`
    let name_start = head
        .char_indices()
        .rev()
        .find(|&(_, c)| is_whitespace(c) || c == ')')
        .map_or(0, |(i, c)| i + c.len_utf8());
    let function_name = &head[name_start..];
    if function_name.is_empty() {
        return Err(err_not_function_name("", extract));
    }
    if !is_last && name_start == 0 {
        return Err(err_no_media_condition(sb, extract));
    }
    if name_start != 0 && !head[..name_start].ends_with(is_whitespace) {
        return Err(err(format!(
            "There must be a whitespace between media query and a function at {}.",
            clip(extract)
        )));
    }
    if !FUNCTION_NAMES.contains(&function_name.to_ascii_lowercase().as_str()) {
        return Err(err_not_function_name(function_name, extract));
    }
    Ok(())
}

fn check_for_invalid_comments(chunk: &str, extract: &str) -> Result<(), DatatypeException> {
    for sign in ["+/", "-/"] {
        if chunk.contains(sign) {
            return Err(err(format!(
                "Expected number but found {} at {}.",
                code(sign),
                clip(extract)
            )));
        }
    }
    for units in LENGTH_UNITS {
        let slashed = format!("/{units}");
        if chunk.contains(&slashed) {
            return Err(err_not_units(&slashed, extract));
        }
    }
    Ok(())
}

/// `removeComments`. As in Java, a character after a slash leaves the state
/// at `AFTER_SLASH`, and an unclosed comment is reported with the text as it
/// was before the comments were taken out.
fn remove_comments(sb: &str, extract: &str) -> Result<String, DatatypeException> {
    if !sb.contains("/*") {
        return Ok(sb.to_string());
    }
    let mut sb2 = String::new();
    let mut state = State::InSize;
    for c in sb.chars() {
        state = match state {
            State::InSize => {
                sb2.push(c);
                if c == '/' {
                    State::AfterSlash
                } else {
                    State::InSize
                }
            }
            State::AfterSlash if c == '*' => {
                sb2.pop();
                State::InComment
            }
            State::AfterSlash => {
                sb2.push(c);
                State::AfterSlash
            }
            State::InComment if c == '*' => State::InCommentAfterAsterisk,
            State::InComment => State::InComment,
            State::InCommentAfterAsterisk if c == '/' => State::InSize,
            State::InCommentAfterAsterisk => State::InCommentAfterAsterisk,
        };
    }
    if matches!(state, State::InComment | State::InCommentAfterAsterisk) {
        return Err(err(format!(
            "Unclosed comment in {} at {}.",
            code(sb.trim_matches(is_whitespace)),
            clip(extract)
        )));
    }
    Ok(sb2)
}

/// `lastSpaceIndex`: the index after the last whitespace, else 0.
fn last_space_index(sb: &str) -> usize {
    sb.rfind(is_whitespace).map_or(0, |i| i + 1)
}

/// `getUnits`: the text after the last ASCII digit, or "" without one.
fn get_units(val: &str) -> &str {
    val.rfind(|c: char| c.is_ascii_digit())
        .map_or("", |i| &val[i + 1..])
}

/// Java `Float.parseFloat`, `None` where it throws `NumberFormatException`.
fn java_parse_float(s: &str) -> Option<f32> {
    let s = s.trim_matches(|c: char| c <= ' ');
    let (negative, body) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let magnitude = match body {
        "NaN" => f32::NAN,
        "Infinity" => f32::INFINITY,
        _ => {
            let body = body.strip_suffix(['f', 'F', 'd', 'D']).unwrap_or(body);
            if body.starts_with("0x") || body.starts_with("0X") {
                parse_hex_float(&body[2..])?
            } else {
                parse_decimal_float(body)?
            }
        }
    };
    Some(if negative { -magnitude } else { magnitude })
}

/// The decimal form of `FloatingDecimal.readJavaFormatString`: digits with an
/// optional point, at least one digit, then an optional exponent.
fn parse_decimal_float(body: &str) -> Option<f32> {
    let (mantissa, exponent) = match body.find(['e', 'E']) {
        Some(i) => (&body[..i], Some(&body[i + 1..])),
        None => (body, None),
    };
    let mut parts = mantissa.splitn(2, '.');
    let int_part = parts.next().unwrap_or("");
    let frac_part = parts.next().unwrap_or("");
    let digits_only = |p: &str| p.bytes().all(|b| b.is_ascii_digit());
    if !digits_only(int_part)
        || !digits_only(frac_part)
        || (int_part.is_empty() && frac_part.is_empty())
    {
        return None;
    }
    if let Some(exp) = exponent {
        let exp_digits = exp.strip_prefix(['+', '-']).unwrap_or(exp);
        if exp_digits.is_empty() || !digits_only(exp_digits) {
            return None;
        }
    }
    body.parse::<f32>().ok()
}

/// The hexadecimal form: hex digits with an optional point and a binary
/// exponent, which is required.
fn parse_hex_float(body: &str) -> Option<f32> {
    let p = body.find(['p', 'P'])?;
    let (mantissa, exp) = (&body[..p], &body[p + 1..]);
    let exp_digits = exp.strip_prefix(['+', '-']).unwrap_or(exp);
    if exp_digits.is_empty() || !exp_digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mut parts = mantissa.splitn(2, '.');
    let int_part = parts.next().unwrap_or("");
    let frac_part = parts.next().unwrap_or("");
    let hex_only = |p: &str| p.bytes().all(|b| b.is_ascii_hexdigit());
    if !hex_only(int_part) || !hex_only(frac_part) || (int_part.is_empty() && frac_part.is_empty())
    {
        return None;
    }
    if mantissa.bytes().all(|b| b == b'0' || b == b'.') {
        return Some(0.0);
    }
    let digits = format!("{int_part}{frac_part}");
    let value = digits.bytes().fold(0f64, |acc, b| {
        acc * 16.0 + f64::from(char::from(b).to_digit(16).unwrap_or(0))
    });
    let exponent: i32 = exp_digits.parse().unwrap_or(i32::MAX);
    let exponent = if exp.starts_with('-') {
        -exponent
    } else {
        exponent
    };
    let shift = exponent.saturating_sub(4 * frac_part.len() as i32);
    Some((value * 2f64.powi(shift)) as f32)
}

/// `err`: a `DatatypeException` of this type.
fn err(message: impl Into<String>) -> DatatypeException {
    bad(NAME, message)
}

/// `errFromOtherDatatype`: the other message without its full stop, then
/// where it was found.
fn err_from_other_datatype(message: &str, extract: &str) -> DatatypeException {
    let mut head = message.to_string();
    head.pop();
    err(format!("{head} at {}.", clip(extract)))
}

fn err_empty(is_first: bool, is_last: bool, extract: &str) -> DatatypeException {
    match (is_first, is_last) {
        (true, true) => err("Must contain one or more source sizes."),
        (true, false) => err("Starts with empty source size."),
        _ => err(format!("Empty source size at {}.", clip(extract))),
    }
}

fn err_no_media_condition(source_size: &str, extract: &str) -> DatatypeException {
    err(format!(
        "Expected media condition before {} at {}.",
        code(source_size),
        clip(extract)
    ))
}

fn err_not_units(units: &str, extract: &str) -> DatatypeException {
    let found = if units.is_empty() {
        "no units".to_string()
    } else {
        code(units)
    };
    err(format!(
        "Expected units (one of {}) but found {found} at {}.",
        quoted_list(LENGTH_UNITS),
        clip(extract)
    ))
}

fn err_not_function_name(name: &str, extract: &str) -> DatatypeException {
    let found = if name.is_empty() {
        "no name".to_string()
    } else {
        code(name)
    };
    err(format!(
        "Expected function (one of {}) but found {found} at {}.",
        quoted_list(FUNCTION_NAMES),
        clip(extract)
    ))
}

/// `VALID_UNITS` / `VALID_FUNCTION_NAMES`: “a”, “b”, …
fn quoted_list(items: &[&str]) -> String {
    items.iter().map(|i| code(i)).collect::<Vec<_>>().join(", ")
}

/// `clip`: the last `CLIP_LIMIT` UTF-16 code units after an ellipsis.
fn clip(extract: &str) -> String {
    let units: Vec<u16> = extract.encode_utf16().collect();
    if units.len() > CLIP_LIMIT {
        code(&format!(
            "\u{2026}{}",
            String::from_utf16_lossy(&units[units.len() - CLIP_LIMIT..])
        ))
    } else {
        code(extract)
    }
}

fn code(s: &str) -> String {
    format!("“{s}”")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(v: &str) -> Option<String> {
        SourceSizeList.check(v).err().and_then(|e| e.message)
    }

    #[test]
    fn valid_lists() {
        for v in [
            "100vw",
            "auto",
            " AUTO , 50vw",
            "(max-width: 600px) 100vw, 50vw",
            "0",
            "calc(100vw - 2em)",
            "(min-width: 40em) calc(50vw - 1em), 100vw",
        ] {
            assert_eq!(message(v), None, "{v}");
        }
    }

    #[test]
    fn java_messages() {
        assert_eq!(
            message("(max-width: 671px)320px, 100vw").as_deref(),
            Some(
                "Bad source size list: Bad CSS number token: Expected a decimal point, “e”, \
                 “E” or a digit but saw “p” instead at “(max-width: 671px)320px,”."
            )
        );
        assert_eq!(
            message("100px, 50vw").as_deref(),
            Some("Bad source size list: Expected media condition before “” at “100px,”.")
        );
        assert_eq!(
            message("-1px").as_deref(),
            Some("Bad source size list: Expected positive size value but found “-1px” at “-1px”.")
        );
        assert_eq!(
            message("").as_deref(),
            Some("Bad source size list: Must not be empty.")
        );
    }

    #[test]
    fn parse_float_like_java() {
        assert_eq!(java_parse_float("0"), Some(0.0));
        assert_eq!(java_parse_float("-0.0e5f"), Some(-0.0));
        assert_eq!(java_parse_float("1e-50"), Some(0.0));
        assert_eq!(java_parse_float("0x0p0"), Some(0.0));
        assert_eq!(java_parse_float("1."), Some(1.0));
        assert_eq!(java_parse_float("0px"), None);
        assert_eq!(java_parse_float("inf"), None);
        assert_eq!(java_parse_float("."), None);
    }
}
