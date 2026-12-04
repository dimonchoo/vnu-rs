//! Jing's `regex.java.Translator`: an XML Schema regular expression translated to the
//! `regex` crate's syntax, matching the whole string.
//!
//! Only the general category properties (`\p{Lu}`, `\P{N}`, ...) are supported; a
//! block escape (`\p{IsBasicLatin}`) or any other syntax error makes the translation
//! fail.

use super::naming_tables::{NAME_ONLY, NAME_START};
use std::fmt::Write;
use std::sync::OnceLock;

enum CharClass {
    Char(char),
    Range(char, char),
    /// `\p{..}` with a general category name.
    Property(String),
    /// A prebuilt bracket expression.
    Raw(&'static str),
    Union(Vec<CharClass>),
    Complement(Box<CharClass>),
    Subtraction(Box<CharClass>, Box<CharClass>),
}

impl CharClass {
    fn single_char(&self) -> Option<char> {
        match self {
            CharClass::Char(c) => Some(*c),
            _ => None,
        }
    }

    /// The class as a bracket expression.
    fn output(&self, out: &mut String) {
        match self {
            CharClass::Raw(s) => out.push_str(s),
            CharClass::Union(members) => {
                out.push('[');
                for m in members {
                    m.output(out);
                }
                out.push(']');
            }
            CharClass::Complement(c) => {
                out.push_str("[^");
                c.output(out);
                out.push(']');
            }
            CharClass::Subtraction(a, b) => {
                out.push('[');
                a.output(out);
                out.push_str("--");
                b.output(out);
                out.push(']');
            }
            CharClass::Char(c) => {
                let _ = write!(out, "[\\x{{{:x}}}]", *c as u32);
            }
            CharClass::Range(a, b) => {
                let _ = write!(out, "[\\x{{{:x}}}-\\x{{{:x}}}]", *a as u32, *b as u32);
            }
            CharClass::Property(p) => {
                let _ = write!(out, "[\\p{{{p}}}]");
            }
        }
    }
}

/// A character of a bracket expression. Non-ASCII characters and ASCII letters and
/// digits have no special meaning there, and are much faster to parse than an escape.
fn push_class_char(s: &mut String, c: char) {
    if !c.is_ascii() || c.is_ascii_alphanumeric() {
        s.push(c);
    } else {
        let _ = write!(s, "\\x{{{:x}}}", c as u32);
    }
}

/// A bracket expression of the given character ranges, built once in `cache`: the
/// name classes are large and many schema patterns use them.
fn ranges_class(cache: &'static OnceLock<String>, tables: &[&[(char, char)]]) -> CharClass {
    CharClass::Raw(cache.get_or_init(|| {
        let mut s = String::from("[");
        for &(a, b) in tables.iter().flat_map(|t| t.iter()) {
            push_class_char(&mut s, a);
            if a != b {
                s.push('-');
                push_class_char(&mut s, b);
            }
        }
        s.push(']');
        s
    }))
}

static NAME_START_CLASS: OnceLock<String> = OnceLock::new();
static NAME_CHAR_CLASS: OnceLock<String> = OnceLock::new();

const CATEGORIES: &[&str] = &[
    "L", "Lu", "Ll", "Lt", "Lm", "Lo", "M", "Mn", "Mc", "Me", "N", "Nd", "Nl", "No", "P", "Pc",
    "Pd", "Ps", "Pe", "Pi", "Pf", "Po", "Z", "Zs", "Zl", "Zp", "S", "Sm", "Sc", "Sk", "So", "C",
    "Cc", "Cf", "Co", "Cn",
];

struct Translator<'a> {
    chars: std::iter::Peekable<std::str::Chars<'a>>,
    out: String,
}

type Result<T> = std::result::Result<T, ()>;

impl Translator<'_> {
    fn peek(&mut self) -> Option<char> {
        self.chars.peek().copied()
    }

    fn expect(&mut self, c: char) -> Result<()> {
        if self.chars.next() == Some(c) {
            Ok(())
        } else {
            Err(())
        }
    }

    fn translate_regexp(&mut self) -> Result<()> {
        self.translate_branch()?;
        while self.peek() == Some('|') {
            self.chars.next();
            self.out.push('|');
            self.translate_branch()?;
        }
        Ok(())
    }

    fn translate_branch(&mut self) -> Result<()> {
        while self.translate_atom()? {
            self.translate_quantifier()?;
        }
        Ok(())
    }

    /// False at the end of a branch.
    fn translate_atom(&mut self) -> Result<bool> {
        let Some(c) = self.peek() else {
            return Ok(false);
        };
        match c {
            '|' | ')' => return Ok(false),
            '?' | '*' | '+' | '{' | '}' | ']' => return Err(()),
            '(' => {
                self.chars.next();
                self.out.push_str("(?:");
                self.translate_regexp()?;
                self.expect(')')?;
                self.out.push(')');
                return Ok(true);
            }
            '\\' => {
                self.chars.next();
                let class = self.parse_esc()?;
                class.output(&mut self.out);
                return Ok(true);
            }
            '[' => {
                self.chars.next();
                let class = self.parse_char_class_expr()?;
                class.output(&mut self.out);
                return Ok(true);
            }
            '.' => {
                self.chars.next();
                self.out.push_str("[^\\n\\r]");
                return Ok(true);
            }
            _ => {}
        }
        self.chars.next();
        self.out
            .push_str(&::regex::escape(c.encode_utf8(&mut [0; 4])));
        Ok(true)
    }

    fn translate_quantifier(&mut self) -> Result<()> {
        match self.peek() {
            Some(c @ ('?' | '*' | '+')) => {
                self.chars.next();
                self.out.push(c);
            }
            Some('{') => {
                self.chars.next();
                self.out.push('{');
                self.copy_digits()?;
                if self.peek() == Some(',') {
                    self.chars.next();
                    self.out.push(',');
                    if self.peek() != Some('}') {
                        self.copy_digits()?;
                    }
                }
                self.expect('}')?;
                self.out.push('}');
            }
            _ => {}
        }
        Ok(())
    }

    fn copy_digits(&mut self) -> Result<()> {
        let mut any = false;
        while let Some(d) = self.peek().filter(char::is_ascii_digit) {
            self.chars.next();
            self.out.push(d);
            any = true;
        }
        if any { Ok(()) } else { Err(()) }
    }

    fn parse_char_class_expr(&mut self) -> Result<CharClass> {
        let complement = self.peek() == Some('^');
        if complement {
            self.chars.next();
        }
        let mut members = Vec::new();
        loop {
            let lower = self.parse_char_class_esc_or_xml_char()?;
            if self.peek() == Some('-') {
                self.chars.next();
                if self.peek() == Some('[') {
                    members.push(lower);
                    break;
                }
                let upper = self.parse_char_class_esc_or_xml_char()?;
                let (Some(lo), Some(hi)) = (lower.single_char(), upper.single_char()) else {
                    return Err(());
                };
                if lo > hi {
                    return Err(());
                }
                members.push(CharClass::Range(lo, hi));
                if self.peek() == Some('-') {
                    self.chars.next();
                    if self.peek() != Some('[') {
                        return Err(());
                    }
                    break;
                }
            } else {
                members.push(lower);
            }
            if self.peek() == Some(']') {
                break;
            }
        }
        let mut result = if members.len() == 1 {
            members.pop().unwrap()
        } else {
            CharClass::Union(members)
        };
        if complement {
            result = CharClass::Complement(Box::new(result));
        }
        if self.peek() == Some('[') {
            self.chars.next();
            let subtrahend = self.parse_char_class_expr()?;
            result = CharClass::Subtraction(Box::new(result), Box::new(subtrahend));
        }
        self.expect(']')?;
        Ok(result)
    }

    fn parse_char_class_esc_or_xml_char(&mut self) -> Result<CharClass> {
        match self.chars.next() {
            None | Some('[' | ']' | '-') => Err(()),
            Some('\\') => self.parse_esc(),
            Some(c) => Ok(CharClass::Char(c)),
        }
    }

    fn parse_esc(&mut self) -> Result<CharClass> {
        let c = self.chars.next().ok_or(())?;
        Ok(match c {
            'n' => CharClass::Char('\n'),
            'r' => CharClass::Char('\r'),
            't' => CharClass::Char('\t'),
            '\\' | '|' | '.' | '-' | '^' | '?' | '*' | '+' | '(' | ')' | '{' | '}' | '[' | ']' => {
                CharClass::Char(c)
            }
            's' | 'S' => {
                let s = CharClass::Raw("[ \\t\\n\\r]");
                if c == 's' {
                    s
                } else {
                    CharClass::Complement(Box::new(s))
                }
            }
            'i' | 'I' => {
                let i = ranges_class(&NAME_START_CLASS, &[NAME_START]);
                if c == 'i' {
                    i
                } else {
                    CharClass::Complement(Box::new(i))
                }
            }
            'c' | 'C' => {
                let n = ranges_class(&NAME_CHAR_CLASS, &[NAME_START, NAME_ONLY]);
                if c == 'c' {
                    n
                } else {
                    CharClass::Complement(Box::new(n))
                }
            }
            'd' => CharClass::Property("Nd".into()),
            'D' => CharClass::Complement(Box::new(CharClass::Property("Nd".into()))),
            'w' | 'W' => {
                let w = CharClass::Raw("[\\p{P}\\p{Z}\\p{C}]");
                if c == 'W' {
                    w
                } else {
                    CharClass::Complement(Box::new(w))
                }
            }
            'p' | 'P' => {
                self.expect('{')?;
                let mut name = String::new();
                loop {
                    match self.chars.next() {
                        Some('}') => break,
                        Some(ch) => name.push(ch),
                        None => return Err(()),
                    }
                }
                if !CATEGORIES.contains(&name.as_str()) {
                    return Err(());
                }
                let p = CharClass::Property(name);
                if c == 'p' {
                    p
                } else {
                    CharClass::Complement(Box::new(p))
                }
            }
            _ => return Err(()),
        })
    }
}

/// The regex for an XSD `pattern` in the `regex` crate's syntax, anchored at both
/// ends; `None` when the pattern is not supported or not valid.
pub(crate) fn translate(pattern: &str) -> Option<String> {
    let mut t = Translator {
        chars: pattern.chars().peekable(),
        out: String::from("\\A(?:"),
    };
    t.translate_regexp().ok()?;
    if t.peek().is_some() {
        return None;
    }
    t.out.push_str(")\\z");
    Some(t.out)
}

#[cfg(test)]
mod tests {
    use super::translate;

    fn matches(pattern: &str, s: &str) -> bool {
        let source = translate(pattern).expect(pattern);
        ::regex::Regex::new(&source).expect(pattern).is_match(s)
    }

    #[test]
    fn schema_patterns() {
        assert!(matches("[uU][tT][fF]-8", "UTF-8"));
        assert!(!matches("[uU][tT][fF]-8", "utf-88"));
        assert!(matches("[ \n-\r]*", " \n\r"));
        assert!(!matches("[ \n-\r]*", "a"));
        assert!(matches("[1-9][0-9]*x[1-9][0-9]*", "16x16"));
        assert!(!matches("[1-9][0-9]*x[1-9][0-9]*", "016x16"));
        assert!(matches("[0-9]+\\*", "3*"));
        assert!(matches("--.*", "--x"));
        assert!(!matches("--.*", "--\n"));
        assert!(matches(".", "é"));
        assert!(!matches(".", "ab"));
        let curie = "(([\\i-[:]][\\c-[:]]*)?:)?.+";
        assert!(matches(curie, "foaf:name"));
        assert!(matches("[\\i-[:]][\\c-[:]]*", "a-b.c"));
        assert!(!matches("[\\i-[:]][\\c-[:]]*", "a:b"));
        assert!(!matches("[\\i-[:]][\\c-[:]]*", "1a"));
        assert!(matches("\\d+(\\.\\d+)?", "1.5"));
        assert!(matches("a|b^$", "b^$"));
        assert!(matches("[^a-z]{2,3}", "AB"));
        assert!(!matches("[^a-z]{2,3}", "A"));
        assert!(matches("\\p{Lu}\\P{Lu}", "Ab"));
    }

    #[test]
    fn unsupported() {
        assert!(translate("\\p{IsBasicLatin}").is_none());
        assert!(translate("[a-]").is_none());
        assert!(translate("a)").is_none());
        assert!(translate("*").is_none());
        assert!(translate("\\x").is_none());
    }
}
