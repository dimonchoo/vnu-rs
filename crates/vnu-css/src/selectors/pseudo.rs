//! `org.w3c.css.selectors.PseudoFactory` for CSS3 and the argument checks of
//! `org.w3c.css.selectors.pseudofunctions.*`.

use super::{CssSelectors, PseudoFunctionSelector, lang, to_array_string};
use crate::util::InvalidParam;
use crate::values::string_utils::java_trim;
use crate::values::{CssExpression, CssIdent, types};

/// `PSEUDOCLASS_CONSTANTSCSS3`.
pub(super) const PSEUDO_CLASSES: &[&str] = &[
    "defined",
    "any-link",
    "link",
    "visited",
    "local-link",
    "target",
    "scope",
    "hover",
    "active",
    "focus",
    "focus-visible",
    "focus-within",
    "current",
    "past",
    "future",
    "playing",
    "paused",
    "seeking",
    "buffering",
    "stalled",
    "muted",
    "volume-locked",
    "open",
    "popover-open",
    "modal",
    "fullscreen",
    "picture-in-picture",
    "enabled",
    "disabled",
    "read-only",
    "read-write",
    "placeholder-shown",
    "autofill",
    "default",
    "checked",
    "unchecked",
    "indeterminate",
    "blank",
    "valid",
    "invalid",
    "in-range",
    "out-of-range",
    "required",
    "optional",
    "user-valid",
    "user-invalid",
    "root",
    "empty",
    "first-child",
    "last-child",
    "only-child",
    "first-of-type",
    "last-of-type",
    "only-of-type",
    "left",
    "right",
    "first",
    "host",
    "has-slotted",
];

/// `PSEUDOELEMENT_CONSTANTSCSS3`.
pub(super) const PSEUDO_ELEMENTS: &[&str] = &[
    "first-line",
    "first-letter",
    "prefix",
    "suffix",
    "selection",
    "search-text",
    "target-text",
    "spelling-error",
    "grammar-error",
    "before",
    "after",
    "marker",
    "placeholder",
    "file-selector-button",
    "details-content",
    "backdrop",
    "cue",
    "cue-region",
    "shadow",
];

/// `PSEUDOELEMENT_FUNCTION_CONSTANTSCSS3`.
const PSEUDO_ELEMENT_FUNCTIONS: &[&str] = &[
    "highlight",
    "part",
    "picker",
    "scroll-button",
    "view-transition-group",
    "view-transition-image-pair",
    "view-transition-old",
    "view-transition-new",
    "view-transition-group-children",
];

/// `PSEUDOCLASS_FUNCTION_CONSTANTSCSS3`.
const PSEUDO_FUNCTIONS: &[&str] = &[
    "nth-child",
    "nth-last-child",
    "nth-of-type",
    "nth-last-of-type",
    "lang",
    "not",
    "nth-col",
    "nth-last-col",
    "is",
    "where",
    "has",
    "dir",
    "host",
    "host-context",
    "slotted",
];

const SCROLL_BUTTON_DIRECTIONS: &[&str] = &[
    "up",
    "down",
    "left",
    "right",
    "block-start",
    "block-end",
    "inline-start",
    "inline-end",
    "prev",
    "next",
];

const CUSTOM_IDENT_EXCLUSIONS: &[&str] = &[
    "initial",
    "inherit",
    "unset",
    "revert",
    "revert-layer",
    "default",
];

/// `getPseudoElementExceptions`: CSS2 pseudo-elements also allowed with one
/// colon.
pub fn pseudo_element_exceptions() -> &'static [&'static str] {
    &["first-line", "first-letter", "before", "after"]
}

/// Whether `name` is in `getPseudoFunction(CSS3)`.
pub fn is_pseudo_function(name: &str) -> bool {
    PSEUDO_FUNCTIONS.contains(&name)
}

fn unknown_function(name: &str) -> InvalidParam {
    InvalidParam::new("pseudo", &[&format!(":{name}")])
}

fn function(name: &str, param: String, is_element: bool) -> PseudoFunctionSelector {
    PseudoFunctionSelector {
        name: name.to_string(),
        param,
        is_element,
    }
}

/// `newPseudoFunction(name, String)`, after the `setPseudoFun` name check.
pub(super) fn new_pseudo_function_string(
    name: &str,
    value: &str,
) -> Result<PseudoFunctionSelector, InvalidParam> {
    if !is_pseudo_function(name) {
        return Err(unknown_function(name));
    }
    match name {
        "not" => Ok(function(name, value.to_string(), false)),
        // `PseudoFunctionSlotted` for all three.
        "slotted" | "host" | "host-context" => Ok(function(name, value.to_string(), true)),
        _ => Err(unknown_function(name)),
    }
}

/// `newPseudoFunction(name, ArrayList<CssSelectors>)`.
pub(super) fn new_pseudo_function_list(
    name: &str,
    list: &[CssSelectors],
) -> Result<PseudoFunctionSelector, InvalidParam> {
    if !is_pseudo_function(name) {
        return Err(unknown_function(name));
    }
    let param = to_array_string(list);
    match name {
        "not" | "is" | "where" | "has" | "host" | "host-context" => {
            Ok(function(name, param, false))
        }
        "slotted" => Ok(function(name, param, true)),
        _ => Err(unknown_function(name)),
    }
}

/// `newPseudoFunction(name, CssExpression)`.
pub(super) fn new_pseudo_function_expression(
    name: &str,
    exp: &mut CssExpression,
) -> Result<PseudoFunctionSelector, InvalidParam> {
    if !is_pseudo_function(name) {
        return Err(unknown_function(name));
    }
    let caller = format!(":{name}()");
    let param = match name {
        "dir" => parse_dir(exp, &caller)?,
        "lang" => parse_lang(exp, &caller)?,
        "nth-col" | "nth-last-col" => {
            let anpb = first_anplusb(Some(exp), &caller)?;
            exp.next();
            anpb
        }
        _ => return Err(unknown_function(name)),
    };
    Ok(function(name, param, false))
}

/// `newPseudoFunction(name, CssExpression, ArrayList<CssSelectors>)`:
/// `PseudoFunctionNthChild` and its siblings.
pub(super) fn new_pseudo_function_nth(
    name: &str,
    exp: Option<&mut CssExpression>,
    list: Option<&[CssSelectors]>,
) -> Result<PseudoFunctionSelector, InvalidParam> {
    if !is_pseudo_function(name) {
        return Err(unknown_function(name));
    }
    if !matches!(
        name,
        "nth-child" | "nth-last-child" | "nth-of-type" | "nth-last-of-type"
    ) {
        return Err(unknown_function(name));
    }
    let caller = format!(":{name}()");
    let anpb = first_anplusb(exp.as_deref(), &caller)?;
    // first_anplusb already rejected a missing expression.
    let Some(exp) = exp else {
        return Err(unknown_function(name));
    };
    exp.next();
    if exp.end() {
        if let Some(list) = list {
            return Err(InvalidParam::new(
                "value",
                &[&to_array_string(list), &caller],
            ));
        }
    } else if let Some(val) = exp.get_value() {
        let is_of = val.get_raw_type() == types::CSS_IDENT
            && val
                .get_ident()
                .is_ok_and(|i| *i == CssIdent::get_ident("of"));
        if !is_of {
            return Err(InvalidParam::new("value", &[&val.to_string(), &caller]));
        }
        exp.next();
        if let Some(val) = exp.get_value().filter(|_| !exp.end()) {
            return Err(InvalidParam::new("value", &[&val.to_string(), &caller]));
        }
    }
    Ok(function(
        name,
        match list {
            None => anpb,
            Some(list) => format!("{anpb} of {}", to_array_string(list)),
        },
        false,
    ))
}

/// The first value of an `nth-*()` argument, which must be an `An+B`.
fn first_anplusb(exp: Option<&CssExpression>, caller: &str) -> Result<String, InvalidParam> {
    let Some(val) = exp
        .filter(|e| e.get_count() > 0)
        .and_then(|e| e.get_value())
    else {
        return Err(InvalidParam::new("unrecognize", &[caller]));
    };
    if val.get_type() != types::CSS_ANPLUSB {
        return Err(InvalidParam::new("value", &[&val.to_string(), caller]));
    }
    Ok(val.to_string())
}

/// `PseudoFunctionDir.parseDir`.
fn parse_dir(exp: &mut CssExpression, caller: &str) -> Result<String, InvalidParam> {
    let val = match exp.get_value() {
        Some(val) if exp.get_count() == 1 => val,
        _ => return Err(InvalidParam::new("unrecognize", &[caller])),
    };
    let allowed = val.get_type() == types::CSS_IDENT
        && val
            .get_ident()
            .is_ok_and(|i| *i == CssIdent::get_ident("ltr") || *i == CssIdent::get_ident("rtl"));
    if !allowed {
        return Err(InvalidParam::new("value", &[&val.to_string(), caller]));
    }
    let shown = val.to_string();
    exp.next();
    Ok(shown)
}

/// `PseudoFunctionLang.parseLang`: an ident or a string holding a BCP 47
/// tag (anything with a `*` passes).
fn parse_lang(exp: &mut CssExpression, caller: &str) -> Result<String, InvalidParam> {
    let val = match exp.get_value() {
        Some(val) if exp.get_count() == 1 => val,
        _ => return Err(InvalidParam::new("unrecognize", &[caller])),
    };
    let lang = match val.get_type() {
        types::CSS_IDENT => val.to_string(),
        types::CSS_STRING => {
            let s = val.to_string();
            match s.chars().next() {
                Some(q @ ('"' | '\'')) => {
                    let end = s.rfind(q).unwrap_or(0);
                    // `substring(1, 0)` throws in Java; a string token always
                    // ends with its quote, so `end` is at least 1 here.
                    s.get(1..end.max(1)).unwrap_or_default().to_string()
                }
                _ => s,
            }
        }
        _ => return Err(InvalidParam::new("value", &[&val.to_string(), caller])),
    };
    if !lang.contains('*') && !lang::is_valid_language_tag(&lang) {
        return Err(InvalidParam::new("value", &[&lang, caller]));
    }
    Ok(val.to_string())
}

/// `newPseudoElementFunction`: a known functional pseudo-element whose
/// argument matches its grammar.
pub(super) fn new_pseudo_element_function(
    name: &str,
    param: &str,
) -> Result<PseudoFunctionSelector, InvalidParam> {
    if !PSEUDO_ELEMENT_FUNCTIONS.contains(&name) {
        return Err(InvalidParam::new("pseudo", &[&format!("::{name}()")]));
    }
    let tokens = tokenize(param);
    let valid = match &tokens {
        Some((tokens, _)) if !tokens.is_empty() => match name {
            "highlight" | "view-transition-group-children" => {
                tokens.len() == 1 && (tokens[0].is_star() || tokens[0].is_custom_ident())
            }
            "part" => tokens.iter().all(|t| t.ident.is_some()),
            "picker" => tokens
                .iter()
                .all(|t| t.ident.is_some() && t.keyword() == "select"),
            "scroll-button" => {
                tokens.len() == 1
                    && (tokens[0].is_star()
                        || (tokens[0].ident.is_some()
                            && SCROLL_BUTTON_DIRECTIONS.contains(&tokens[0].keyword().as_str())))
            }
            _ => is_pt_name_and_class_selector(tokens),
        },
        _ => false,
    };
    let shown = match &tokens {
        None => java_trim(param),
        Some((_, (start, end))) => &param[*start..*end],
    };
    if !valid {
        return Err(InvalidParam::new("value", &[shown, &format!("::{name}()")]));
    }
    Ok(function(name, shown.to_string(), true))
}

/// One token of a functional pseudo-element argument: an ident, `*` or `.`.
struct ArgToken<'a> {
    ident: Option<&'a str>,
    delim: char,
    space_before: bool,
}

impl ArgToken<'_> {
    fn is_star(&self) -> bool {
        self.delim == '*'
    }

    fn is_dot(&self) -> bool {
        self.delim == '.'
    }

    fn keyword(&self) -> String {
        decode_ident(self.ident.unwrap_or_default()).to_lowercase()
    }

    fn is_custom_ident(&self) -> bool {
        self.ident.is_some() && !CUSTOM_IDENT_EXCLUSIONS.contains(&self.keyword().as_str())
    }
}

fn is_css_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r' | '\u{c}')
}

/// Length in bytes of an escape (`\` included) at the start of `s`, if any.
fn escape_len(s: &str) -> Option<usize> {
    let rest = s.strip_prefix('\\')?;
    let c = rest.chars().next()?;
    if !c.is_ascii_hexdigit() {
        return (!matches!(c, '\n' | '\r' | '\u{c}')).then(|| 1 + c.len_utf8());
    }
    let hex = rest
        .bytes()
        .take(6)
        .take_while(u8::is_ascii_hexdigit)
        .count();
    let after = &rest[hex..];
    let space = if after.starts_with("\r\n") {
        2
    } else if after.starts_with(is_css_space) {
        1
    } else {
        0
    };
    Some(1 + hex + space)
}

/// Length in bytes of the ident (the `IDENT` pattern) at the start of `s`.
fn ident_len(s: &str) -> Option<usize> {
    let name_char = |s: &str| -> Option<usize> {
        let c = s.chars().next()?;
        if c == '_' || c == '-' || c.is_ascii_alphanumeric() || !c.is_ascii() {
            Some(c.len_utf8())
        } else {
            escape_len(s)
        }
    };
    let start_char = |s: &str| -> Option<usize> {
        let c = s.chars().next()?;
        if c == '_' || c.is_ascii_alphabetic() || !c.is_ascii() {
            Some(c.len_utf8())
        } else {
            escape_len(s)
        }
    };
    let mut i = if s.starts_with("--") {
        2
    } else {
        let dash = usize::from(s.starts_with('-'));
        dash + start_char(&s[dash..])?
    };
    while let Some(n) = name_char(&s[i..]) {
        i += n;
    }
    Some(i)
}

type Span = (usize, usize);

/// `tokenize`: the tokens and the span from the first token to the end of
/// the last, or `None` when anything but whitespace is left over.
fn tokenize(arg: &str) -> Option<(Vec<ArgToken<'_>>, Span)> {
    let mut tokens = Vec::new();
    let mut span = (0, 0);
    let mut pos = 0;
    loop {
        let rest = &arg[pos..];
        let ws = rest.len() - rest.trim_start_matches(is_css_space).len();
        let at = pos + ws;
        let rest = &arg[at..];
        let (ident, delim, len) = if let Some(n) = ident_len(rest) {
            (Some(&rest[..n]), '\0', n)
        } else if rest.starts_with('*') {
            (None, '*', 1)
        } else if rest.starts_with('.') {
            (None, '.', 1)
        } else {
            break;
        };
        if tokens.is_empty() {
            span.0 = at;
        }
        tokens.push(ArgToken {
            ident,
            delim,
            space_before: ws > 0,
        });
        pos = at + len;
    }
    span.1 = pos;
    if !arg[pos..].chars().all(is_css_space) {
        return None;
    }
    Some((tokens, span))
}

/// `decodeIdent`: an ident with its escapes replaced.
fn decode_ident(ident: &str) -> String {
    let mut out = String::new();
    let mut rest = ident;
    while let Some(c) = rest.chars().next() {
        if c != '\\' || rest.len() == 1 {
            out.push(c);
            rest = &rest[c.len_utf8()..];
            continue;
        }
        let body = &rest[1..];
        let hex = body
            .bytes()
            .take(6)
            .take_while(u8::is_ascii_hexdigit)
            .count();
        if hex == 0 {
            let e = body.chars().next().unwrap_or_default();
            out.push(e);
            rest = &body[e.len_utf8()..];
            continue;
        }
        let cp = u32::from_str_radix(&body[..hex], 16).unwrap_or(0);
        out.push(char::from_u32(cp).filter(|_| cp != 0).unwrap_or('\u{fffd}'));
        let mut after = &body[hex..];
        if let Some(a) = after.strip_prefix("\r\n") {
            after = a;
        } else if after.starts_with(is_css_space) {
            after = &after[1..];
        }
        rest = after;
    }
    out
}

/// `isPtNameAndClassSelector`: `<pt-name-selector> <pt-class-selector>? |
/// <pt-class-selector>`.
fn is_pt_name_and_class_selector(tokens: &[ArgToken<'_>]) -> bool {
    let mut i = usize::from(tokens[0].is_star() || tokens[0].is_custom_ident());
    while i < tokens.len() {
        if i + 1 >= tokens.len()
            || !tokens[i].is_dot()
            || !tokens[i + 1].is_custom_ident()
            || tokens[i + 1].space_before
        {
            return false;
        }
        i += 2;
    }
    tokens.iter().skip(1).all(|t| !t.space_before)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn element(name: &str, param: &str) -> Result<String, String> {
        new_pseudo_element_function(name, param)
            .map(|f| f.to_string())
            .map_err(|e| e.message)
    }

    #[test]
    fn checks_pseudo_element_function_arguments() {
        assert_eq!(element("part", " a  b ").unwrap(), "::part(a  b)");
        assert_eq!(element("highlight", "*").unwrap(), "::highlight(*)");
        assert_eq!(
            element("highlight", " initial ").unwrap_err(),
            "\u{201c}initial\u{201d} is not a \u{201c}::highlight()\u{201d} value"
        );
        assert_eq!(
            element("part", " 1a ").unwrap_err(),
            "\u{201c}1a\u{201d} is not a \u{201c}::part()\u{201d} value"
        );
        assert_eq!(
            element("scroll-button", "UP").unwrap(),
            "::scroll-button(UP)"
        );
        assert_eq!(
            element("view-transition-old", "a.b.c").unwrap(),
            "::view-transition-old(a.b.c)"
        );
        assert!(element("view-transition-old", "a .b").is_err());
        assert!(element("view-transition-old", ".b").is_ok());
        assert!(element("picker", "s\\65lect").is_ok());
        assert_eq!(
            element("foo", "x").unwrap_err(),
            "Unknown pseudo-element or pseudo-class \u{201c}::foo()\u{201d}"
        );
    }

    #[test]
    fn decodes_escapes() {
        assert_eq!(decode_ident("\\41 b"), "Ab");
        assert_eq!(decode_ident("\\0"), "\u{fffd}");
        assert_eq!(decode_ident("a\\-b"), "a-b");
    }
}
