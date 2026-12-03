//! The math functions of `CssParser.jj` (lines 4146-4459):
//! `mathfunction*`, `mathclamp`, `mathcalc`, `mathsum`, `mathproduct`,
//! `calcnumber*` and `mathunit`. `attr`, `functionenv`, `functionvar` and
//! `functionanchor` are in `math_functions.rs`.
//!
// CONTRACT: every production returns `CssValue` where Java returns a
// `CssCheckableValue`. `mathsum`, `mathproduct`, `calcnumbersum` and
// `calcnumberproduct` always return `CssValue::Calc`, as their Java
// counterparts always return a `CssCalc`.

use super::declaration_values::add_operator;
use super::{PErr, PResult, Parser};
use crate::lexer::kind;
use crate::values::{
    CssAngle, CssCalc, CssCheckableValue, CssFlexibleLength, CssFrequency, CssIdent, CssLength,
    CssMathFunction, CssNumber, CssPercentage, CssTime, CssValue, ValueError, types,
};

/// The tokens that start a `mathsum()`.
const MATHSUM_START: &[u16] = &[
    kind::PLUS,
    kind::MINUS,
    kind::IDENT,
    kind::LPAREN,
    kind::RELFONTLENGTH,
    kind::RELVIEWLENGTH,
    kind::ABSOLUTLENGTH,
    kind::FLEX,
    kind::ANGLE,
    kind::TIME,
    kind::FREQ,
    kind::PERCENTAGE,
    kind::NUMBER,
    kind::FUNCTIONCALC,
    kind::FUNCTIONMATHN,
    kind::FUNCTIONMATH1,
    kind::FUNCTIONMATH2,
    kind::FUNCTIONROUND,
    kind::FUNCTIONCLAMP,
    kind::FUNCTIONATTR,
    kind::FUNCTIONVAR,
    kind::FUNCTIONENV,
    kind::FUNCTIONANCHOR,
    kind::FUNCTIONANCHORSIZE,
];

/// A value method's exception, as the parser sees it.
fn value_err(e: ValueError) -> PErr {
    PErr::Invalid(e.into())
}

/// The `CssCalc` a sum or product production returned.
fn into_calc(v: CssValue) -> CssCalc {
    match v {
        CssValue::Calc(c) => *c,
        v => CssCalc::with_value(v),
    }
}

/// `c.addRightSide(oper, v2)` for the first operand of a sum or product,
/// `new CssCalc(c).addRightSide(oper, v2)` for the next ones. `keep_var`
/// copies the variable mark to the new calc, as `mathsum` and `mathproduct`
/// do.
fn add_right_side(
    c: CssCalc,
    concat: &mut bool,
    oper: &str,
    v2: CssValue,
    keep_var: bool,
) -> PResult<CssCalc> {
    let mut c = if *concat {
        let has_var = keep_var && c.has_css_variable();
        let mut nc = CssCalc::with_value(c);
        if has_var {
            nc.mark_css_variable();
        }
        nc
    } else {
        *concat = true;
        c
    };
    c.add_right_side(oper, v2).map_err(value_err)?;
    Ok(c)
}

impl Parser {
    /// `mathfunction()`.
    pub(super) fn mathfunction(&mut self) -> PResult<CssValue> {
        match self.ntk()? {
            kind::FUNCTIONMATH1 => self.mathfunction1(),
            kind::FUNCTIONMATH2 => self.mathfunction2(),
            kind::FUNCTIONMATHN => self.mathfunctionn(),
            kind::FUNCTIONROUND => self.mathfunctionround(),
            _ => self.fail(),
        }
    }

    /// `mathfunctionn()`.
    pub(super) fn mathfunctionn(&mut self) -> PResult<CssValue> {
        let n = self.consume(kind::FUNCTIONMATHN)?;
        self.s_star()?;
        let v = self.mathsum()?;
        let mut c = CssMathFunction::with_value(self.image(n), v);
        self.s_star()?;
        while self.ntk()? == kind::COMMA {
            self.consume(kind::COMMA)?;
            self.s_star()?;
            let v = self.mathsum()?;
            c.add_value(v).map_err(value_err)?;
            self.s_star()?;
        }
        self.consume(kind::RPAREN)?;
        c.validate().map_err(value_err)?;
        Ok(c.into())
    }

    /// `mathfunctionround()`.
    pub(super) fn mathfunctionround(&mut self) -> PResult<CssValue> {
        let n = self.consume(kind::FUNCTIONROUND)?;
        let mut c = CssMathFunction::new(self.image(n));
        self.s_star()?;
        if self.jj2(2, Parser::jj_3_29)? {
            let n = self.consume(kind::IDENT)?;
            let ident = self.convert_ident(self.image(n))?;
            c.add_value(CssIdent::get_ident(&ident))
                .map_err(value_err)?;
        } else if MATHSUM_START.contains(&self.ntk()?) {
            let v = self.mathsum()?;
            c.add_value(v).map_err(value_err)?;
        } else {
            return self.fail();
        }
        self.s_star()?;
        while self.ntk()? == kind::COMMA {
            self.consume(kind::COMMA)?;
            self.s_star()?;
            let v = self.mathsum()?;
            c.add_value(v).map_err(value_err)?;
            self.s_star()?;
        }
        self.consume(kind::RPAREN)?;
        c.validate().map_err(value_err)?;
        Ok(c.into())
    }

    /// `mathfunction1()`.
    pub(super) fn mathfunction1(&mut self) -> PResult<CssValue> {
        let n = self.consume(kind::FUNCTIONMATH1)?;
        self.s_star()?;
        let v = self.mathsum()?;
        let mut c = CssMathFunction::with_value(self.image(n), v);
        self.s_star()?;
        self.consume(kind::RPAREN)?;
        c.validate().map_err(value_err)?;
        Ok(c.into())
    }

    /// `mathfunction2()`.
    pub(super) fn mathfunction2(&mut self) -> PResult<CssValue> {
        let n = self.consume(kind::FUNCTIONMATH2)?;
        self.s_star()?;
        let v = self.mathsum()?;
        let mut c = CssMathFunction::with_value(self.image(n), v);
        self.s_star()?;
        if self.ntk()? == kind::COMMA {
            self.consume(kind::COMMA)?;
            self.s_star()?;
            let v = self.mathsum()?;
            c.add_value(v).map_err(value_err)?;
            self.s_star()?;
        }
        self.consume(kind::RPAREN)?;
        c.validate().map_err(value_err)?;
        Ok(c.into())
    }

    /// `mathclamp()`.
    pub(super) fn mathclamp(&mut self) -> PResult<CssValue> {
        let n = self.consume(kind::FUNCTIONCLAMP)?;
        self.s_star()?;
        let v1 = self.mathsum()?;
        self.s_star()?;
        self.consume(kind::COMMA)?;
        self.s_star()?;
        let v2 = self.mathsum()?;
        self.s_star()?;
        self.consume(kind::COMMA)?;
        self.s_star()?;
        let v3 = self.mathsum()?;
        self.s_star()?;
        self.consume(kind::RPAREN)?;
        let mut c = CssMathFunction::new(self.image(n));
        c.add_value(v1).map_err(value_err)?;
        c.add_value(v2).map_err(value_err)?;
        c.add_value(v3).map_err(value_err)?;
        c.validate().map_err(value_err)?;
        Ok(c.into())
    }

    /// `mathcalc()`.
    pub(super) fn mathcalc(&mut self) -> PResult<CssValue> {
        self.consume(kind::FUNCTIONCALC)?;
        self.s_star()?;
        let v = self.mathsum()?;
        self.s_star()?;
        self.consume(kind::RPAREN)?;
        // A vendor-prefixed `-x-calc(` is a warning: v.Nu treats vendor
        // extensions as warnings, which it drops.
        let mut c = into_calc(v);
        c.validate().map_err(value_err)?;
        c.set_implicit_function(false);
        Ok(c.into())
    }

    /// `mathsum()`: `product [ S+ [ "+" | "-" ] S+ product ]*`.
    pub(super) fn mathsum(&mut self) -> PResult<CssValue> {
        let v1 = self.mathproduct()?;
        let mut c = CssCalc::with_value(v1);
        let mut nb_pre_sp = 0;
        let mut concat = false;
        while self.jj2(2, Parser::jj_3_30)? {
            let o = self.sum_operator(&mut nb_pre_sp)?;
            self.s_plus()?;
            let v2 = self.mathproduct()?;
            nb_pre_sp = 0;
            let oper = o.trim().to_string();
            c = add_right_side(c, &mut concat, &oper, v2, true)?;
        }
        Ok(c.into())
    }

    /// The `( o=<PLUS> | ( ( <S> )* o=<MINUS> ) )` of a sum, with its
    /// `parser.calcwhitespace` check: the image of the operator.
    fn sum_operator(&mut self, nb_pre_sp: &mut i32) -> PResult<String> {
        let o = match self.ntk()? {
            kind::PLUS => self.consume(kind::PLUS)?,
            kind::S | kind::MINUS => {
                while self.ntk()? == kind::S {
                    self.consume(kind::S)?;
                    *nb_pre_sp += 1;
                }
                self.consume(kind::MINUS)?
            }
            _ => return self.fail(),
        };
        let image = self.image(o).to_string();
        if image.encode_utf16().count() < 2 && *nb_pre_sp == 0 {
            return Err(Parser::parse_msg("parser.calcwhitespace"));
        }
        Ok(image)
    }

    /// `mathproduct()`.
    pub(super) fn mathproduct(&mut self) -> PResult<CssValue> {
        let v1 = self.mathunit()?;
        let mut c = CssCalc::with_value(v1);
        let mut concat = false;
        while self.jj2(2, Parser::jj_3_31)? {
            self.s_star()?;
            let (o, v2) = match self.ntk()? {
                kind::ANY => {
                    let o = self.consume(kind::ANY)?;
                    self.s_star()?;
                    (o, self.mathunit()?)
                }
                kind::DIV => {
                    let o = self.consume(kind::DIV)?;
                    self.s_star()?;
                    let v2 = match self.ntk()? {
                        kind::PLUS | kind::MINUS | kind::IDENT | kind::LPAREN | kind::NUMBER => {
                            self.calcnumbervalue()?
                        }
                        kind::FUNCTIONVAR => {
                            let v2 = self.functionvar()?;
                            if v2.get_type() == types::CSS_VARIABLE {
                                c.mark_css_variable();
                            }
                            v2
                        }
                        kind::FUNCTIONENV => {
                            let v2 = self.functionenv()?;
                            if v2.get_type() == types::CSS_ENV {
                                c.mark_css_variable();
                            }
                            v2
                        }
                        _ => return self.fail(),
                    };
                    (o, v2)
                }
                _ => return self.fail(),
            };
            let oper = self.image(o).to_string();
            c = add_right_side(c, &mut concat, &oper, v2, true)?;
        }
        Ok(c.into())
    }

    /// `calcnumbervalue()`.
    pub(super) fn calcnumbervalue(&mut self) -> PResult<CssValue> {
        match self.ntk()? {
            kind::PLUS | kind::MINUS | kind::IDENT | kind::NUMBER => {
                let mut op = ' ';
                if matches!(self.ntk()?, kind::PLUS | kind::MINUS) {
                    op = self.unary_operator()?;
                }
                let n = match self.ntk()? {
                    kind::NUMBER => self.consume(kind::NUMBER)?,
                    kind::IDENT => self.consume(kind::IDENT)?,
                    _ => return self.fail(),
                };
                let mut v = CssNumber::new();
                v.set(&add_operator(op, self.image(n)), &self.ac)?;
                Ok(v.into())
            }
            kind::LPAREN => {
                self.consume(kind::LPAREN)?;
                self.s_star()?;
                let mut v = self.calcnumbersum()?;
                self.s_star()?;
                self.consume(kind::RPAREN)?;
                // Java catches (and prints) the cast exception.
                if let CssValue::Calc(c) = &mut v {
                    c.set_parenthesis();
                }
                Ok(v)
            }
            _ => self.fail(),
        }
    }

    /// `calcnumbersum()`.
    pub(super) fn calcnumbersum(&mut self) -> PResult<CssValue> {
        let v1 = self.calcnumberproduct()?;
        let mut c = CssCalc::with_value(v1);
        let mut nb_pre_sp = 0;
        let mut concat = false;
        while self.jj2(2, Parser::jj_3_32)? {
            let o = self.sum_operator(&mut nb_pre_sp)?;
            self.s_plus()?;
            let v2 = self.calcnumberproduct()?;
            nb_pre_sp = 0;
            let oper = o.trim().to_string();
            c = add_right_side(c, &mut concat, &oper, v2, false)?;
        }
        Ok(c.into())
    }

    /// `calcnumberproduct()`.
    pub(super) fn calcnumberproduct(&mut self) -> PResult<CssValue> {
        let v1 = self.calcnumbervalue()?;
        let mut c = CssCalc::with_value(v1);
        let mut concat = false;
        while self.jj2(2, Parser::jj_3_33)? {
            self.s_star()?;
            let o = match self.ntk()? {
                kind::DIV => self.consume(kind::DIV)?,
                kind::ANY => self.consume(kind::ANY)?,
                _ => return self.fail(),
            };
            self.s_star()?;
            let v2 = self.calcnumbervalue()?;
            let oper = self.image(o).to_string();
            c = add_right_side(c, &mut concat, &oper, v2, false)?;
        }
        Ok(c.into())
    }

    /// `mathunit()`.
    pub(super) fn mathunit(&mut self) -> PResult<CssValue> {
        match self.ntk()? {
            kind::PLUS
            | kind::MINUS
            | kind::IDENT
            | kind::RELFONTLENGTH
            | kind::RELVIEWLENGTH
            | kind::ABSOLUTLENGTH
            | kind::FLEX
            | kind::ANGLE
            | kind::TIME
            | kind::FREQ
            | kind::PERCENTAGE
            | kind::NUMBER => {
                let mut op = ' ';
                if matches!(self.ntk()?, kind::PLUS | kind::MINUS) {
                    op = self.unary_operator()?;
                }
                let k = self.ntk()?;
                let n = match k {
                    kind::IDENT
                    | kind::NUMBER
                    | kind::PERCENTAGE
                    | kind::RELFONTLENGTH
                    | kind::RELVIEWLENGTH
                    | kind::ABSOLUTLENGTH
                    | kind::FLEX
                    | kind::ANGLE
                    | kind::TIME
                    | kind::FREQ => self.consume(k)?,
                    _ => return self.fail(),
                };
                let s = add_operator(op, self.image(n));
                let ac = &self.ac;
                let v: CssValue = match k {
                    kind::IDENT | kind::NUMBER => {
                        let mut v = CssNumber::new();
                        v.set(&s, ac)?;
                        v.into()
                    }
                    kind::PERCENTAGE => {
                        let mut v = CssPercentage::new();
                        v.set(&s, ac)?;
                        v.into()
                    }
                    kind::FLEX => {
                        let mut v = CssFlexibleLength::new();
                        v.set(&s, ac)?;
                        v.into()
                    }
                    kind::ANGLE => {
                        let mut v = CssAngle::new();
                        v.set(&s, ac)?;
                        v.into()
                    }
                    kind::TIME => {
                        let mut v = CssTime::new();
                        v.set(&s, ac)?;
                        v.into()
                    }
                    kind::FREQ => {
                        let mut v = CssFrequency::new();
                        v.set(&s, ac)?;
                        v.into()
                    }
                    // RELFONTLENGTH, RELVIEWLENGTH, ABSOLUTLENGTH.
                    _ => {
                        let mut v = CssLength::new();
                        v.set(&s, ac)?;
                        v.into()
                    }
                };
                Ok(v)
            }
            kind::LPAREN => {
                self.consume(kind::LPAREN)?;
                self.s_star()?;
                let v = self.mathsum()?;
                self.s_star()?;
                self.consume(kind::RPAREN)?;
                let mut c = into_calc(v);
                c.set_parenthesis();
                Ok(c.into())
            }
            kind::FUNCTIONCALC => self.mathcalc(),
            kind::FUNCTIONMATHN
            | kind::FUNCTIONMATH1
            | kind::FUNCTIONMATH2
            | kind::FUNCTIONROUND => self.mathfunction(),
            kind::FUNCTIONCLAMP => self.mathclamp(),
            kind::FUNCTIONATTR => self.attr(),
            kind::FUNCTIONVAR => self.functionvar(),
            kind::FUNCTIONENV => self.functionenv(),
            kind::FUNCTIONANCHOR | kind::FUNCTIONANCHORSIZE => self.functionanchor(),
            _ => self.fail(),
        }
    }
}
