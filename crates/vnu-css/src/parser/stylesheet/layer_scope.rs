//! `@layer`, `@scope`, `@preference` and `@phonetic-alphabet`.

use super::is_ident;
use crate::atrules::{AtRule, AtRuleLayer, AtRulePhoneticAlphabet, AtRulePreference, AtRuleScope};
use crate::lexer::kind;
use crate::parser::{PErr, PResult, Parser};

impl Parser {
    /// `layerident()`.
    pub(in crate::parser) fn layerident(&mut self) -> PResult<String> {
        let n = self.ident()?;
        let image = self.image(n).to_string();
        let mut sb = self.convert_ident(&image)?;
        while self.ntk()? == kind::DOT {
            self.consume(kind::DOT)?;
            let n = self.ident()?;
            let image = self.image(n).to_string();
            sb.push('.');
            sb.push_str(&self.convert_ident(&image)?);
        }
        self.s_star()?;
        Ok(sb)
    }

    pub(in crate::parser) fn layer(&mut self) -> PResult<()> {
        let old = self.at_rule.replace(AtRule::Layer(AtRuleLayer::new()));
        let r = self.layer_body();
        let r = self.at_rule_catch(r);
        self.at_rule = old;
        r
    }

    fn layer_body(&mut self) -> PResult<()> {
        self.consume(kind::LAYER_SYM)?;
        self.s_star()?;
        let mut rule = AtRuleLayer::new();
        if self.jj2(i32::MAX, Parser::jj_3_6)? {
            rule.add_layer_name(&self.layerident()?);
            while self.ntk()? == kind::COMMA {
                self.consume(kind::COMMA)?;
                self.s_star()?;
                rule.add_layer_name(&self.layerident()?);
            }
            self.consume(kind::SEMICOLON)?;
        } else {
            let k = self.ntk()?;
            if !(k == kind::LBRACE || is_ident(k)) {
                return self.fail();
            }
            if is_ident(k) {
                rule.set_name(Some(&self.layerident()?));
            }
            self.at_rule = Some(AtRule::Layer(rule));
            self.consume(kind::LBRACE)?;
            self.s_star()?;
            self.group_rule_body()?;
            self.consume(kind::RBRACE)?;
        }
        self.s_star()
    }

    /// `scope()`. The scope boundary checks and the resolution of the
    /// nested selectors are not ported.
    pub(in crate::parser) fn scope(&mut self) -> PResult<()> {
        let old = self.at_rule.replace(AtRule::Scope(AtRuleScope::new()));
        let outer_scope_body = self.in_scope_body;
        let r = match self.scope_body() {
            Err(e) if e.is_parse() => self.recover(e),
            Err(PErr::TokenMgr(m)) => self.recover(PErr::Parse(Some(m))),
            r => r,
        };
        self.in_scope_body = outer_scope_body;
        self.at_rule = old;
        r
    }

    fn scope_body(&mut self) -> PResult<()> {
        self.consume(kind::SCOPE_SYM)?;
        self.s_star()?;
        if self.ntk()? == kind::LPAREN {
            self.consume(kind::LPAREN)?;
            self.s_star()?;
            self.selector_list()?;
            self.s_star()?;
            self.consume(kind::RPAREN)?;
            self.s_star()?;
        }
        if self.ntk()? == kind::IDENT {
            let n = self.consume(kind::IDENT)?;
            if !self.image(n).eq_ignore_ascii_case("to") {
                return Err(Parser::parse_msg("generator.unrecognize"));
            }
            self.s_star()?;
            self.consume(kind::LPAREN)?;
            self.s_star()?;
            self.selector_list()?;
            self.s_star()?;
            self.consume(kind::RPAREN)?;
            self.s_star()?;
        }
        self.consume(kind::LBRACE)?;
        self.at_rule = Some(AtRule::Scope(AtRuleScope::new()));
        self.s_star()?;
        self.nested_declarations(true)?;
        self.consume(kind::RBRACE)?;
        self.s_star()
    }

    pub(super) fn preference(&mut self) -> PResult<()> {
        let old = self
            .at_rule
            .replace(AtRule::Preference(AtRulePreference::new()));
        let r = (|| {
            self.consume(kind::PREF_SYM)?;
            self.s_star()?;
            self.declaration_block()
        })();
        let r = self.at_rule_catch(r);
        self.at_rule = old;
        r
    }

    pub(super) fn phonetic_alphabet(&mut self) -> PResult<()> {
        let old = self
            .at_rule
            .replace(AtRule::PhoneticAlphabet(AtRulePhoneticAlphabet::new()));
        let r = (|| {
            self.consume(kind::PHONETIC_ALPHABET_SYM)?;
            self.s_star()?;
            let n = self.consume(kind::STRING)?;
            self.s_star()?;
            self.consume(kind::SEMICOLON)?;
            let image = self.image(n).to_string();
            let alphabet = self.convert_ident(&image)?;
            if let Some(AtRule::PhoneticAlphabet(rule)) = &mut self.at_rule {
                rule.add_alphabet(&alphabet);
            }
            Ok(())
        })();
        let r = self.at_rule_catch(r);
        self.at_rule = old;
        r
    }
}
