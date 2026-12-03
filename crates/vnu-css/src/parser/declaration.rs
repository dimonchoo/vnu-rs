//! The rule and declaration productions of `CssParser.jj`: `ruleSet`,
//! `nestedDeclarations`, `nested_group_rule`, `group_rule_body`,
//! `declarations`, `attributeDeclarations`, `declaration` and `prio` (jj 2765-3003, 3782-3860, 3894-3943).
//!
//! The parsed properties are not kept: v.Nu only needs the errors, so a
//! production that returns a `CssProperty` (or a list of them) returns a
//! `bool`, `false` for Java's `null`. `handleStyleRule`, `addProperty`,
//! `setSelectorList` and the other output hooks are not ported.

use super::stylesheet::is_at_rule_start;
use super::{PErr, PResult, Parser, Stop};
use crate::lexer::kind;
use crate::properties::factory::handle_declaration;
use crate::selectors::CssSelectors;
use crate::values::CssExpression;

/// The kinds `declaration()` starts with (`property()`'s first set).
pub(super) fn is_declaration_start(k: u16) -> bool {
    matches!(
        k,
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
            | kind::EXCLAMATION..=kind::PIPE
    )
}

/// The kinds `selector_list()` starts with.
fn is_selector_start(k: u16) -> bool {
    matches!(
        k,
        kind::AND
            | kind::OR
            | kind::ONLY
            | kind::NOT
            | kind::IDENT
            | kind::HASHIDENT
            | kind::HASH
            | kind::LBRACKET
            | kind::ANY
            | kind::DOT
            | kind::COLON
            | kind::RELFONTLENGTH
            | kind::RELVIEWLENGTH
            | kind::ABSOLUTLENGTH
            | kind::ANGLE
            | kind::TIME
            | kind::FREQ
            | kind::RESOLUTION
            | kind::DIMEN
            | kind::PSEUDOELEMENT_SYM
            | kind::AMPERSAND
            | kind::PIPE
    )
}

impl Parser {
    /// `ruleSet()`.
    pub(super) fn rule_set(&mut self) -> PResult<()> {
        // Java's `null` until the selectors are parsed.
        let mut context_set: Option<Vec<CssSelectors>> = None;
        let mut value_set = None;
        match self.rule_set_body(&mut context_set, &mut value_set) {
            Ok(()) => Ok(()),
            Err(e) if e.is_parse() => {
                // `context_set.isEmpty()` on a `null` list.
                let Some(context_set) = context_set else {
                    return Err(PErr::Runtime(None));
                };
                // The profile is never `MOBILE` in v.Nu, and the version is
                // `CSS3`.
                if !context_set.is_empty() {
                    let ret = self.skip_statement()?;
                    let t1 = self.get_token(0)?;
                    if (ret.is_some_and(|r| !r.contains("/*")) && self.kind(t1) != kind::EOF)
                        || value_set.is_none()
                    {
                        self.add_error(e);
                    } else {
                        // An unterminated comment: the rule is handled.
                        self.mark_rule = true;
                    }
                }
                Ok(())
            }
            Err(PErr::TokenMgr(m)) => self.recover(PErr::Parse(Some(m))),
            Err(e) => Err(e),
        }
    }

    fn rule_set_body(
        &mut self,
        context_set: &mut Option<Vec<CssSelectors>>,
        value_set: &mut Option<bool>,
    ) -> PResult<()> {
        let list = if self.nesting_parents {
            self.nested_selector_list()?
        } else if is_selector_start(self.ntk()?) {
            self.selector_list()?
        } else {
            return self.fail();
        };
        let list = context_set.insert(list);
        self.consume(kind::LBRACE)?;
        self.valid_selector = !list.is_empty();
        self.s_star()?;
        // The version is `CSS3`, never below.
        *value_set = Some(self.nested_declarations(false)?);
        self.consume(kind::RBRACE)?;
        self.s_star()?;
        self.mark_rule = true;
        Ok(())
    }

    /// `nestedDeclarations(context_set, scopeBody)`: `false` for `null`.
    /// The context is always a list here, so `nestingParents` becomes
    /// non-null.
    pub(super) fn nested_declarations(&mut self, scope_body: bool) -> PResult<bool> {
        if !self.valid_selector {
            self.valid_selector = true;
            self.skip_to_matching_brace()?;
            return Ok(false);
        }
        let parents = self.nesting_parents;
        let scoped = self.in_scope_body;
        self.nesting_parents = true;
        self.in_scope_body = scope_body;
        let r = self.nested_declarations_body();
        self.nesting_parents = parents;
        self.in_scope_body = scoped;
        r.map(|()| true)
    }

    fn nested_declarations_body(&mut self) -> PResult<()> {
        while self.jj2(1, Parser::jj_3_12)? {
            if self.nested_rule_ahead()? {
                self.rule_set()?;
                continue;
            }
            match self.ntk()? {
                kind::MEDIA_SYM | kind::LAYER_SYM | kind::SCOPE_SYM | kind::SUPPORTS_SYM => {
                    self.nested_group_rule()?;
                }
                _ if self.in_scope_body
                    && matches!(self.next_kind()?, kind::KEYFRAMES_SYM | kind::FONT_FACE_SYM) =>
                {
                    match self.ntk()? {
                        kind::KEYFRAMES_SYM => self.keyframes()?,
                        kind::FONT_FACE_SYM => self.font_face()?,
                        _ => return self.fail(),
                    }
                }
                _ if self.next_kind()? == kind::ATKEYWORD && self.is_block_ahead() => {
                    self.at_rule_declaration()?;
                }
                k if is_declaration_start(k) => {
                    self.declaration()?;
                    self.current_property = None;
                    let mut separated = false;
                    if self.ntk()? == kind::SEMICOLON {
                        self.consume(kind::SEMICOLON)?;
                        self.s_star()?;
                        separated = true;
                    }
                    // A declaration ends with a semicolon, the block, or the
                    // style sheet: `generateParseException()`.
                    if !separated && !matches!(self.next_kind()?, kind::RBRACE | kind::EOF) {
                        return Err(PErr::Parse(None));
                    }
                }
                kind::SEMICOLON => {
                    self.consume(kind::SEMICOLON)?;
                    self.s_star()?;
                }
                _ => return self.fail(),
            }
        }
        Ok(())
    }

    /// `isNestedRuleAhead()` outside a lookahead.
    fn nested_rule_ahead(&mut self) -> PResult<bool> {
        self.is_nested_rule_ahead().map_err(|e| match e {
            Stop::Lex(m) => PErr::TokenMgr(m),
            Stop::Success => PErr::Runtime(None),
        })
    }

    /// `getToken(1).kind`.
    fn next_kind(&mut self) -> PResult<u16> {
        let t = self.get_token(1)?;
        Ok(self.kind(t))
    }

    /// `nested_group_rule()`.
    fn nested_group_rule(&mut self) -> PResult<()> {
        match self.ntk()? {
            kind::MEDIA_SYM => self.media(),
            kind::SUPPORTS_SYM => self.supports(),
            kind::LAYER_SYM => self.layer(),
            kind::SCOPE_SYM => self.scope(),
            _ => self.fail(),
        }
    }

    /// `group_rule_body()`. `CssSelectors.copy` is not ported: the context
    /// of a nested group rule is not resolved.
    pub(super) fn group_rule_body(&mut self) -> PResult<()> {
        if self.nesting_parents {
            self.nested_declarations(self.in_scope_body)?;
            return Ok(());
        }
        while self.jj2(1, Parser::jj_3_13)? {
            if self.jj2(1, Parser::jj_3_14)? {
                self.rule_set()?;
            } else if is_at_rule_start(self.ntk()?) {
                self.nested_at_rules()?;
            } else {
                return self.fail();
            }
        }
        Ok(())
    }

    /// `declarations()`: `false` for `null` (no valid declaration).
    pub(super) fn declarations(&mut self) -> PResult<bool> {
        if !self.valid_selector {
            self.valid_selector = true;
            self.skip_to_matching_brace()?;
            return Ok(false);
        }
        let mut wrong_value = true;
        if is_declaration_start(self.ntk()?) {
            if self.declaration()? {
                wrong_value = false;
            }
            self.current_property = None;
        }
        while self.ntk()? == kind::SEMICOLON {
            self.consume(kind::SEMICOLON)?;
            self.s_star()?;
            if is_declaration_start(self.ntk()?) {
                if self.declaration()? {
                    wrong_value = false;
                }
                self.current_property = None;
            }
        }
        Ok(!wrong_value)
    }

    /// `attributeDeclarations()`.
    pub(super) fn attribute_declarations(&mut self) -> PResult<bool> {
        let r = (|| {
            self.s_star()?;
            self.declarations()
        })();
        match r {
            Err(PErr::TokenMgr(_)) => Err(Parser::parse_msg("generator.unrecognize")),
            r => r,
        }
    }

    /// `declaration()`: `false` for `null`. Its `catch` clauses
    /// (`NumberFormatException`, `ParseException`, `NullPointerException`)
    /// skip to the end of the declaration and report the exception.
    pub(super) fn declaration(&mut self) -> PResult<bool> {
        match self.declaration_body() {
            Err(e) if e.is_parse() || matches!(e, PErr::Runtime(_)) => {
                self.skip_after_expression(e)?;
                Ok(false)
            }
            // A `NullPointerException` or `NumberFormatException` carried
            // as an `InvalidParam`: reported with its message, if any.
            Err(PErr::Invalid(e))
                if matches!(
                    e.error_type.as_str(),
                    "java.lang.NullPointerException" | "java.lang.NumberFormatException"
                ) =>
            {
                let message = (!e.message.is_empty()).then_some(e.message);
                self.skip_after_expression(PErr::Runtime(message))?;
                Ok(false)
            }
            r => r,
        }
    }

    fn declaration_body(&mut self) -> PResult<bool> {
        let property = self.property()?;
        self.consume(kind::COLON)?;
        self.s_star()?;
        let mut values = None;
        if super::declaration_values::is_term_start(self.ntk()?) {
            values = Some(self.expr()?);
        }
        if self.ntk()? == kind::IMPORTANT_SYM {
            self.prio()?;
        }
        // A CSS hack: a warning.
        let Some(property) = property else {
            return Ok(false);
        };
        // `incompatible_error` is only set for CSS1.
        let custom = property.starts_with("--");
        let mut values = match values {
            Some(v) => v,
            None if custom => CssExpression::new(),
            // The old behaviour for empty properties.
            None => return Err(PErr::Parse(None)),
        };
        if values.get_count() == 0 && !custom {
            return Ok(false);
        }
        let prefix = self
            .at_rule
            .as_ref()
            .map(|r| r.lookup_prefix())
            .filter(|p| !p.is_empty());
        match handle_declaration(&mut self.ac, prefix, &property.to_lowercase(), &mut values) {
            // v.Nu sets the medium (`all`), so the check that every value
            // was used (`ac.getMedium() == null`) never runs.
            Ok(()) => Ok(true),
            Err(e) => {
                values.starts();
                self.add_error(PErr::Invalid(e));
                Ok(false)
            }
        }
    }

    /// `prio()`.
    fn prio(&mut self) -> PResult<bool> {
        self.consume(kind::IMPORTANT_SYM)?;
        self.s_star()?;
        Ok(true)
    }
}
