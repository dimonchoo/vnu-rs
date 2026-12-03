//! Lookahead routines for expressions and terms.

#![allow(non_snake_case, clippy::needless_late_init)]

use crate::lexer::kind;
use crate::parser::{La, Parser};

impl Parser {
    pub(in crate::parser) fn jj_3R_term_4051_11_439(&mut self) -> La {
        if self.scan(kind::UNICODERANGE)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_4046_11_438(&mut self) -> La {
        if self.scan(kind::URL)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_4045_11_437(&mut self) -> La {
        if self.jj_3R_hashident_4679_5_508()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_4044_11_436(&mut self) -> La {
        if self.scan(kind::DASHED_IDENT)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_4021_11_435(&mut self) -> La {
        if self.jj_3R_ident_1114_5_303()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_4020_11_434(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.scan(kind::RBRACKET)? {
            self.scanpos = xsp;
            if self.scan(kind::LBRACKET)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_4019_11_433(&mut self) -> La {
        if self.scan(kind::DIV)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_4018_11_432(&mut self) -> La {
        if self.scan(kind::STRING)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_4017_11_431(&mut self) -> La {
        if self.jj_3R_function_4573_5_507()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_4016_11_430(&mut self) -> La {
        if self.jj_3R_functionanchor_4557_3_506()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_4015_11_429(&mut self) -> La {
        if self.jj_3R_functionenv_4488_3_472()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_4014_11_428(&mut self) -> La {
        if self.jj_3R_functionvar_4519_3_471()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_4013_11_427(&mut self) -> La {
        if self.jj_3R_attr_4467_5_505()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_4012_11_426(&mut self) -> La {
        if self.jj_3R_mathclamp_4237_5_504()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_4011_11_425(&mut self) -> La {
        if self.jj_3R_mathfunction_4151_9_503()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_4010_11_424(&mut self) -> La {
        if self.jj_3R_mathcalc_4256_5_502()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_4010_9_345(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_term_4010_11_424()? {
            self.scanpos = xsp;
            if self.jj_3R_term_4011_11_425()? {
                self.scanpos = xsp;
                if self.jj_3R_term_4012_11_426()? {
                    self.scanpos = xsp;
                    if self.jj_3R_term_4013_11_427()? {
                        self.scanpos = xsp;
                        if self.jj_3R_term_4014_11_428()? {
                            self.scanpos = xsp;
                            if self.jj_3R_term_4015_11_429()? {
                                self.scanpos = xsp;
                                if self.jj_3R_term_4016_11_430()? {
                                    self.scanpos = xsp;
                                    if self.jj_3R_term_4017_11_431()? {
                                        self.scanpos = xsp;
                                        if self.jj_3R_term_4018_11_432()? {
                                            self.scanpos = xsp;
                                            if self.jj_3R_term_4019_11_433()? {
                                                self.scanpos = xsp;
                                                if self.jj_3R_term_4020_11_434()? {
                                                    self.scanpos = xsp;
                                                    if self.jj_3R_term_4021_11_435()? {
                                                        self.scanpos = xsp;
                                                        if self.jj_3R_term_4044_11_436()? {
                                                            self.scanpos = xsp;
                                                            if self.jj_3R_term_4045_11_437()? {
                                                                self.scanpos = xsp;
                                                                if self.jj_3R_term_4046_11_438()? {
                                                                    self.scanpos = xsp;
                                                                    if self
                                                                        .jj_3R_term_4051_11_439()?
                                                                    {
                                                                        return Ok(true);
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_4000_11_423(&mut self) -> La {
        if self.scan(kind::DIMEN_9)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_3992_11_422(&mut self) -> La {
        if self.scan(kind::IMPORTANT_NOT)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_3984_11_421(&mut self) -> La {
        if self.scan(kind::PROGID)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_3975_11_420(&mut self) -> La {
        if self.scan(kind::DIMEN)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_3974_11_419(&mut self) -> La {
        if self.scan(kind::SPL)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_3973_11_418(&mut self) -> La {
        if self.scan(kind::ST)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_3972_11_417(&mut self) -> La {
        if self.scan(kind::RESOLUTION)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_3971_11_416(&mut self) -> La {
        if self.scan(kind::FREQ)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_3970_11_415(&mut self) -> La {
        if self.scan(kind::TIME)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_3969_11_414(&mut self) -> La {
        if self.scan(kind::ANGLE)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_3968_11_413(&mut self) -> La {
        if self.scan(kind::FLEX)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_3967_11_412(&mut self) -> La {
        if self.scan(kind::ABSOLUTLENGTH)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_3966_11_411(&mut self) -> La {
        if self.scan(kind::RELVIEWLENGTH)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_3965_11_410(&mut self) -> La {
        if self.scan(kind::RELFONTLENGTH)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_3964_11_409(&mut self) -> La {
        if self.scan(kind::PERCENTAGE)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_3963_11_408(&mut self) -> La {
        if self.scan(kind::NUMBER)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_3962_11_407(&mut self) -> La {
        if self.jj_3R_unaryOperator_2601_5_322()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_3962_7_344(&mut self) -> La {
        let mut xsp;
        xsp = self.scanpos;
        if self.jj_3R_term_3962_11_407()? {
            self.scanpos = xsp;
        }
        xsp = self.scanpos;
        if self.jj_3R_term_3963_11_408()? {
            self.scanpos = xsp;
            if self.jj_3R_term_3964_11_409()? {
                self.scanpos = xsp;
                if self.jj_3R_term_3965_11_410()? {
                    self.scanpos = xsp;
                    if self.jj_3R_term_3966_11_411()? {
                        self.scanpos = xsp;
                        if self.jj_3R_term_3967_11_412()? {
                            self.scanpos = xsp;
                            if self.jj_3R_term_3968_11_413()? {
                                self.scanpos = xsp;
                                if self.jj_3R_term_3969_11_414()? {
                                    self.scanpos = xsp;
                                    if self.jj_3R_term_3970_11_415()? {
                                        self.scanpos = xsp;
                                        if self.jj_3R_term_3971_11_416()? {
                                            self.scanpos = xsp;
                                            if self.jj_3R_term_3972_11_417()? {
                                                self.scanpos = xsp;
                                                if self.jj_3R_term_3973_11_418()? {
                                                    self.scanpos = xsp;
                                                    if self.jj_3R_term_3974_11_419()? {
                                                        self.scanpos = xsp;
                                                        if self.jj_3R_term_3975_11_420()? {
                                                            self.scanpos = xsp;
                                                            if self.jj_3R_term_3984_11_421()? {
                                                                self.scanpos = xsp;
                                                                if self.jj_3R_term_3992_11_422()? {
                                                                    self.scanpos = xsp;
                                                                    if self
                                                                        .jj_3R_term_4000_11_423()?
                                                                    {
                                                                        return Ok(true);
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_term_3962_5_305(&mut self) -> La {
        let mut xsp;
        xsp = self.scanpos;
        if self.jj_3R_term_3962_7_344()? {
            self.scanpos = xsp;
            if self.jj_3R_term_4010_9_345()? {
                return Ok(true);
            }
        }
        loop {
            xsp = self.scanpos;
            if self.jj_3_27()? {
                self.scanpos = xsp;
                break;
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_expr_3886_3_356(&mut self) -> La {
        if self.jj_3R_term_3962_5_305()? {
            return Ok(true);
        }
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.jj_3_24()? {
                self.scanpos = xsp;
                break;
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_expression_3874_11_591(&mut self) -> La {
        if self.jj_3R_ident_1114_5_303()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_expression_3873_11_590(&mut self) -> La {
        if self.scan(kind::STRING)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_expression_3872_11_589(&mut self) -> La {
        if self.scan(kind::DIMEN)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_expression_3870_11_588(&mut self) -> La {
        if self.scan(kind::PERCENTAGE)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_expression_3869_11_587(&mut self) -> La {
        if self.scan(kind::NUMBER)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_expression_3868_11_586(&mut self) -> La {
        if self.scan(kind::MINUS)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_expression_3867_9_585(&mut self) -> La {
        if self.scan(kind::PLUS)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_expression_3867_7_581(&mut self) -> La {
        let mut xsp;
        xsp = self.scanpos;
        if self.jj_3R_expression_3867_9_585()? {
            self.scanpos = xsp;
            if self.jj_3R_expression_3868_11_586()? {
                self.scanpos = xsp;
                if self.jj_3R_expression_3869_11_587()? {
                    self.scanpos = xsp;
                    if self.jj_3R_expression_3870_11_588()? {
                        self.scanpos = xsp;
                        if self.jj_3R_expression_3872_11_589()? {
                            self.scanpos = xsp;
                            if self.jj_3R_expression_3873_11_590()? {
                                self.scanpos = xsp;
                                if self.jj_3R_expression_3874_11_591()? {
                                    return Ok(true);
                                }
                            }
                        }
                    }
                }
            }
        }
        loop {
            xsp = self.scanpos;
            if self.scan(kind::S)? {
                self.scanpos = xsp;
                break;
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_expression_3867_5_574(&mut self) -> La {
        let mut xsp;
        if self.jj_3R_expression_3867_7_581()? {
            return Ok(true);
        }
        loop {
            xsp = self.scanpos;
            if self.jj_3R_expression_3867_7_581()? {
                self.scanpos = xsp;
                break;
            }
        }
        Ok(false)
    }
}
