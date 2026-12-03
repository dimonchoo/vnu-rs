//! Lookahead routines for the units accepted inside math functions.

#![allow(non_snake_case, clippy::needless_late_init)]

use crate::lexer::kind;
use crate::parser::{La, Parser};

impl Parser {
    pub(in crate::parser) fn jj_3R_mathunit_4437_39_516(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.scan(kind::NUMBER)? {
            self.scanpos = xsp;
            if self.scan(kind::IDENT)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathunit_4454_7_470(&mut self) -> La {
        if self.jj_3R_functionanchor_4557_3_506()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathunit_4453_7_469(&mut self) -> La {
        if self.jj_3R_functionenv_4488_3_472()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathunit_4452_7_468(&mut self) -> La {
        if self.jj_3R_functionvar_4519_3_471()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathunit_4451_7_467(&mut self) -> La {
        if self.jj_3R_attr_4467_5_505()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathunit_4450_7_466(&mut self) -> La {
        if self.jj_3R_mathclamp_4237_5_504()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathunit_4449_7_465(&mut self) -> La {
        if self.jj_3R_mathfunction_4151_9_503()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathunit_4448_7_464(&mut self) -> La {
        if self.jj_3R_mathcalc_4256_5_502()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathunit_4447_7_463(&mut self) -> La {
        if self.scan(kind::LPAREN)? {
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

    pub(in crate::parser) fn jj_3R_mathunit_4445_7_524(&mut self) -> La {
        if self.scan(kind::FREQ)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathunit_4444_7_523(&mut self) -> La {
        if self.scan(kind::TIME)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathunit_4443_7_522(&mut self) -> La {
        if self.scan(kind::ANGLE)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathunit_4442_7_521(&mut self) -> La {
        if self.scan(kind::FLEX)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathunit_4441_7_520(&mut self) -> La {
        if self.scan(kind::ABSOLUTLENGTH)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathunit_4440_7_519(&mut self) -> La {
        if self.scan(kind::RELVIEWLENGTH)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathunit_4437_9_515(&mut self) -> La {
        if self.jj_3R_unaryOperator_2601_5_322()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathunit_4439_7_518(&mut self) -> La {
        if self.scan(kind::RELFONTLENGTH)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathunit_4438_7_517(&mut self) -> La {
        if self.scan(kind::PERCENTAGE)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathunit_4437_7_462(&mut self) -> La {
        let mut xsp;
        xsp = self.scanpos;
        if self.jj_3R_mathunit_4437_9_515()? {
            self.scanpos = xsp;
        }
        xsp = self.scanpos;
        if self.jj_3R_mathunit_4437_39_516()? {
            self.scanpos = xsp;
            if self.jj_3R_mathunit_4438_7_517()? {
                self.scanpos = xsp;
                if self.jj_3R_mathunit_4439_7_518()? {
                    self.scanpos = xsp;
                    if self.jj_3R_mathunit_4440_7_519()? {
                        self.scanpos = xsp;
                        if self.jj_3R_mathunit_4441_7_520()? {
                            self.scanpos = xsp;
                            if self.jj_3R_mathunit_4442_7_521()? {
                                self.scanpos = xsp;
                                if self.jj_3R_mathunit_4443_7_522()? {
                                    self.scanpos = xsp;
                                    if self.jj_3R_mathunit_4444_7_523()? {
                                        self.scanpos = xsp;
                                        if self.jj_3R_mathunit_4445_7_524()? {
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
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mathunit_4437_5_349(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_mathunit_4437_7_462()? {
            self.scanpos = xsp;
            if self.jj_3R_mathunit_4447_7_463()? {
                self.scanpos = xsp;
                if self.jj_3R_mathunit_4448_7_464()? {
                    self.scanpos = xsp;
                    if self.jj_3R_mathunit_4449_7_465()? {
                        self.scanpos = xsp;
                        if self.jj_3R_mathunit_4450_7_466()? {
                            self.scanpos = xsp;
                            if self.jj_3R_mathunit_4451_7_467()? {
                                self.scanpos = xsp;
                                if self.jj_3R_mathunit_4452_7_468()? {
                                    self.scanpos = xsp;
                                    if self.jj_3R_mathunit_4453_7_469()? {
                                        self.scanpos = xsp;
                                        if self.jj_3R_mathunit_4454_7_470()? {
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
        Ok(false)
    }
}
