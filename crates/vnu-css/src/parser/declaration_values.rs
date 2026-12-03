//! The value productions of `CssParser.jj`: `operator`, `expr`, `mediaexpr`,
//! `term`, `mediaterm`, `ratio` and `hashident`, with the `setValue` helper
//! for a token (`set_value_token`). `function` and `add_func_value` are in
//! `declaration_functions.rs`.
//!
//! v.Nu runs the parser with `treatVendorExtensionsAsWarnings` and
//! `treatCssHacksAsWarnings` set, so the hack and vendor branches take the
//! warning side; warnings are not reported.
//!
// CONTRACT: `term` and `hashident` return `PResult<()>` (void in Java);
// `hashident` takes the expression like Java. `ratio(exp, op)`.
// `add_func_value(exp, v, token)` has no operator: Java's `setValue` ignores
// it when `n == null`. `function()` returns `Err(PErr::Runtime(None))` where
// Java returns `null` for `atsc-rgba(` outside `@media atsc-tv` (the caller's
// `setValue` then throws a `NullPointerException`), and where `getAtRule()`
// is `null`. `operator(exp)` (jj 2567) is ported here too.

use super::{PErr, PResult, Parser, Slot};
use crate::lexer::{Token, kind};
use crate::util::ApplContext;
use crate::values::{
    CssAngle, CssBracket, CssDashedIdent, CssExpression, CssFlexibleLength, CssFrequency,
    CssHashIdent, CssIdent, CssLength, CssNumber, CssPercentage, CssRatio, CssResolution,
    CssSemitone, CssString, CssSwitch, CssTime, CssURL, CssUnicodeRange, CssValue, CssVolume,
    operator,
};

/// The kinds `term` (and so `expr`) can start with.
pub(super) fn is_term_start(k: u16) -> bool {
    matches!(
        k,
        kind::PLUS
            | kind::MINUS
            | kind::AND
            | kind::OR
            | kind::ONLY
            | kind::NOT
            | kind::STRING
            | kind::IDENT
            | kind::HASHIDENT
            | kind::HASH
            | kind::PROGID
            | kind::DASHED_IDENT
            | kind::DIV
            | kind::LBRACKET
            | kind::RBRACKET
            | kind::URL
            | kind::RELFONTLENGTH
            | kind::RELVIEWLENGTH
            | kind::ABSOLUTLENGTH
            | kind::FLEX
            | kind::ANGLE
            | kind::SPL
            | kind::ST
            | kind::TIME
            | kind::FREQ
            | kind::RESOLUTION
            | kind::DIMEN_9
            | kind::DIMEN
            | kind::PERCENTAGE
            | kind::NUMBER
            | kind::IMPORTANT_NOT
            | kind::UNICODERANGE
            | kind::FUNCTIONCALC
            | kind::FUNCTIONMATHN
            | kind::FUNCTIONMATH1
            | kind::FUNCTIONMATH2
            | kind::FUNCTIONROUND
            | kind::FUNCTIONCLAMP
            | kind::FUNCTIONATTR
            | kind::FUNCTIONVAR
            | kind::FUNCTIONENV
            | kind::FUNCTIONANCHOR
            | kind::FUNCTIONANCHORSIZE
            | kind::FUNCTION
    )
}

/// The numeric kinds `term` and `mediaterm` share, after the unary operator.
fn is_numeric(k: u16) -> bool {
    matches!(
        k,
        kind::RELFONTLENGTH
            | kind::RELVIEWLENGTH
            | kind::ABSOLUTLENGTH
            | kind::FLEX
            | kind::ANGLE
            | kind::SPL
            | kind::ST
            | kind::TIME
            | kind::FREQ
            | kind::RESOLUTION
            | kind::DIMEN_9
            | kind::DIMEN
            | kind::PERCENTAGE
            | kind::NUMBER
            | kind::IMPORTANT_NOT
    )
}

/// The `new CssX()` that goes with a `setValue(..., token)` call, set to `s`.
fn new_value(token: u16, s: &str, ac: &ApplContext) -> PResult<CssValue> {
    Ok(match token {
        kind::NUMBER => {
            let mut v = CssNumber::new();
            v.set(s, ac)?;
            v.into()
        }
        kind::PERCENTAGE => {
            let mut v = CssPercentage::new();
            v.set(s, ac)?;
            v.into()
        }
        kind::RELFONTLENGTH | kind::RELVIEWLENGTH | kind::ABSOLUTLENGTH => {
            let mut v = CssLength::new();
            v.set(s, ac)?;
            v.into()
        }
        kind::FLEX => {
            let mut v = CssFlexibleLength::new();
            v.set(s, ac)?;
            v.into()
        }
        kind::ANGLE => {
            let mut v = CssAngle::new();
            v.set(s, ac)?;
            v.into()
        }
        kind::TIME => {
            let mut v = CssTime::new();
            v.set(s, ac)?;
            v.into()
        }
        kind::FREQ => {
            let mut v = CssFrequency::new();
            v.set(s, ac)?;
            v.into()
        }
        kind::RESOLUTION => {
            let mut v = CssResolution::new();
            v.set(s, ac)?;
            v.into()
        }
        kind::ST => {
            let mut v = CssSemitone::new();
            v.set(s, ac)?;
            v.into()
        }
        kind::SPL => {
            let mut v = CssVolume::new();
            v.set(s, ac)?;
            v.into()
        }
        kind::STRING => {
            let mut v = CssString::new();
            v.set(s, ac);
            v.into()
        }
        kind::DIV => {
            let mut v = CssSwitch::new();
            v.set(s, ac)?;
            v.into()
        }
        kind::RBRACKET => {
            let mut v = CssBracket::new();
            v.set(s, ac)?;
            v.into()
        }
        kind::IDENT => {
            let mut v = CssIdent::new();
            v.set(s, ac);
            v.into()
        }
        kind::DASHED_IDENT => {
            let mut v = CssDashedIdent::new();
            v.set(s, ac);
            v.into()
        }
        kind::HASH => {
            let mut v = CssHashIdent::new();
            v.set(s, ac);
            v.into()
        }
        kind::UNICODERANGE => {
            let mut v = CssUnicodeRange::new();
            v.set(s, ac);
            v.into()
        }
        _ => return Err(PErr::Runtime(None)),
    })
}

/// `addOperator(operator, value)`.
pub(super) fn add_operator(op: char, value: &str) -> String {
    if op == ' ' {
        value.to_string()
    } else {
        format!("{op}{value}")
    }
}

/// `Util.strip(s)`: `s` without its white space.
fn strip(s: &str) -> String {
    s.chars().filter(|c| !is_java_whitespace(*c)).collect()
}

/// `Character.isWhitespace(c)`.
fn is_java_whitespace(c: char) -> bool {
    matches!(c, '\u{9}'..='\u{d}' | '\u{1c}'..='\u{1f}')
        || (c.is_whitespace() && !matches!(c, '\u{a0}' | '\u{2007}' | '\u{202f}'))
}

impl Parser {
    /// `setValue(v, expr, operator, n, token)` with a token `n`: `token`
    /// picks the value class, `n`'s own kind how its image is read.
    pub(super) fn set_value_token(
        &mut self,
        exp: &mut CssExpression,
        op: char,
        tok: usize,
        token: u16,
    ) -> PResult<()> {
        let image = self.image(tok).to_string();
        let n_kind = self.kind(tok);
        self.set_value_image(exp, op, &image, n_kind, token)
    }

    /// The `n != null` half of `setValue`, on the image and kind of `n`.
    fn set_value_image(
        &mut self,
        exp: &mut CssExpression,
        op: char,
        image: &str,
        n_kind: u16,
        token: u16,
    ) -> PResult<()> {
        let val = add_operator(op, image);
        let v = if n_kind == kind::IDENT {
            let s = self.convert_ident(&val)?;
            if s.starts_with('-') {
                exp.mark_vendor_extension();
            }
            if token == kind::IDENT {
                CssIdent::get_ident(&s).into()
            } else {
                new_value(token, &s, &self.ac)?
            }
        } else {
            new_value(token, &val, &self.ac)?
        };
        exp.add_value(v);
        Ok(())
    }

    /// `operator(expr)`.
    pub(super) fn operator(&mut self, exp: &mut CssExpression) -> PResult<()> {
        if self.ntk()? == kind::COMMA {
            self.consume(kind::COMMA)?;
            if exp.get_count() > 0 {
                exp.set_operator(operator::COMMA);
            }
            self.s_star()?;
        }
        Ok(())
    }

    /// `ratio(exp, operator)`.
    pub(super) fn ratio(&mut self, exp: &mut CssExpression, op: char) -> PResult<()> {
        let w = self.consume(kind::NUMBER)?;
        self.s_star()?;
        self.consume(kind::DIV)?;
        self.s_star()?;
        let h = self.consume(kind::NUMBER)?;
        let image = format!("{}/{}", self.image(w), self.image(h));
        let mut v = CssRatio::new();
        v.set(&add_operator(op, &image), &self.ac)?;
        exp.add_value(v);
        Ok(())
    }

    /// `expr()`.
    pub(super) fn expr(&mut self) -> PResult<CssExpression> {
        let mut values = CssExpression::new();
        match self.expr_body(&mut values) {
            // `catch (WarningParamException e)`: a warning, not shown.
            Ok(()) | Err(PErr::Warning) => Ok(values),
            Err(e) => Err(e),
        }
    }

    fn expr_body(&mut self, values: &mut CssExpression) -> PResult<()> {
        self.term(values)?;
        while self.jj2(2, Parser::jj_3_24)? {
            self.operator(values)?;
            self.term(values)?;
        }
        Ok(())
    }

    /// `mediaexpr()`.
    pub(super) fn mediaexpr(&mut self) -> PResult<CssExpression> {
        let mut values = CssExpression::new();
        self.mediaterm(&mut values)?;
        while self.jj2(2, Parser::jj_3_26)? {
            self.operator(&mut values)?;
            self.mediaterm(&mut values)?;
        }
        Ok(values)
    }

    /// The `DIMEN` branch of `term` / `mediaterm`.
    fn dimen(&mut self, exp: &mut CssExpression, n: usize) {
        let dimen = self.image(n).trim().to_string();
        if dimen == "0\\0" {
            // treatCssHacksAsWarnings: a "css-hack" warning.
            exp.mark_css_hack();
        } else {
            self.add_error(Parser::parse_msg("parser.unknown-dimension"));
        }
    }

    /// The ident branch of `term` / `mediaterm`: the "missing semicolon"
    /// recovery when a `:` follows.
    fn term_ident(&mut self, exp: &mut CssExpression, op: char) -> PResult<()> {
        let n = self.ident()?;
        let t = self.get_token(1)?;
        if self.kind(t) == kind::COLON {
            let image = self.image_or_null(n);
            let msg = crate::util::messages::get_string_with("parser.semi-colon", &[&image]);
            self.add_error(PErr::Parse(Some(msg)));
            self.slots.push(Slot {
                tok: Token {
                    kind: kind::SEMICOLON,
                    image: ";".to_string(),
                    begin_line: 0,
                    begin_column: 0,
                    end_line: 0,
                    end_column: 0,
                    special: Vec::new(),
                },
                null_image: false,
                next: None,
            });
            let semicolon = self.slots.len() - 1;
            self.reject_token(semicolon);
            Ok(())
        } else {
            self.set_value_token(exp, op, n, kind::IDENT)
        }
    }

    /// `term(exp)`.
    pub(super) fn term(&mut self, exp: &mut CssExpression) -> PResult<()> {
        let mut op = ' ';
        let k = self.ntk()?;
        if matches!(k, kind::PLUS | kind::MINUS | kind::PROGID) || is_numeric(k) {
            if matches!(self.ntk()?, kind::PLUS | kind::MINUS) {
                op = self.unary_operator()?;
            }
            let k = self.ntk()?;
            match k {
                kind::DIMEN => {
                    let n = self.consume(k)?;
                    self.dimen(exp, n);
                }
                kind::PROGID => {
                    self.consume(k)?;
                    // treatVendorExtensionsAsWarnings.
                    return Err(PErr::Warning);
                }
                kind::IMPORTANT_NOT => {
                    self.consume(k)?;
                    // treatCssHacksAsWarnings.
                    return Err(PErr::Warning);
                }
                kind::DIMEN_9 => {
                    self.consume(k)?;
                    // treatCssHacksAsWarnings: a "css-hack" warning.
                    exp.mark_css_hack();
                }
                _ if is_numeric(k) => {
                    let n = self.consume(k)?;
                    self.set_value_token(exp, op, n, k)?;
                }
                _ => return self.fail(),
            }
        } else if is_term_start(k) {
            self.term_rest(exp, op, k)?;
        } else {
            return self.fail();
        }
        while self.jj2(2, Parser::jj_3_27)? {
            self.consume(kind::S)?;
        }
        Ok(())
    }

    /// The non-numeric choices of `term`.
    fn term_rest(&mut self, exp: &mut CssExpression, op: char, k: u16) -> PResult<()> {
        match k {
            kind::FUNCTIONCALC => {
                let func = self.mathcalc()?;
                self.add_func_value(exp, func, kind::FUNCTIONCALC)
            }
            kind::FUNCTIONMATHN
            | kind::FUNCTIONMATH1
            | kind::FUNCTIONMATH2
            | kind::FUNCTIONROUND => {
                let func = self.mathfunction()?;
                self.add_func_value(exp, func, kind::FUNCTION)
            }
            kind::FUNCTIONCLAMP => {
                let func = self.mathclamp()?;
                self.add_func_value(exp, func, kind::FUNCTION)
            }
            kind::FUNCTIONATTR => {
                let func = self.attr()?;
                self.add_func_value(exp, func, kind::FUNCTION)
            }
            kind::FUNCTIONVAR => {
                let func = self.functionvar()?;
                self.add_func_value(exp, func, kind::FUNCTIONVAR)
            }
            kind::FUNCTIONENV => {
                let func = self.functionenv()?;
                self.add_func_value(exp, func, kind::FUNCTIONENV)
            }
            kind::FUNCTIONANCHOR | kind::FUNCTIONANCHORSIZE => {
                let func = self.functionanchor()?;
                self.add_func_value(exp, func, kind::FUNCTIONANCHOR)
            }
            kind::FUNCTION => {
                let func = self.function()?;
                self.add_func_value(exp, func, kind::FUNCTION)
            }
            kind::STRING | kind::DIV => {
                let n = self.consume(k)?;
                self.set_value_token(exp, op, n, k)
            }
            kind::LBRACKET | kind::RBRACKET => {
                let n = self.consume(k)?;
                self.set_value_token(exp, op, n, kind::RBRACKET)
            }
            kind::AND | kind::OR | kind::ONLY | kind::NOT | kind::IDENT => self.term_ident(exp, op),
            kind::DASHED_IDENT => {
                let n = self.consume(k)?;
                self.set_value_token(exp, op, n, kind::DASHED_IDENT)
            }
            kind::HASHIDENT | kind::HASH => self.hashident(exp),
            kind::URL => self.url_value(exp),
            kind::UNICODERANGE => {
                let n = self.consume(k)?;
                self.set_value_token(exp, op, n, kind::UNICODERANGE)
            }
            _ => self.fail(),
        }
    }

    /// The `URL` branch of `term` / `mediaterm` (no operator).
    fn url_value(&mut self, exp: &mut CssExpression) -> PResult<()> {
        let n = self.consume(kind::URL)?;
        let image = self.image(n).to_string();
        let mut u = CssURL::new();
        u.set(&image, &self.ac, Some(&self.ac.fake_url))?;
        exp.add_value(u);
        Ok(())
    }

    /// `mediaterm(exp)`.
    pub(super) fn mediaterm(&mut self, exp: &mut CssExpression) -> PResult<()> {
        let mut op = ' ';
        let k = self.ntk()?;
        let mathish = matches!(
            k,
            kind::FUNCTIONCALC
                | kind::FUNCTIONMATHN
                | kind::FUNCTIONMATH1
                | kind::FUNCTIONMATH2
                | kind::FUNCTIONROUND
                | kind::FUNCTIONCLAMP
                | kind::FUNCTION
        );
        if matches!(k, kind::PLUS | kind::MINUS) || is_numeric(k) || mathish {
            if matches!(self.ntk()?, kind::PLUS | kind::MINUS) {
                op = self.unary_operator()?;
            }
            let k = self.ntk()?;
            match k {
                kind::NUMBER => {
                    if self.jj2(i32::MAX, Parser::jj_3_28)? {
                        self.ratio(exp, op)?;
                    } else {
                        let n = self.consume(kind::NUMBER)?;
                        self.set_value_token(exp, op, n, kind::NUMBER)?;
                    }
                }
                kind::DIMEN => {
                    let n = self.consume(k)?;
                    self.dimen(exp, n);
                }
                kind::IMPORTANT_NOT => {
                    self.consume(k)?;
                    // treatCssHacksAsWarnings.
                    return Err(PErr::Warning);
                }
                kind::DIMEN_9 => {
                    self.consume(k)?;
                    // treatCssHacksAsWarnings: a "css-hack" warning.
                    exp.mark_css_hack();
                }
                kind::FUNCTION => {
                    let func = self.function()?;
                    self.add_func_value(exp, func, kind::FUNCTION)?;
                }
                kind::FUNCTIONCALC => {
                    let func = self.mathcalc()?;
                    self.add_func_value(exp, func, kind::FUNCTIONCALC)?;
                }
                kind::FUNCTIONMATHN
                | kind::FUNCTIONMATH1
                | kind::FUNCTIONMATH2
                | kind::FUNCTIONROUND => {
                    let func = self.mathfunction()?;
                    self.add_func_value(exp, func, kind::FUNCTION)?;
                }
                kind::FUNCTIONCLAMP => {
                    let func = self.mathclamp()?;
                    self.add_func_value(exp, func, kind::FUNCTION)?;
                }
                _ if is_numeric(k) => {
                    let n = self.consume(k)?;
                    self.set_value_token(exp, op, n, k)?;
                }
                _ => return self.fail(),
            }
        } else {
            match k {
                kind::STRING => {
                    let n = self.consume(k)?;
                    self.set_value_token(exp, op, n, kind::STRING)?;
                }
                kind::AND | kind::OR | kind::ONLY | kind::NOT | kind::IDENT => {
                    self.term_ident(exp, op)?;
                }
                kind::HASHIDENT | kind::HASH => self.hashident(exp)?,
                kind::URL => self.url_value(exp)?,
                kind::UNICODERANGE => {
                    let n = self.consume(k)?;
                    self.set_value_token(exp, op, n, kind::UNICODERANGE)?;
                }
                _ => return self.fail(),
            }
        }
        self.s_star()
    }

    /// `hashident(exp)`.
    pub(super) fn hashident(&mut self, exp: &mut CssExpression) -> PResult<()> {
        let k = self.ntk()?;
        let n = match k {
            kind::HASHIDENT | kind::HASH => self.consume(k)?,
            _ => return self.fail(),
        };
        let image = strip(self.image(n));
        let n_kind = self.kind(n);
        self.set_value_image(exp, ' ', &image, n_kind, kind::HASH)
    }
}
