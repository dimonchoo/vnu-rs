//! `attr()`, `functionenv()`, `functionvar()` and `functionanchor()` of
//! `CssParser.jj` (lines 4460-4565); the math productions are in `math.rs`.
//!
// CONTRACT: every production returns `CssValue` where Java returns a
// `CssCheckableValue`.

use super::declaration_values::is_term_start;
use super::{PResult, Parser};
use crate::lexer::kind;
use crate::values::{CssAnchor, CssAttr, CssEnv, CssExpression, CssValue, CssVariable, operator};

impl Parser {
    /// `attr()`.
    pub(super) fn attr(&mut self) -> PResult<CssValue> {
        self.consume(kind::FUNCTIONATTR)?;
        self.s_star()?;
        let n = self.ident()?;
        self.s_star()?;
        let mut exp = CssExpression::new();
        self.set_value_token(&mut exp, ' ', n, kind::IDENT)?;
        match self.ntk()? {
            kind::AND | kind::OR | kind::ONLY | kind::NOT | kind::IDENT | kind::PERCENT => {
                let n = match self.ntk()? {
                    kind::AND | kind::OR | kind::ONLY | kind::NOT | kind::IDENT => self.ident()?,
                    kind::PERCENT => self.consume(kind::PERCENT)?,
                    _ => return self.fail(),
                };
                self.set_value_token(&mut exp, ' ', n, kind::IDENT)?;
                self.s_star()?;
            }
            _ => {}
        }
        if self.ntk()? == kind::COMMA {
            self.consume(kind::COMMA)?;
            exp.set_operator(operator::COMMA);
            self.s_star()?;
            self.term(&mut exp)?;
        }
        self.consume(kind::RPAREN)?;
        let mut v = CssAttr::new();
        v.set_value_expression(&mut exp, &self.ac)?;
        Ok(v.into())
    }

    /// `functionenv()`.
    pub(super) fn functionenv(&mut self) -> PResult<CssValue> {
        self.consume(kind::FUNCTIONENV)?;
        self.s_star()?;
        let n = self.consume(kind::IDENT)?;
        self.s_star()?;
        let mut env = CssEnv::with_name(&self.convert_ident(self.image(n))?);
        let mut e = CssExpression::new();
        while is_term_start(self.ntk()?) {
            self.term(&mut e)?;
        }
        let mut exp = None;
        if self.ntk()? == kind::COMMA {
            self.consume(kind::COMMA)?;
            self.s_star()?;
            match self.expr() {
                Ok(x) => exp = Some(x),
                Err(pe) if pe.is_parse() => {
                    // FIXME (upstream): do something meaningful with the
                    // skipped string.
                    self.skip_to_matching_paren()?;
                }
                Err(pe) => return Err(pe),
            }
        }
        self.consume(kind::RPAREN)?;
        env.set_number_exp(Some(e))?;
        if exp.is_some() {
            env.set_declaration(exp);
        }
        Ok(env.into())
    }

    /// `functionvar()`.
    pub(super) fn functionvar(&mut self) -> PResult<CssValue> {
        self.consume(kind::FUNCTIONVAR)?;
        self.s_star()?;
        let n = self.consume(kind::DASHED_IDENT)?;
        let mut var = CssVariable::with_name(&self.convert_ident(self.image(n))?);
        let mut exp: Option<CssExpression> = None;
        while self.ntk()? == kind::COMMA {
            self.consume(kind::COMMA)?;
            self.s_star()?;
            let e = match self.expr() {
                Ok(e) => Some(e),
                Err(pe) if pe.is_parse() => {
                    // FIXME (upstream): do something meaningful with the
                    // skipped string.
                    self.skip_to_matching_paren()?;
                    None
                }
                Err(pe) => return Err(pe),
            };
            if let Some(mut e) = e {
                match &mut exp {
                    None => exp = Some(e),
                    Some(x) => {
                        x.set_operator(operator::COMMA);
                        while !e.end() {
                            if let Some(v) = e.get_value() {
                                x.add_value(v.clone());
                            }
                            x.set_operator(e.get_operator());
                            e.next();
                        }
                    }
                }
            }
        }
        self.s_star()?;
        self.consume(kind::RPAREN)?;
        if exp.is_some() {
            var.set_expression(exp);
        }
        var.resolve(&self.ac);
        Ok(var.into())
    }

    /// `functionanchor()`.
    pub(super) fn functionanchor(&mut self) -> PResult<CssValue> {
        let n = match self.ntk()? {
            kind::FUNCTIONANCHOR => self.consume(kind::FUNCTIONANCHOR)?,
            kind::FUNCTIONANCHORSIZE => self.consume(kind::FUNCTIONANCHORSIZE)?,
            _ => return self.fail(),
        };
        self.s_star()?;
        let mut exp = None;
        if is_term_start(self.ntk()?) {
            exp = Some(self.expr()?);
        }
        self.consume(kind::RPAREN)?;
        let a = CssAnchor::with_arguments(self.image(n), exp, &self.ac)?;
        Ok(a.into())
    }
}
