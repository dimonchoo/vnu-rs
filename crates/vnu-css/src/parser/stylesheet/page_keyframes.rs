//! `@page`, its margin boxes, and `@keyframes`.

use super::{is_ident, is_page_margin};
use crate::atrules::{AtRule, AtRuleKeyframes, AtRulePage};
use crate::lexer::kind;
use crate::parser::{ErrKind, PErr, PResult, Parser, RawError};
use crate::values::{CssIdent, CssPercentage, CssValue};

impl Parser {
    pub(super) fn page(&mut self) -> PResult<()> {
        let old = self.at_rule.replace(AtRule::Page(AtRulePage::new()));
        let r = match self.page_body() {
            Err(PErr::Invalid(ie)) => {
                self.skip_statement()?;
                self.add_invalid_direct(ie);
                Ok(())
            }
            r => self.at_rule_catch(r),
        };
        self.at_rule = old;
        r
    }

    fn page_body(&mut self) -> PResult<()> {
        self.consume(kind::PAGE_SYM)?;
        self.s_star()?;
        if matches!(self.ntk()?, kind::COLON) || is_ident(self.ntk()?) {
            let mut rule = AtRulePage::new();
            let r = self.page_selector_list(&mut rule);
            self.at_rule = Some(AtRule::Page(rule));
            r?;
        }
        self.consume(kind::LBRACE)?;
        self.s_star()?;
        self.page_content()?;
        self.consume(kind::RBRACE)?;
        self.s_star()
    }

    fn page_content(&mut self) -> PResult<()> {
        self.declarations()?;
        while is_page_margin(self.ntk()?) {
            self.pref_at_rule()?;
            self.declarations()?;
        }
        Ok(())
    }

    /// `prefAtRule()`: a margin box.
    fn pref_at_rule(&mut self) -> PResult<()> {
        let old = self.at_rule.clone();
        let r = self.pref_at_rule_body();
        let r = self.at_rule_catch(r);
        self.at_rule = old;
        r
    }

    fn pref_at_rule_body(&mut self) -> PResult<()> {
        let k = self.ntk()?;
        if !is_page_margin(k) {
            return self.fail();
        }
        let n = self.consume(k)?;
        let image = self.image(n).to_string();
        let keyword = self.convert_ident(&image)?;
        let mut rule = AtRulePage::new();
        rule.set_keyword(keyword.get(1..).unwrap_or_default());
        self.at_rule = Some(AtRule::Page(rule));
        self.s_star()?;
        self.declaration_block()
    }

    /// One `ident (COLON ident)*` or `(COLON ident)+` page selector.
    fn page_selector(&mut self, rule: &mut AtRulePage) -> PResult<()> {
        let mut name = None;
        let k = self.ntk()?;
        if is_ident(k) {
            let n = self.ident()?;
            let image = self.image(n).to_string();
            name = Some(self.convert_ident(&image)?);
        } else if k != kind::COLON {
            return self.fail();
        }
        let mut pseudos: Option<Vec<String>> = None;
        while self.ntk()? == kind::COLON || (name.is_none() && pseudos.is_none()) {
            self.consume(kind::COLON)?;
            let p = self.ident()?;
            let image = self.image(p).to_string();
            let p = format!(":{}", self.convert_ident(&image)?);
            pseudos.get_or_insert_with(Vec::new).push(p);
        }
        rule.add_selector(name.as_deref(), pseudos)?;
        self.s_star()
    }

    fn page_selector_list(&mut self, rule: &mut AtRulePage) -> PResult<()> {
        self.page_selector(rule)?;
        while self.ntk()? == kind::COMMA {
            self.consume(kind::COMMA)?;
            self.s_star()?;
            self.page_selector(rule)?;
        }
        Ok(())
    }

    // ---- @keyframes -----------------------------------------------------

    /// `keyframe_selector()`: `false` when the selector was not valid.
    fn keyframe_selector(&mut self) -> PResult<bool> {
        let start = self.token;
        match self.keyframe_selector_body() {
            Ok(()) => Ok(true),
            Err(PErr::Invalid(ie)) if !ie.is_java_runtime() => {
                self.add_invalid_direct(ie);
                self.eat_keyframe_selector()?;
                Ok(false)
            }
            Err(e) if e.is_parse() => {
                let t = self.get_token(1)?;
                if self.token == start && self.kind(t) == kind::LBRACE {
                    self.add_keyframe_parse_error(t);
                }
                self.eat_keyframe_selector()?;
                self.valid_selector = true;
                Ok(false)
            }
            Err(e) => Err(e),
        }
    }

    /// `addParseError(e, ...)` for a `{` where a selector starts after a
    /// comma: a `CssErrorToken` has no position, so line 0 (v.Nu shows it
    /// only when the text starts with a newline), with the message JavaCC
    /// builds. Other failures are not ported.
    fn add_keyframe_parse_error(&mut self, t: usize) {
        let tok = &self.slots[t].tok;
        let mut message = format!(
            "Encountered \" <LBRACE> \"{} \"\" at line {}, column {}.\nWas expecting one of:\n    ",
            add_escapes(&tok.image),
            tok.begin_line,
            tok.begin_column
        );
        for expected in [
            "<S>",
            "<PLUS>",
            "\"-\"",
            "\"and\"",
            "\"or\"",
            "\"only\"",
            "\"not\"",
            "<IDENT>",
            "<PERCENTAGE>",
        ] {
            message.push_str(expected);
            message.push_str(" ...\n    ");
        }
        self.errors.push(RawError {
            begin_line: 0,
            begin_column: 0,
            end_line: 0,
            end_column: 0,
            kind: ErrKind::Direct(Some(message)),
        });
    }

    /// Eat the tokens up to a `,`, a `{` or the end.
    fn eat_keyframe_selector(&mut self) -> PResult<()> {
        let mut t = self.get_token(1)?;
        while !matches!(self.kind(t), kind::COMMA | kind::LBRACE | kind::EOF) {
            self.get_next_token()?;
            t = self.get_token(1)?;
        }
        Ok(())
    }

    fn keyframe_selector_body(&mut self) -> PResult<()> {
        let k = self.ntk()?;
        if is_ident(k) {
            let n = self.ident()?;
            let image = self.image(n).to_string();
            let mut ident = CssIdent::new();
            ident.set(&self.convert_ident(&image)?, &self.ac);
            AtRuleKeyframes::check_selector_value(&CssValue::Ident(ident), &self.ac)?;
        } else if matches!(k, kind::PLUS | kind::MINUS | kind::PERCENTAGE) {
            let mut op = String::new();
            if matches!(k, kind::PLUS | kind::MINUS) {
                let o = self.consume(k)?;
                op.push_str(self.image(o));
            }
            let n = self.consume(kind::PERCENTAGE)?;
            op.push_str(self.image(n));
            let mut p = CssPercentage::new();
            p.set(&op, &self.ac)?;
            AtRuleKeyframes::check_selector_value(&CssValue::Percentage(p), &self.ac)?;
        } else {
            return self.fail();
        }
        self.s_star()
    }

    pub(in crate::parser) fn keyframes(&mut self) -> PResult<()> {
        let old = self
            .at_rule
            .replace(AtRule::Keyframes(AtRuleKeyframes::new(Some("-internal-"))));
        let r = self.keyframes_body();
        let r = self.opened_at_rule_catch(r, true);
        self.at_rule = old;
        r
    }

    fn keyframes_body(&mut self) -> PResult<()> {
        self.consume(kind::KEYFRAMES_SYM)?;
        self.s_plus()?;
        let k = self.ntk()?;
        let n = if is_ident(k) {
            self.ident()?
        } else if k == kind::STRING {
            self.consume(kind::STRING)?
        } else {
            return self.fail();
        };
        let image = self.image(n).to_string();
        let name = self.convert_ident(&image)?;
        if let Some(AtRule::Keyframes(rule)) = &mut self.at_rule
            && let Err(e) = rule.set_name(Some(&name))
        {
            self.add_error(PErr::Invalid(e));
        }
        self.s_star()?;
        self.consume(kind::LBRACE)?;
        self.s_star()?;
        loop {
            let k = self.ntk()?;
            if !(is_ident(k) || matches!(k, kind::PLUS | kind::MINUS | kind::PERCENTAGE)) {
                break;
            }
            let mut valid = self.keyframe_selector()?;
            while self.ntk()? == kind::COMMA {
                self.consume(kind::COMMA)?;
                self.s_star()?;
                valid |= self.keyframe_selector()?;
            }
            self.declaration_block()?;
            // `validSelector = (sl.size() != 0)`: with no valid selector, the
            // next block's declarations are skipped.
            self.valid_selector = valid;
        }
        self.consume(kind::RBRACE)?;
        self.s_star()
    }
}

/// JavaCC's `ParseException.add_escapes`.
fn add_escapes(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '\u{8}' => out.push_str("\\b"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\u{c}' => out.push_str("\\f"),
            '\r' => out.push_str("\\r"),
            '"' => out.push_str("\\\""),
            '\'' => out.push_str("\\'"),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 || (c as u32) > 0x7e => {
                // A UTF-16 code unit each, as `\uXXXX`.
                let mut buf = [0u16; 2];
                for unit in c.encode_utf16(&mut buf) {
                    out.push_str(&format!("\\u{unit:04x}"));
                }
            }
            c => out.push(c),
        }
    }
    out
}
