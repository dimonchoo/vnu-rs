//! Lookahead routines for the math functions (`calc()`, `min()`, `clamp()`, ...).

#![allow(non_snake_case, clippy::needless_late_init)]

use crate::lexer::kind;
use crate::parser::{La, Parser};

impl Parser {
    pub(in crate::parser) fn jj_3R_calcnumbersum_4387_41_353(&mut self) -> La {
        if self.scan(kind::S)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_calcnumbersum_4387_37_311(&mut self) -> La {
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.jj_3R_calcnumbersum_4387_41_353()? {
                self.scanpos = xsp;
                break;
            }
        }
        if self.scan(kind::MINUS)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_calcnumbervalue_4368_6_473(&mut self) -> La {
        if self.jj_3R_unaryOperator_2601_5_322()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_calcnumbervalue_4369_2_355(&mut self) -> La {
        if self.scan(kind::LPAREN)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_calcnumbervalue_4368_2_354(&mut self) -> La {
        let mut xsp;
        xsp = self.scanpos;
        if self.jj_3R_calcnumbervalue_4368_6_473()? {
            self.scanpos = xsp;
        }
        xsp = self.scanpos;
        if self.scan(kind::NUMBER)? {
            self.scanpos = xsp;
            if self.scan(kind::IDENT)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_calcnumbervalue_4367_2_312(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_calcnumbervalue_4368_2_354()? {
            self.scanpos = xsp;
            if self.jj_3R_calcnumbervalue_4369_2_355()? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathproduct_4337_19_352(&mut self) -> La {
        if self.jj_3R_functionenv_4488_3_472()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathproduct_4332_18_351(&mut self) -> La {
        if self.jj_3R_functionvar_4519_3_471()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathproduct_4330_18_350(&mut self) -> La {
        if self.jj_3R_calcnumbervalue_4367_2_312()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathproduct_4329_12_310(&mut self) -> La {
        if self.scan(kind::DIV)? {
            return Ok(true);
        }
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.scan(kind::S)? {
                self.scanpos = xsp;
                break;
            }
        }
        xsp = self.scanpos;
        if self.jj_3R_mathproduct_4330_18_350()? {
            self.scanpos = xsp;
            if self.jj_3R_mathproduct_4332_18_351()? {
                self.scanpos = xsp;
                if self.jj_3R_mathproduct_4337_19_352()? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathproduct_4327_13_309(&mut self) -> La {
        if self.scan(kind::ANY)? {
            return Ok(true);
        }
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.scan(kind::S)? {
                self.scanpos = xsp;
                break;
            }
        }
        if self.jj_3R_mathunit_4437_5_349()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathsum_4292_41_348(&mut self) -> La {
        if self.scan(kind::S)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathsum_4292_37_308(&mut self) -> La {
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.jj_3R_mathsum_4292_41_348()? {
                self.scanpos = xsp;
                break;
            }
        }
        if self.scan(kind::MINUS)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathproduct_4325_2_564(&mut self) -> La {
        if self.jj_3R_mathunit_4437_5_349()? {
            return Ok(true);
        }
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.jj_3_31()? {
                self.scanpos = xsp;
                break;
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathsum_4288_5_541(&mut self) -> La {
        if self.jj_3R_mathproduct_4325_2_564()? {
            return Ok(true);
        }
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.jj_3_30()? {
                self.scanpos = xsp;
                break;
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathcalc_4256_5_502(&mut self) -> La {
        if self.scan(kind::FUNCTIONCALC)? {
            return Ok(true);
        }
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.scan(kind::S)? {
                self.scanpos = xsp;
                break;
            }
        }
        if self.jj_3R_mathsum_4288_5_541()? {
            return Ok(true);
        }
        loop {
            xsp = self.scanpos;
            if self.scan(kind::S)? {
                self.scanpos = xsp;
                break;
            }
        }
        if self.scan(kind::RPAREN)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathclamp_4237_5_504(&mut self) -> La {
        if self.scan(kind::FUNCTIONCLAMP)? {
            return Ok(true);
        }
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.scan(kind::S)? {
                self.scanpos = xsp;
                break;
            }
        }
        if self.jj_3R_mathsum_4288_5_541()? {
            return Ok(true);
        }
        loop {
            xsp = self.scanpos;
            if self.scan(kind::S)? {
                self.scanpos = xsp;
                break;
            }
        }
        if self.scan(kind::COMMA)? {
            return Ok(true);
        }
        loop {
            xsp = self.scanpos;
            if self.scan(kind::S)? {
                self.scanpos = xsp;
                break;
            }
        }
        if self.jj_3R_mathsum_4288_5_541()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathfunction2_4220_20_593(&mut self) -> La {
        if self.scan(kind::COMMA)? {
            return Ok(true);
        }
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.scan(kind::S)? {
                self.scanpos = xsp;
                break;
            }
        }
        if self.jj_3R_mathsum_4288_5_541()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathfunction2_4217_5_566(&mut self) -> La {
        if self.scan(kind::FUNCTIONMATH2)? {
            return Ok(true);
        }
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.scan(kind::S)? {
                self.scanpos = xsp;
                break;
            }
        }
        if self.jj_3R_mathsum_4288_5_541()? {
            return Ok(true);
        }
        loop {
            xsp = self.scanpos;
            if self.scan(kind::S)? {
                self.scanpos = xsp;
                break;
            }
        }
        xsp = self.scanpos;
        if self.jj_3R_mathfunction2_4220_20_593()? {
            self.scanpos = xsp;
        }
        if self.scan(kind::RPAREN)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathfunction_4151_71_545(&mut self) -> La {
        if self.jj_3R_mathfunctionround_4182_5_568()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathfunction1_4201_5_565(&mut self) -> La {
        if self.scan(kind::FUNCTIONMATH1)? {
            return Ok(true);
        }
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.scan(kind::S)? {
                self.scanpos = xsp;
                break;
            }
        }
        if self.jj_3R_mathsum_4288_5_541()? {
            return Ok(true);
        }
        loop {
            xsp = self.scanpos;
            if self.scan(kind::S)? {
                self.scanpos = xsp;
                break;
            }
        }
        if self.scan(kind::RPAREN)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathfunctionround_4185_20_595(&mut self) -> La {
        if self.scan(kind::COMMA)? {
            return Ok(true);
        }
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.scan(kind::S)? {
                self.scanpos = xsp;
                break;
            }
        }
        if self.jj_3R_mathsum_4288_5_541()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathfunction_4151_51_544(&mut self) -> La {
        if self.jj_3R_mathfunctionn_4164_5_567()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathfunctionround_4184_8_575(&mut self) -> La {
        if self.jj_3R_mathsum_4288_5_541()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathfunctionn_4167_20_594(&mut self) -> La {
        if self.scan(kind::COMMA)? {
            return Ok(true);
        }
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.scan(kind::S)? {
                self.scanpos = xsp;
                break;
            }
        }
        if self.jj_3R_mathsum_4288_5_541()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathfunctionround_4182_5_568(&mut self) -> La {
        if self.scan(kind::FUNCTIONROUND)? {
            return Ok(true);
        }
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.scan(kind::S)? {
                self.scanpos = xsp;
                break;
            }
        }
        xsp = self.scanpos;
        if self.jj_3_29()? {
            self.scanpos = xsp;
            if self.jj_3R_mathfunctionround_4184_8_575()? {
                return Ok(true);
            }
        }
        loop {
            xsp = self.scanpos;
            if self.scan(kind::S)? {
                self.scanpos = xsp;
                break;
            }
        }
        loop {
            xsp = self.scanpos;
            if self.jj_3R_mathfunctionround_4185_20_595()? {
                self.scanpos = xsp;
                break;
            }
        }
        if self.scan(kind::RPAREN)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathfunction_4151_31_543(&mut self) -> La {
        if self.jj_3R_mathfunction2_4217_5_566()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathfunctionn_4164_5_567(&mut self) -> La {
        if self.scan(kind::FUNCTIONMATHN)? {
            return Ok(true);
        }
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.scan(kind::S)? {
                self.scanpos = xsp;
                break;
            }
        }
        if self.jj_3R_mathsum_4288_5_541()? {
            return Ok(true);
        }
        loop {
            xsp = self.scanpos;
            if self.scan(kind::S)? {
                self.scanpos = xsp;
                break;
            }
        }
        loop {
            xsp = self.scanpos;
            if self.jj_3R_mathfunctionn_4167_20_594()? {
                self.scanpos = xsp;
                break;
            }
        }
        if self.scan(kind::RPAREN)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathfunction_4151_11_542(&mut self) -> La {
        if self.jj_3R_mathfunction1_4201_5_565()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathfunction_4151_9_503(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_mathfunction_4151_11_542()? {
            self.scanpos = xsp;
            if self.jj_3R_mathfunction_4151_31_543()? {
                self.scanpos = xsp;
                if self.jj_3R_mathfunction_4151_51_544()? {
                    self.scanpos = xsp;
                    if self.jj_3R_mathfunction_4151_71_545()? {
                        return Ok(true);
                    }
                }
            }
        }
        Ok(false)
    }
}
