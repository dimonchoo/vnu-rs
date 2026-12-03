//! `@supports`.

use super::{is_at_rule_start, is_page_margin};
use crate::atrules::supports::SupportsFeature;
use crate::atrules::{AtRule, AtRuleSupports};
use crate::lexer::kind;
use crate::parser::{PResult, Parser};

impl Parser {
    pub(in crate::parser) fn supports(&mut self) -> PResult<()> {
        let old = self
            .at_rule
            .replace(AtRule::Supports(AtRuleSupports::new()));
        let r = match self.supports_body() {
            Err(e) if e.is_parse() => self.recover(e),
            r => r,
        };
        self.at_rule = old;
        r
    }

    fn supports_body(&mut self) -> PResult<()> {
        self.consume(kind::SUPPORTS_SYM)?;
        self.s_star()?;
        let sf = self.supports_condition()?;
        let mut rule = AtRuleSupports::new();
        rule.add_feature(sf);
        self.at_rule = Some(AtRule::Supports(rule));
        self.consume(kind::LBRACE)?;
        self.s_star()?;
        self.group_rule_body()?;
        self.consume(kind::RBRACE)?;
        self.s_star()
    }

    pub(in crate::parser) fn supports_condition(&mut self) -> PResult<SupportsFeature> {
        match self.ntk()? {
            kind::NOT => {
                self.consume(kind::NOT)?;
                self.s_plus()?;
                let mut nf = self.supports_condition_in_parens()?;
                nf.set_not(true);
                Ok(nf)
            }
            kind::LPAREN | kind::FUNCTIONSELECTOR | kind::FUNCTIONATRULE | kind::FUNCTION => {
                let nf = self.supports_condition_in_parens()?;
                let k = self.ntk()?;
                if !matches!(k, kind::AND | kind::OR) {
                    return Ok(nf);
                }
                let mut f = SupportsFeature::new();
                f.add_feature(nf);
                loop {
                    self.consume(k)?;
                    self.s_plus()?;
                    let mut mf = self.supports_condition_in_parens()?;
                    if k == kind::AND {
                        mf.set_and(true);
                    } else {
                        mf.set_or(true);
                    }
                    f.add_feature(mf);
                    if self.ntk()? != k {
                        return Ok(f);
                    }
                }
            }
            _ => self.fail(),
        }
    }

    /// `at_keyword()`.
    fn at_keyword(&mut self) -> PResult<String> {
        let k = self.ntk()?;
        let ok = is_page_margin(k)
            || is_at_rule_start(k)
            || matches!(
                k,
                kind::STYLISTIC_SYM
                    | kind::HISTORICAL_FORMS_SYM
                    | kind::STYLESET_SYM
                    | kind::CHARACTER_VARIANT_SYM
                    | kind::SWASH_SYM
                    | kind::ORNAMENTS_SYM
                    | kind::ANNOTATION_SYM
                    | kind::IMPORT_SYM
                    | kind::NAMESPACE_SYM
                    | kind::A_COUNTER
            );
        if !ok {
            return self.fail();
        }
        let t = self.consume(k)?;
        let image = self.image(t).to_string();
        self.convert_ident(&image)
    }

    fn supports_condition_in_parens(&mut self) -> PResult<SupportsFeature> {
        let mut f = SupportsFeature::new();
        match self.ntk()? {
            kind::LPAREN => {
                self.consume(kind::LPAREN)?;
                self.s_star()?;
                if self.jj2(3, Parser::jj_3_5)? {
                    let nf = self.supports_condition()?;
                    f.add_feature(nf);
                } else {
                    match self.ntk()? {
                        kind::PLUS
                        | kind::GREATER
                        | kind::COMMA
                        | kind::TILDE
                        | kind::AND
                        | kind::OR
                        | kind::ONLY
                        | kind::NOT
                        | kind::IDENT
                        | kind::HASHIDENT
                        | kind::DASHED_IDENT
                        | kind::EQ
                        | kind::DIV
                        | kind::LBRACKET
                        | kind::RBRACKET
                        | kind::ANY
                        | kind::DOT
                        | kind::RPAREN
                        | kind::LPAREN
                        | kind::COLON
                        | kind::ATKEYWORD
                        | 165..=172 => {
                            self.declaration()?;
                        }
                        kind::FUNCTIONSELECTOR | kind::FUNCTIONATRULE | kind::FUNCTION => {
                            self.supports_function(&mut f)?;
                        }
                        _ => return self.fail(),
                    }
                }
                self.consume(kind::RPAREN)?;
                self.s_star()?;
                Ok(f)
            }
            kind::FUNCTIONSELECTOR | kind::FUNCTIONATRULE | kind::FUNCTION => {
                self.supports_function(&mut f)?;
                Ok(f)
            }
            _ => self.fail(),
        }
    }

    /// The `selector(...)`, `at-rule(...)` and other function branches of
    /// `supports_condition_in_parens`.
    fn supports_function(&mut self, f: &mut SupportsFeature) -> PResult<()> {
        match self.ntk()? {
            kind::FUNCTIONSELECTOR => {
                self.consume(kind::FUNCTIONSELECTOR)?;
                self.complex_selector(None)?;
                self.consume(kind::RPAREN)?;
                self.s_star()
            }
            kind::FUNCTIONATRULE => {
                self.consume(kind::FUNCTIONATRULE)?;
                self.s_star()?;
                let atrule = self.at_keyword()?;
                self.s_star()?;
                self.consume(kind::RPAREN)?;
                f.set_at_rule(&atrule);
                self.s_star()
            }
            _ => {
                let v = self.function()?;
                f.set_value(&self.ac, &v)?;
                self.s_star()
            }
        }
    }
}
