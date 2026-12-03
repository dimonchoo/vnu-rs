//! The style sheet level productions of `CssParser.jj`: `parserUnit`,
//! `nested_at_rules`, the shared at-rule helpers and `atRuleDeclaration`.
//! The at-rules themselves live in the submodules.

use crate::atrules::{AtRule, AtRuleMedia};
use crate::lexer::kind;
use crate::parser::{PErr, PResult, Parser};
use crate::util::InvalidParam;

mod font_rules;
mod imports;
mod layer_scope;
mod media;
mod page_keyframes;
mod supports;

/// The kinds `nested_at_rules` starts with.
pub(super) fn is_at_rule_start(k: u16) -> bool {
    matches!(
        k,
        kind::PAGE_SYM
            | kind::FONT_FACE_SYM
            | kind::FONT_FEATURE_VALUES_SYM
            | kind::FONT_PALETTE_VALUES_SYM
            | kind::POSITION_TRY_SYM
            | kind::MEDIA_SYM
            | kind::KEYFRAMES_SYM
            | kind::PREF_SYM
            | kind::COLOR_PROFILE
            | kind::COUNTER_STYLE_SYM
            | kind::LAYER_SYM
            | kind::SCOPE_SYM
            | kind::PHONETIC_ALPHABET_SYM
            | kind::SUPPORTS_SYM
            | kind::VIEWPORT_SYM
            | kind::ATKEYWORD
    )
}

/// `ident()`: the kinds that are an identifier.
pub(super) fn is_ident(k: u16) -> bool {
    matches!(
        k,
        kind::IDENT | kind::AND | kind::OR | kind::NOT | kind::ONLY
    )
}

/// The margin box keywords `@top-left-corner` .. `@right-bottom`.
pub(super) fn is_page_margin(k: u16) -> bool {
    (kind::PAGE_TOP_LEFT_CORNER..=kind::PAGE_RIGHT_BOTTOM).contains(&k)
}

impl Parser {
    /// `( <S> )*`.
    pub(super) fn s_star(&mut self) -> PResult<()> {
        while self.ntk()? == kind::S {
            self.consume(kind::S)?;
        }
        Ok(())
    }

    /// `( <S> )+`.
    pub(super) fn s_plus(&mut self) -> PResult<()> {
        self.consume(kind::S)?;
        self.s_star()
    }

    /// `addError(e, skipStatement())`: skip first, then report at the token
    /// where the skip ended.
    pub(super) fn recover(&mut self, e: PErr) -> PResult<()> {
        self.skip_statement()?;
        self.add_error(e);
        Ok(())
    }

    /// `ident()`.
    pub(super) fn ident(&mut self) -> PResult<usize> {
        let k = self.ntk()?;
        if is_ident(k) {
            self.consume(k)
        } else {
            self.fail()
        }
    }

    /// `CssFouffa.parseStyle()` for a style sheet.
    pub(super) fn parse_style(&mut self) {
        if self.nesting_too_deep() {
            return;
        }
        match self.parser_unit() {
            Ok(()) => {}
            // `parseStyle` rethrows any `Throwable` before it notifies the
            // frame errors, so the errors found so far are lost.
            // `StyleSheetParser.parseStyleSheet`'s `catch (Exception e)` then
            // reports `new CssError(url, -1, e)`, at line 0, which v.Nu skips.
            // Not ported: a `style` element that starts with a newline shows
            // that error at line 1, with the Java exception's message.
            Err(_) => self.errors.clear(),
        }
    }

    /// `CssFouffa.parseDeclarations()` for a `style` attribute, which runs
    /// inside `@media all`.
    pub(super) fn parse_style_attribute(&mut self) {
        self.at_rule = Some(AtRule::Media(AtRuleMedia::new()));
        if self.nesting_too_deep() {
            return;
        }
        match self.attribute_declarations() {
            Ok(_) => {}
            Err(e) if e.is_parse() => self.add_error(e),
            // `parseDeclarations` catches only a `ParseException`; anything
            // else leaves it before it notifies the frame errors, and
            // `StyleSheetParser.parseStyleAttribute` catches only an
            // `IOException`, so v.Nu reports no CSS error.
            Err(_) => self.errors.clear(),
        }
    }

    fn parser_unit(&mut self) -> PResult<()> {
        match self.parser_unit_body() {
            Err(PErr::TokenMgr(_)) => {
                self.add_error(Parser::parse_msg("generator.unrecognize"));
                Ok(())
            }
            r => r,
        }
    }

    fn parser_unit_body(&mut self) -> PResult<()> {
        while matches!(self.ntk()?, kind::HTMLSTARTTAG | kind::HTMLENDTAG) {
            let k = self.ntk()?;
            self.consume(k)?;
            self.add_error(Parser::parse_msg("generator.dontmixhtml"));
        }
        while self.ntk()? == kind::CHARSET_SYM {
            self.charset()?;
        }
        while matches!(self.ntk()?, kind::S | kind::CDO | kind::CDC) {
            let k = self.ntk()?;
            self.consume(k)?;
        }
        while self.ntk()? == kind::IMPORT_SYM {
            self.import_declaration()?;
            self.ignore_statement()?;
        }
        while self.ntk()? == kind::NAMESPACE_SYM {
            self.namespace_declaration()?;
            self.ignore_statement()?;
        }
        self.after_import_declaration()?;
        self.consume(kind::EOF)?;
        Ok(())
    }

    /// `nested_at_rules()`.
    pub(super) fn nested_at_rules(&mut self) -> PResult<()> {
        match self.ntk()? {
            kind::MEDIA_SYM => self.media(),
            kind::PAGE_SYM => self.page(),
            kind::FONT_FACE_SYM => self.font_face(),
            kind::FONT_PALETTE_VALUES_SYM => self.font_palette_values(),
            kind::POSITION_TRY_SYM => self.position_try(),
            kind::FONT_FEATURE_VALUES_SYM => self.font_feature_values(),
            kind::KEYFRAMES_SYM => self.keyframes(),
            kind::PREF_SYM => self.preference(),
            kind::VIEWPORT_SYM => self.viewport(),
            kind::COLOR_PROFILE => self.colorprofile(),
            kind::COUNTER_STYLE_SYM => self.counterstyle(),
            kind::PHONETIC_ALPHABET_SYM => self.phonetic_alphabet(),
            kind::SUPPORTS_SYM => self.supports(),
            kind::ATKEYWORD => self.at_rule_declaration(),
            kind::LAYER_SYM => self.layer(),
            kind::SCOPE_SYM => self.scope(),
            _ => self.fail(),
        }
    }

    pub(super) fn ignore_statement(&mut self) -> PResult<()> {
        while matches!(self.ntk()?, kind::CDO | kind::CDC) {
            let k = self.ntk()?;
            self.consume(k)?;
            self.s_star()?;
        }
        Ok(())
    }

    /// `ac.getFrame().addError(new CssError(..., ie))` for an
    /// `InvalidParamException`.
    pub(super) fn add_invalid_direct(&mut self, e: InvalidParam) {
        let message = (!e.is_java_runtime()).then_some(e.message);
        self.add_direct_error(message);
    }

    /// The catch clauses shared by most at-rules: a `ParseException` is
    /// reported after a `skipStatement()`.
    fn at_rule_catch(&mut self, r: PResult<()>) -> PResult<()> {
        match r {
            Err(e) if e.is_parse() => self.recover(e),
            r => r,
        }
    }

    /// The catch clauses of `keyframes()` and `fontFace()`: a
    /// `TokenMgrError` is only handled in the body of `@scope`.
    fn opened_at_rule_catch(&mut self, r: PResult<()>, opened: bool) -> PResult<()> {
        match r {
            Err(e) if e.is_parse() => self.recover(e),
            Err(PErr::TokenMgr(m)) if opened && self.in_scope_body => {
                self.recover(PErr::Parse(Some(m)))
            }
            r => r,
        }
    }

    /// `LBRACE S* declarations() RBRACE S*`.
    fn declaration_block(&mut self) -> PResult<()> {
        self.consume(kind::LBRACE)?;
        self.s_star()?;
        self.declarations()?;
        self.consume(kind::RBRACE)?;
        self.s_star()
    }

    /// `atRuleDeclaration()`: an unknown at-rule.
    pub(super) fn at_rule_declaration(&mut self) -> PResult<()> {
        let n = self.consume(kind::ATKEYWORD)?;
        let image = self.image(n).to_string();
        // A vendor at-rule is a warning.
        if image.chars().nth(1) != Some('-') {
            self.add_invalid_direct(InvalidParam::new("at-rule", &[&image]));
        }
        self.skip_statement()?;
        self.s_star()
    }
}
