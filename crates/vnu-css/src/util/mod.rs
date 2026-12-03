//! `org.w3c.css.util`: the application context and the exceptions that carry
//! validation errors.

pub mod messages;

use std::collections::HashMap;

use crate::values::CssExpression;

/// `ApplContext` as v.Nu configures it: language `en`, profile `css3svg`,
/// medium `all`, vendor extensions and CSS hacks are warnings, warnings off.
#[derive(Debug, Default)]
pub struct ApplContext {
    /// `getFakeURL`: `file://localhost/StyleElement` or `.../StyleAttribute`.
    pub fake_url: String,
    /// `getStyleSheet().customProperties`: the value of each custom property
    /// declared so far, by its lowercased name; the latest declaration wins.
    pub custom_properties: HashMap<String, CssExpression>,
}

/// `InvalidParamException`: a property or value is invalid. `message` is the
/// formatted text of `error.<error_type>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvalidParam {
    pub error_type: String,
    pub message: String,
}

impl InvalidParam {
    /// `new InvalidParamException(error, args..., ac)`. A `None` argument
    /// prints as Java's `null`.
    pub fn new(error_type: &str, args: &[&str]) -> InvalidParam {
        InvalidParam {
            error_type: error_type.to_string(),
            message: process_error(error_type, args),
        }
    }

    /// A Java runtime exception (`class` is its full name, e.g.
    /// `java.lang.NullPointerException`) thrown where the caller expects an
    /// `InvalidParamException`: `catch (InvalidParamException)` lets it pass.
    pub fn runtime(class: &str, message: impl Into<String>) -> InvalidParam {
        debug_assert!(class.starts_with(JAVA_PREFIX), "not a Java class: {class}");
        InvalidParam {
            error_type: class.to_string(),
            message: message.into(),
        }
    }

    /// Whether this is a Java runtime exception (see [`InvalidParam::runtime`])
    /// rather than an `InvalidParamException`.
    pub fn is_java_runtime(&self) -> bool {
        self.error_type.starts_with(JAVA_PREFIX)
    }
}

/// Package prefix of the runtime exception class names.
const JAVA_PREFIX: &str = "java.";

/// Java's `try { ... } catch (InvalidParamException e) { ... }`: `handler`
/// replaces an `InvalidParamException`; runtime exceptions propagate.
pub fn catch_invalid<T>(
    result: Result<T, InvalidParam>,
    handler: impl FnOnce(InvalidParam) -> Result<T, InvalidParam>,
) -> Result<T, InvalidParam> {
    match result {
        Err(e) if !e.is_java_runtime() => handler(e),
        r => r,
    }
}

/// `InvalidParamException.processError`: `%s` takes the next argument and
/// `%s1`..`%s9` pick an argument by position, unless the numbering is mixed,
/// out of range or repeated, in which case every placeholder is sequential.
fn process_error(error_type: &str, args: &[&str]) -> String {
    let Some(text) = messages::error_string(error_type) else {
        return format!("can't find the error message for {error_type}");
    };
    // Split on `%s` with an optional digit, remembering each digit.
    let mut parts: Vec<&str> = Vec::new();
    let mut numbers: Vec<Option<usize>> = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("%s") {
        parts.push(&rest[..i]);
        let after = &rest[i + 2..];
        match after.chars().next().and_then(|c| c.to_digit(10)) {
            Some(d) => {
                numbers.push(Some(d as usize));
                rest = &after[1..];
            }
            None => {
                numbers.push(None);
                rest = after;
            }
        }
    }
    parts.push(rest);
    let mut generic = true;
    let mut order = Vec::new();
    for (n, num) in numbers.iter().enumerate() {
        match num {
            Some(d) if !(n != 0 && generic) => {
                generic = false;
                order.push(*d);
            }
            Some(_) => order.push(0),
            None => {
                generic = true;
                order.push(0);
            }
        }
    }
    if !generic {
        let count = numbers.len();
        'check: for i in 0..count {
            if order[i] > count || order[i] == 0 {
                generic = true;
                break;
            }
            for j in i + 1..count {
                if order[i] == order[j] {
                    generic = true;
                    break 'check;
                }
            }
        }
    }
    let mut out = parts[0].to_string();
    let mut j = 0;
    for part in &parts[1..] {
        if j < args.len() {
            let numbered = (!generic).then(|| args.get(order[j] - 1)).flatten();
            let arg = numbered.copied().unwrap_or(args[j]);
            out.push_str(arg);
            j += 1;
        }
        out.push_str(part);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_error_messages() {
        let e = InvalidParam::new("value", &["foo", "color"]);
        assert_eq!(
            e.message,
            "\u{201c}foo\u{201d} is not a \u{201c}color\u{201d} value"
        );
        let e = InvalidParam::new("unrecognize", &[]);
        assert_eq!(e.message, "Too many values or values are not recognized");
    }
}
