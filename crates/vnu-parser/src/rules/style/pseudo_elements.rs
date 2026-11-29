//! The functional pseudo-elements whose argument isn't a selector, like the CSS
//! validator's `PseudoFactory.newPseudoElementFunction`: `::highlight()`, `::part()`,
//! `::picker()`, `::scroll-button()` and the `::view-transition-*()` ones.

const NAMES: &[&str] = &[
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

fn is_css_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0c')
}

fn is_name_start(c: char) -> bool {
    c == '_' || c.is_ascii_alphabetic() || !c.is_ascii()
}

fn is_name_char(c: char) -> bool {
    is_name_start(c) || c.is_ascii_digit() || c == '-'
}

/// The length of the escape at the start of `s` (which starts with a backslash), or
/// `None` when the backslash does not start one.
fn escape_len(s: &str) -> Option<usize> {
    let rest = &s[1..];
    let first = rest.chars().next()?;
    if first.is_ascii_hexdigit() {
        let hex = rest
            .bytes()
            .take(6)
            .take_while(u8::is_ascii_hexdigit)
            .count();
        let after = &rest[hex..];
        let ws = if after.starts_with("\r\n") {
            2
        } else if after.starts_with(is_css_space) {
            1
        } else {
            0
        };
        Some(1 + hex + ws)
    } else if matches!(first, '\n' | '\r' | '\x0c') {
        None
    } else {
        Some(1 + first.len_utf8())
    }
}

/// The length of the ident at the start of `s`, if one starts there.
fn ident_len(s: &str) -> Option<usize> {
    let mut i = if s.starts_with("--") {
        2
    } else {
        let mut i = usize::from(s.starts_with('-'));
        let c = s[i..].chars().next()?;
        if c == '\\' {
            i += escape_len(&s[i..])?;
        } else if is_name_start(c) {
            i += c.len_utf8();
        } else {
            return None;
        }
        i
    };
    while let Some(c) = s[i..].chars().next() {
        if c == '\\' {
            match escape_len(&s[i..]) {
                Some(n) => i += n,
                None => break,
            }
        } else if is_name_char(c) {
            i += c.len_utf8();
        } else {
            break;
        }
    }
    Some(i)
}

/// An ident with its escapes decoded.
fn decode_ident(ident: &str) -> String {
    let mut out = String::new();
    let mut rest = ident;
    while let Some(c) = rest.chars().next() {
        if c != '\\' || rest.len() == 1 {
            out.push(c);
            rest = &rest[c.len_utf8()..];
            continue;
        }
        let hex = rest[1..]
            .bytes()
            .take(6)
            .take_while(u8::is_ascii_hexdigit)
            .count();
        if hex == 0 {
            let escaped = rest[1..].chars().next().unwrap_or('\\');
            out.push(escaped);
            rest = &rest[1 + escaped.len_utf8()..];
            continue;
        }
        let cp = u32::from_str_radix(&rest[1..1 + hex], 16).unwrap_or(0);
        out.push(char::from_u32(cp).filter(|_| cp != 0).unwrap_or('\u{FFFD}'));
        rest = &rest[1 + hex..];
        if rest.starts_with("\r\n") {
            rest = &rest[2..];
        } else if rest.starts_with(is_css_space) {
            rest = &rest[1..];
        }
    }
    out
}

/// A token of the argument: an ident, `*` or `.`.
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

    fn keyword(&self) -> Option<String> {
        self.ident.map(|i| decode_ident(i).to_lowercase())
    }

    fn is_custom_ident(&self) -> bool {
        self.keyword()
            .is_some_and(|k| !CUSTOM_IDENT_EXCLUSIONS.contains(&k.as_str()))
    }
}

/// Splits the argument into tokens, with the span from the start of the first to the
/// end of the last; `None` when it has anything else.
fn tokenize(arg: &str) -> Option<(Vec<ArgToken<'_>>, usize, usize)> {
    let mut tokens = Vec::new();
    let (mut start, mut end) = (0, 0);
    let mut pos = 0;
    loop {
        let ws = arg[pos..]
            .find(|c: char| !is_css_space(c))
            .unwrap_or(arg.len() - pos);
        let at = pos + ws;
        let rest = &arg[at..];
        let (len, ident, delim) = if let Some(n) = ident_len(rest) {
            (n, Some(&rest[..n]), '\0')
        } else if rest.starts_with('*') {
            (1, None, '*')
        } else if rest.starts_with('.') {
            (1, None, '.')
        } else {
            break;
        };
        if tokens.is_empty() {
            start = at;
        }
        tokens.push(ArgToken {
            ident,
            delim,
            space_before: ws > 0,
        });
        pos = at + len;
        end = pos;
    }
    if !arg[end..].chars().all(is_css_space) {
        return None;
    }
    Some((tokens, start, end))
}

/// `<pt-name-selector> <pt-class-selector>? | <pt-class-selector>`.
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

/// The error for a functional pseudo-element, if it is unknown or its argument does
/// not match its grammar.
fn check_pseudo_element(name: &str, arg: &str) -> Option<String> {
    if !NAMES.contains(&name) {
        return Some(format!(
            "CSS: Unknown pseudo-element or pseudo-class “::{name}()”."
        ));
    }
    let tokenized = tokenize(arg);
    let valid = match &tokenized {
        Some((tokens, _, _)) if !tokens.is_empty() => match name {
            "highlight" | "view-transition-group-children" => {
                tokens.len() == 1 && (tokens[0].is_star() || tokens[0].is_custom_ident())
            }
            "part" => tokens.iter().all(|t| t.ident.is_some()),
            "picker" => tokens
                .iter()
                .all(|t| t.keyword().is_some_and(|k| k == "select")),
            "scroll-button" => {
                tokens.len() == 1
                    && (tokens[0].is_star()
                        || tokens[0]
                            .keyword()
                            .is_some_and(|k| SCROLL_BUTTON_DIRECTIONS.contains(&k.as_str())))
            }
            _ => is_pt_name_and_class_selector(tokens),
        },
        _ => false,
    };
    if valid {
        return None;
    }
    let shown = match tokenized {
        Some((_, start, end)) => &arg[start..end],
        None => arg.trim_matches(|c: char| c <= ' '),
    };
    Some(format!("CSS: “{shown}” is not a “::{name}()” value."))
}

/// The argument of a functional pseudo-element starting at `pos` (just after its
/// opening parenthesis) like the grammar's `pseudo_element_args()`: whitespace for
/// each run of whitespace and comments, and two spaces where a comment separates two
/// tokens. Returns it with the position after the closing parenthesis, or `None` when
/// a brace, semicolon or the end comes first.
fn pseudo_element_args(text: &str, mut pos: usize) -> Option<(String, usize)> {
    let mut out = String::new();
    let mut prev_end = pos;
    let mut nesting = 1;
    loop {
        let rest = &text[pos..];
        let c = rest.chars().next()?;
        if matches!(c, '{' | '}' | ';') {
            return None;
        }
        if let Some(body) = rest.strip_prefix("/*") {
            pos += body.find("*/")? + 4;
            continue;
        }
        if is_css_space(c) {
            // whitespace, along with any comments after it
            loop {
                let r = &text[pos..];
                if r.starts_with(is_css_space) {
                    pos += 1;
                } else if let Some(body) = r.strip_prefix("/*") {
                    pos += body.find("*/")? + 4;
                } else {
                    break;
                }
            }
            out.push(' ');
            prev_end = pos;
            continue;
        }
        let len = if let Some(n) = ident_len(rest) {
            if rest[n..].starts_with('(') {
                nesting += 1;
                n + 1
            } else {
                n
            }
        } else if c == '"' || c == '\'' {
            let close = rest[1..].find(c).map_or(rest.len(), |n| n + 2);
            close.min(rest.len())
        } else {
            match c {
                ')' => nesting -= 1,
                '(' => nesting += 1,
                _ => {}
            }
            c.len_utf8()
        };
        if nesting == 0 {
            return Some((out, pos + 1));
        }
        if pos != prev_end {
            out.push_str("  ");
        }
        out.push_str(&rest[..len]);
        pos += len;
        prev_end = pos;
    }
}

/// The errors for the functional pseudo-elements in a style sheet, one per rule at
/// most (the rule is dropped after the first).
pub fn check(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let mut pos = 0;
    while pos < text.len() {
        let rest = &text[pos..];
        let Some(c) = rest.chars().next() else {
            break;
        };
        if let Some(body) = rest.strip_prefix("/*") {
            pos += body.find("*/").map_or(rest.len(), |n| n + 4);
            continue;
        }
        if c == '"' || c == '\'' {
            pos += rest[1..].find(c).map_or(rest.len(), |n| n + 2);
            continue;
        }
        if c == '\\' {
            pos += escape_len(rest).unwrap_or(1);
            continue;
        }
        if !rest.starts_with("::") {
            pos += c.len_utf8();
            continue;
        }
        pos += 2;
        let Some(n) = ident_len(&text[pos..]) else {
            continue;
        };
        let raw = &text[pos..pos + n];
        pos += n;
        if !text[pos..].starts_with('(') {
            continue;
        }
        let name = decode_ident(raw).to_lowercase();
        if name == "slotted" || name.starts_with('-') {
            continue;
        }
        let error = match pseudo_element_args(text, pos + 1) {
            Some((arg, after)) => {
                pos = after;
                check_pseudo_element(&name, &arg)
            }
            // no closing parenthesis
            None => Some("CSS: Parse Error.".to_string()),
        };
        if let Some(error) = error {
            errors.push(error);
            // the rule is dropped: skip to the end of its block
            pos += text[pos..].find('}').map_or(text.len() - pos, |n| n + 1);
        }
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::check;

    fn errors(css: &str) -> Vec<String> {
        check(css)
    }

    #[test]
    fn valid_arguments() {
        let css = r#"::highlight(search-result) { color: red; }
p::highlight(*) { color: red; }
::highlight(/* a comment */ \31 st-result) { color: red; }
x-widget::part(label icon):hover { color: blue; }
x-widget::part(main\ label) { color: blue; }
select::picker(SELECT) { border: none; }
select::picker(s\65lect) { border: none; }
.carousel::scroll-button(inline-end) { content: ">"; }
::view-transition-new(*.card) { animation-duration: 1s; }
::view-transition-image-pair(.card.wide) { isolation: auto; }
::view-transition-group-children(gallery) { overflow: clip; }
slot::slotted(p) { color: red; }"#;
        assert_eq!(errors(css), Vec::<String>::new());
    }

    #[test]
    fn bad_arguments() {
        assert_eq!(
            errors("::highlight(search/**/result) { color: red; }"),
            ["CSS: “search  result” is not a “::highlight()” value."]
        );
        assert_eq!(
            errors("::highlight(\\64 efault) {}"),
            ["CSS: “\\64 efault” is not a “::highlight()” value."]
        );
        assert_eq!(
            errors("x-widget::part() { color: blue; }"),
            ["CSS: “” is not a “::part()” value."]
        );
        assert_eq!(
            errors("::view-transition-group(card .wide) {}"),
            ["CSS: “card .wide” is not a “::view-transition-group()” value."]
        );
        assert_eq!(
            errors("p::highlight(a { color: red; }"),
            ["CSS: Parse Error."]
        );
        assert_eq!(
            errors("::highlight(\"x\") {}"),
            ["CSS: “\"x\"” is not a “::highlight()” value."]
        );
        assert_eq!(
            errors("p::nonsense(a) { color: red; }"),
            ["CSS: Unknown pseudo-element or pseudo-class “::nonsense()”."]
        );
        assert_eq!(
            errors("a::part(), b::nonsense() {} c::picker(x) {}"),
            [
                "CSS: “” is not a “::part()” value.",
                "CSS: “x” is not a “::picker()” value."
            ]
        );
    }
}
