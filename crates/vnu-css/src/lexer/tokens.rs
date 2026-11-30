//! The JavaCC token table of `CssParser.jj`, in declaration (= ordinal) order.

use super::kind;
use super::re::*;
use std::sync::OnceLock;

fn is_h(c: char) -> bool {
    c.is_ascii_hexdigit()
}
fn is_ws(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r' | '\u{c}')
}
fn is_nonascii(c: char) -> bool {
    c >= '\u{80}'
}
fn is_digit(c: char) -> bool {
    c.is_ascii_digit()
}

fn nonascii() -> Re {
    set(is_nonascii)
}
fn unicode() -> Re {
    let h = || set(is_h);
    seq([
        lit("\\"),
        h(),
        opt(h()),
        opt(h()),
        opt(h()),
        opt(h()),
        opt(h()),
        opt(alt([lit("\r\n"), set(is_ws)])),
    ])
}
fn escape() -> Re {
    alt([
        unicode(),
        seq([
            lit("\\"),
            set(|c| !matches!(c, '\r' | '\n' | '\u{c}') && !c.is_ascii_hexdigit()),
        ]),
    ])
}
fn nmstart() -> Re {
    alt([
        set(|c| c.is_ascii_alphabetic() || c == '_'),
        nonascii(),
        escape(),
    ])
}
fn nmchar() -> Re {
    alt([
        set(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'),
        nonascii(),
        escape(),
    ])
}
fn nl() -> Re {
    lits(["\n", "\r\n", "\r", "\u{c}"])
}
fn string_body(quote: &'static str, not: fn(char) -> bool) -> Re {
    seq([
        lit(quote),
        star(alt([set(not), seq([lit("\\"), nl()]), escape()])),
    ])
}
fn string1_body() -> Re {
    string_body("\"", |c| !matches!(c, '\n' | '\r' | '\u{c}' | '\\' | '"'))
}
fn string2_body() -> Re {
    string_body("'", |c| !matches!(c, '\n' | '\r' | '\u{c}' | '\\' | '\''))
}
fn string() -> Re {
    alt([
        seq([string1_body(), lit("\"")]),
        seq([string2_body(), lit("'")]),
    ])
}
fn invalid() -> Re {
    alt([string1_body(), string2_body()])
}
fn ident() -> Re {
    seq([opt(lit("-")), nmstart(), star(nmchar())])
}
fn name() -> Re {
    plus(nmchar())
}
fn num() -> Re {
    let digits = || plus(set(is_digit));
    seq([
        alt([digits(), seq([star(set(is_digit)), lit("."), digits()])]),
        opt(seq([lit("e"), opt(lits(["+", "-"])), digits()])),
    ])
}
fn url_body() -> Re {
    star(alt([
        set(|c| matches!(c, '!' | '#' | '$' | '%' | '&' | '*'..='[' | ']'..='~')),
        nonascii(),
        escape(),
    ]))
}
fn comment() -> Re {
    let not_star = || set(|c| c != '*');
    seq([
        lit("/*"),
        star(not_star()),
        plus(lit("*")),
        star(seq([
            set(|c| c != '/' && c != '*'),
            star(not_star()),
            plus(lit("*")),
        ])),
        lit("/"),
    ])
}
fn s() -> Re {
    seq([set(is_ws), star(alt([comment(), set(is_ws)]))])
}
fn w() -> Re {
    opt(s())
}
fn after_num(suffix: Re) -> Re {
    seq([num(), suffix])
}
fn range() -> Re {
    let h = || set(is_h);
    let q = || opt(lit("?"));
    alt([
        seq([h(), h(), h(), h(), h(), h()]),
        seq([h(), h(), h(), h(), h(), q()]),
        seq([h(), h(), h(), h(), q(), q()]),
        seq([h(), h(), h(), q(), q(), q()]),
        seq([h(), h(), q(), q(), q(), q()]),
        seq([h(), q(), q(), q(), q(), q()]),
        seq([lit("?"), q(), q(), q(), q(), q()]),
    ])
}
fn uni() -> Re {
    let h = || set(is_h);
    seq([h(), opt(h()), opt(h()), opt(h()), opt(h()), opt(h())])
}

/// The tokens in declaration order (= ordinal order), with their regexes.
pub(super) fn tokens() -> &'static [(u16, Re)] {
    use kind::*;
    static TOKENS: OnceLock<Vec<(u16, Re)>> = OnceLock::new();
    TOKENS.get_or_init(|| {
        let mut t: Vec<(u16, Re)> = vec![
            (COMMENT, comment()),
            (S, s()),
            (SCO, lit("/*")),
            (CDO, lit("<!--")),
            (CDC, lit("-->")),
            (INCLUDES, seq([w(), lit("~"), lit("=")])),
            (DASHMATCH, lit("|=")),
            (LBRACE, seq([w(), lit("{")])),
            (PLUS, seq([w(), lit("+")])),
            (MINUS, lit("-")),
            (GREATER, seq([w(), lit(">")])),
            (GREATEREQ, seq([w(), lit(">=")])),
            (COMMA, seq([w(), lit(",")])),
            (TILDE, seq([w(), lit("~")])),
            (TWOPIPES, seq([w(), lit("||")])),
            (AND, lit("and")),
            (OR, lit("or")),
            (ONLY, lit("only")),
            (NOT, lit("not")),
            (STRING, string()),
            (INVALID, invalid()),
            (IDENT, ident()),
            (HASHIDENT, seq([lit("#"), ident()])),
            (HASH, seq([lit("#"), name()])),
            (
                PROGID,
                seq([
                    lit("progid:DXImageTransform.Microsoft."),
                    plus(set(|c| c.is_ascii_alphabetic())),
                    plus(set(|c| c != ')')),
                    lit(")"),
                ]),
            ),
            (
                DASHED_IDENT,
                seq([lit("--"), opt(seq([nmstart(), star(nmchar())]))]),
            ),
            (RBRACE, lit("}")),
            (PREFIXMATCH, lit("^=")),
            (SUFFIXMATCH, lit("$=")),
            (SUBSTRINGMATCH, lit("*=")),
            (EQ, lit("=")),
            (SEMICOLON, lit(";")),
            (DIV, lit("/")),
            (LBRACKET, lit("[")),
            (RBRACKET, lit("]")),
            (ANY, lit("*")),
            (DOT, lit(".")),
            (RPAREN, lit(")")),
            (LPAREN, lit("(")),
            (COLON, lit(":")),
            (
                URL,
                seq([
                    lit("url("),
                    star(s()),
                    alt([string(), url_body()]),
                    star(s()),
                    lit(")"),
                ]),
            ),
            (
                RELFONTLENGTH,
                after_num(seq([
                    opt(lit("r")),
                    lits(["em", "ex", "cap", "ch", "ic", "lh"]),
                ])),
            ),
            (
                RELVIEWLENGTH,
                after_num(seq([
                    opt(lits(["s", "l", "d"])),
                    lits(["vw", "vh", "vi", "vb", "vmin", "vmax"]),
                ])),
            ),
            (
                ABSOLUTLENGTH,
                after_num(lits(["cm", "mm", "q", "in", "pt", "pc", "px"])),
            ),
            (FLEX, after_num(lit("fr"))),
            (ANGLE, after_num(lits(["deg", "grad", "rad", "turn"]))),
            (SPL, after_num(lit("db"))),
            (ST, after_num(lit("st"))),
            (TIME, after_num(lits(["ms", "s"]))),
            (FREQ, after_num(lits(["Hz", "kHz"]))),
            (RESOLUTION, after_num(lits(["dpi", "dpcm", "dppx", "x"]))),
            (AN, after_num(lit("n"))),
            (
                DIMEN_9,
                after_num(seq([nmstart(), star(nmchar()), lit("\\9")])),
            ),
            (DIMEN, after_num(seq([nmstart(), star(nmchar())]))),
            (PERCENTAGE, after_num(lit("%"))),
            (NUMBER, num()),
            (IMPORTANT_SYM, seq([lit("!"), star(w()), lit("important")])),
            (
                IMPORTANT_NOT,
                seq([lit("!"), star(w()), lit("ie"), opt(lits(["7", "9"]))]),
            ),
            (PSEUDOELEMENT_SYM, lit("::")),
            (CHARSET_SYM, lit("@charset")),
        ];
        let at_rules = [
            "@page",
            "@top-left-corner",
            "@top-left",
            "@top-center",
            "@top-right",
            "@top-right-corner",
            "@bottom-left-corner",
            "@bottom-left",
            "@bottom-center",
            "@bottom-right",
            "@bottom-right-corner",
            "@left-top",
            "@left-middle",
            "@left-bottom",
            "@right-top",
            "@right-middle",
            "@right-bottom",
            "@font-face",
            "@font-feature-values",
            "@font-palette-values",
            "@position-try",
            "@stylistic",
            "@historical-forms",
            "@styleset",
            "@character-variant",
            "@swash",
            "@ornaments",
            "@annotation",
            "@import",
            "@namespace",
            "@media",
            "@keyframes",
            "@preference",
            "@color-profile",
            "@counter",
            "@counter-style",
            "@layer",
            "@scope",
            "@phonetic-alphabet",
            "@supports",
            "@viewport",
        ];
        for (i, a) in at_rules.into_iter().enumerate() {
            t.push((PAGE_SYM + i as u16, lit(a)));
        }
        debug_assert_eq!(t.last().map(|x| x.0), Some(VIEWPORT_SYM));
        t.push((ATKEYWORD, seq([lit("@"), ident()])));
        t.push((
            UNICODERANGE,
            alt([
                seq([lit("U+"), range()]),
                seq([lit("U+"), uni(), lit("-"), uni()]),
            ]),
        ));
        let functions: [&[&'static str]; 29] = [
            &["lang("],
            &["dir("],
            &["is("],
            &["where("],
            &["has("],
            &["slotted("],
            &["host("],
            &["host-context("],
            &["nth-child("],
            &["nth-last-child("],
            &["nth-col("],
            &["nth-last-col("],
            &["nth-of-type("],
            &["nth-last-of-type("],
            &["not("],
            &["calc(", "-moz-calc(", "-webkit-calc("],
            &["min(", "max(", "hypot("],
            &[
                "sin(", "cos(", "tan(", "asin(", "acos(", "atan(", "sqrt(", "exp(", "abs(", "sign(",
            ],
            &["mod(", "rem(", "atan2(", "pow(", "log("],
            &["round("],
            &["clamp("],
            &["attr("],
            &["var("],
            &["env("],
            &["anchor("],
            &["anchor-size("],
            &["layer("],
            &["selector("],
            &["at-rule("],
        ];
        for (i, names) in functions.into_iter().enumerate() {
            let re = Re::Alt(names.iter().map(|n| lit(n)).collect());
            t.push((FUNCTIONLANG + i as u16, re));
        }
        t.push((FUNCTION, seq([ident(), lit("(")])));
        t.push((
            HTMLSTARTTAG,
            seq([
                lit("<"),
                opt(lit("!doctype")),
                star(s()),
                ident(),
                star(s()),
                star(seq([
                    ident(),
                    lit("="),
                    alt([ident(), string()]),
                    star(s()),
                ])),
                lit(">"),
            ]),
        ));
        t.push((
            HTMLENDTAG,
            seq([lit("</"), star(s()), ident(), star(s()), lit(">")]),
        ));
        for (i, l) in ["layer", "!", "$", "%", "&", "`", "?", "<", "|", "<="]
            .into_iter()
            .enumerate()
        {
            t.push((LAYER + i as u16, lit(l)));
        }
        t
    })
}
