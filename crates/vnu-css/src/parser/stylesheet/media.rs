//! `@media`: `media`, the media queries and conditions, and `mediarange`.

use crate::atrules::media::create_media_feature;
use crate::atrules::{AtRule, AtRuleMedia};
use crate::lexer::kind;
use crate::parser::{ErrKind, PErr, PResult, Parser, RawError};
use crate::util::InvalidParam;
use crate::values::{CssComparator, CssExpression};

/// The kinds `mediaexpr()` starts with, in `mediarange`.
fn is_mediaexpr_start(k: u16) -> bool {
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
            | kind::FUNCTION
    )
}

/// `>`, `>=`, `=`, `<` and `<=`.
fn is_comparator(k: u16) -> bool {
    matches!(
        k,
        kind::GREATER | kind::GREATEREQ | kind::EQ | kind::LESS | kind::LESSEQ
    )
}

impl Parser {
    /// `media()`: its `finally` returns, which swallows every exception.
    pub(in crate::parser) fn media(&mut self) -> PResult<()> {
        let old = self.at_rule.replace(AtRule::Media(AtRuleMedia::new()));
        if let Err(e) = self.media_body()
            && e.is_parse()
        {
            // `addError(e, skipStatement())`: when the skip throws,
            // `addError` never runs and the `finally` swallows the throw.
            if self.skip_statement().is_ok() {
                self.add_error(e);
            }
        }
        self.at_rule = old;
        Ok(())
    }

    fn media_body(&mut self) -> PResult<()> {
        let mut rule = AtRuleMedia::new();
        self.consume(kind::MEDIA_SYM)?;
        self.s_star()?;
        if matches!(
            self.ntk()?,
            kind::ONLY | kind::NOT | kind::IDENT | kind::LPAREN
        ) {
            self.mediaquerylist(&mut rule)?;
        }
        self.at_rule = Some(AtRule::Media(rule));
        self.consume(kind::LBRACE)?;
        self.s_star()?;
        self.group_rule_body()?;
        self.consume(kind::RBRACE)?;
        self.s_star()
    }

    pub(in crate::parser) fn mediaquerylist(&mut self, rule: &mut AtRuleMedia) -> PResult<()> {
        self.mediaquery(rule)?;
        while self.ntk()? == kind::COMMA {
            self.consume(kind::COMMA)?;
            self.s_star()?;
            self.mediaquery(rule)?;
        }
        Ok(())
    }

    fn mediaquery(&mut self, rule: &mut AtRuleMedia) -> PResult<()> {
        if self.jj2(3, Parser::jj_3_2)? {
            return self.mediacondition(rule, true);
        }
        let mut restrictor = None;
        match self.ntk()? {
            kind::ONLY | kind::NOT | kind::IDENT => {
                if matches!(self.ntk()?, kind::ONLY | kind::NOT) {
                    let k = self.ntk()?;
                    let n = self.consume(k)?;
                    let image = self.image(n).to_string();
                    restrictor = Some(self.convert_ident(&image)?);
                    self.s_star()?;
                }
                let n = self.consume(kind::IDENT)?;
                let image = self.image(n).to_string();
                let medium = self.convert_ident(&image)?;
                let mut deprecated = Vec::new();
                rule.add_media(restrictor.as_deref(), Some(&medium), &mut deprecated)?;
                self.add_frame_errors(deprecated);
                self.s_star()?;
                if self.ntk()? == kind::AND {
                    let n = self.consume(kind::AND)?;
                    let image = self.image(n).to_string();
                    let comb = self.convert_ident(&image)?;
                    self.s_star()?;
                    self.mediaconditionwithoutor(rule, false, Some(comb))?;
                }
                Ok(())
            }
            _ => self.fail(),
        }
    }

    fn combinator_ident(&mut self, k: u16) -> PResult<String> {
        let n = self.consume(k)?;
        let image = self.image(n).to_string();
        let comb = self.convert_ident(&image)?;
        self.s_star()?;
        Ok(comb)
    }

    /// `mediacondition(mediaRule, defaultMedia, comb)`: Java never reads
    /// `comb`, so the port drops it.
    pub(in crate::parser) fn mediacondition(
        &mut self,
        rule: &mut AtRuleMedia,
        default_media: bool,
    ) -> PResult<()> {
        match self.ntk()? {
            kind::NOT => {
                let comb = self.combinator_ident(kind::NOT)?;
                self.mediainparens(rule, default_media, Some(comb))
            }
            kind::LPAREN => {
                self.mediainparens(rule, default_media, None)?;
                match self.ntk()? {
                    k @ (kind::AND | kind::OR) => loop {
                        let comb = self.combinator_ident(k)?;
                        self.mediainparens(rule, false, Some(comb))?;
                        if self.ntk()? != k {
                            return Ok(());
                        }
                    },
                    _ => Ok(()),
                }
            }
            _ => self.fail(),
        }
    }

    fn mediaconditionwithoutor(
        &mut self,
        rule: &mut AtRuleMedia,
        default_media: bool,
        comb: Option<String>,
    ) -> PResult<()> {
        match self.ntk()? {
            kind::NOT => {
                let r = self.combinator_ident(kind::NOT)?;
                self.mediainparens(rule, default_media, Some(r))
            }
            kind::LPAREN => {
                self.mediainparens(rule, default_media, comb)?;
                while self.ntk()? == kind::AND {
                    let r = self.combinator_ident(kind::AND)?;
                    self.mediainparens(rule, default_media, Some(r))?;
                }
                Ok(())
            }
            _ => self.fail(),
        }
    }

    fn mediainparens(
        &mut self,
        rule: &mut AtRuleMedia,
        default_media: bool,
        comb: Option<String>,
    ) -> PResult<()> {
        if self.jj2(4, Parser::jj_3_3)? {
            self.consume(kind::LPAREN)?;
            self.s_star()?;
            self.mediacondition(rule, default_media)?;
            self.consume(kind::RPAREN)?;
            self.s_star()
        } else if self.jj2(5, Parser::jj_3_4)? {
            self.mediarange(rule, default_media, comb)
        } else if self.ntk()? == kind::LPAREN {
            self.mediaexpression(rule, default_media, comb)
        } else {
            self.fail()
        }
    }

    fn mediaexpression(
        &mut self,
        rule: &mut AtRuleMedia,
        default_media: bool,
        comb: Option<String>,
    ) -> PResult<()> {
        self.consume(kind::LPAREN)?;
        self.s_star()?;
        let n = self.consume(kind::IDENT)?;
        if default_media {
            rule.add_media(None, None, &mut Vec::new())?;
        }
        let image = self.image(n).to_string();
        let name = self.convert_ident(&image)?;
        self.s_star()?;
        let mut val = None;
        if self.ntk()? == kind::COLON {
            self.consume(kind::COLON)?;
            self.s_star()?;
            val = Some(self.mediaexpr()?);
        }
        self.consume(kind::RPAREN)?;
        self.s_star()?;
        match self.handle_media_feature(&name, val.as_mut()) {
            Some(mut mf) => {
                mf.set_combinator(comb.as_deref());
                rule.add_media_feature(mf);
            }
            None => {
                if default_media {
                    rule.remove_last_media();
                }
            }
        }
        Ok(())
    }

    /// `ac.getFrame().addError(new CssError(e))`: no position, so line 0 (v.Nu
    /// shows it only when the text starts with a newline).
    fn add_frame_errors(&mut self, errors: Vec<InvalidParam>) {
        for e in errors {
            self.errors.push(RawError {
                begin_line: 0,
                begin_column: 0,
                end_line: 0,
                end_column: 0,
                kind: ErrKind::Direct(Some(e.message)),
            });
        }
    }

    /// `handleMediaFeature`: an invalid feature is reported at the current
    /// token, with its message as is.
    pub(in crate::parser) fn handle_media_feature(
        &mut self,
        name: &str,
        val: Option<&mut CssExpression>,
    ) -> Option<crate::atrules::media::MediaFeature> {
        let mut deprecated = Vec::new();
        let feature = create_media_feature(&self.ac, name, val, &mut deprecated);
        self.add_frame_errors(deprecated);
        match feature {
            Ok(mf) => mf,
            Err(e) => {
                let message = (!e.is_java_runtime()).then_some(e.message);
                self.add_direct_error(message);
                None
            }
        }
    }

    /// One of the comparators of `mediarange`.
    fn comparator(&mut self) -> PResult<usize> {
        let k = self.ntk()?;
        if is_comparator(k) {
            self.consume(k)
        } else {
            self.fail()
        }
    }

    /// `mediarange(mediaRule, defaultMedia, combinator)`.
    pub(in crate::parser) fn mediarange(
        &mut self,
        rule: &mut AtRuleMedia,
        default_media: bool,
        combinator: Option<String>,
    ) -> PResult<()> {
        self.consume(kind::LPAREN)?;
        self.s_star()?;
        let n;
        let c1;
        let val1;
        let mut c2 = None;
        let mut val2 = None;
        let mut name_is_first = false;
        if self.jj2(3, Parser::jj_3_25)? {
            n = self.ident()?;
            name_is_first = true;
            self.s_star()?;
            c1 = self.comparator()?;
            self.s_star()?;
            val1 = self.mediaexpr()?;
        } else if is_mediaexpr_start(self.ntk()?) {
            val1 = self.mediaexpr()?;
            c1 = self.comparator()?;
            self.s_star()?;
            n = self.ident()?;
            self.s_star()?;
            if is_comparator(self.ntk()?) {
                c2 = Some(self.comparator()?);
                self.s_star()?;
                val2 = Some(self.mediaexpr()?);
            }
        } else {
            return self.fail();
        }
        self.consume(kind::RPAREN)?;
        self.s_star()?;
        if default_media {
            rule.add_media(None, None, &mut Vec::new())?;
        }
        let image = self.image(n).to_string();
        let name = self.convert_ident(&image)?;
        let mut nex = CssExpression::new();
        let mut comp1 = CssComparator::new();
        comp1.set_with_parameters(self.image(c1), val1, &self.ac)?;
        nex.add_value(comp1);
        if let (Some(c2), Some(val2)) = (c2, val2) {
            let mut comp2 = CssComparator::new();
            comp2.set_with_parameters(self.image(c2), val2, &self.ac)?;
            nex.add_value(comp2);
        }
        // `((MediaRangeFeature) mf).comparatorNameFirst`: a
        // `NullPointerException` for an unknown feature, a
        // `ClassCastException` for one that is not a range.
        let Some(mut mf) = self.handle_media_feature(&name, Some(&mut nex)) else {
            return Err(PErr::Runtime(None));
        };
        if !mf.range {
            return Err(PErr::Runtime(None));
        }
        mf.set_comparator_name_first(name_is_first);
        mf.set_combinator(combinator.as_deref());
        rule.add_media_feature(mf);
        Ok(())
    }
}
