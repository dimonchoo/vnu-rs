//! Lookahead routines for pseudo-class and pseudo-element selectors.

#![allow(non_snake_case, clippy::needless_late_init, clippy::needless_return)]

use crate::lexer::kind;
use crate::parser::{La, Parser};

impl Parser {
    pub(in crate::parser) fn jj_3R_pseudo_class_selector_3617_113_571(&mut self) -> La {
        self.la = 0;
        self.scanpos = self.lastpos;
        return Ok(false);
    }

    pub(in crate::parser) fn jj_3R_pseudo_class_selector_3631_49_573(&mut self) -> La {
        self.la = 0;
        self.scanpos = self.lastpos;
        return Ok(false);
    }

    pub(in crate::parser) fn jj_3R_pseudo_class_selector_3617_47_580(&mut self) -> La {
        if self.jj_3R_ident_1114_5_303()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_pseudo_class_selector_3641_15_399(&mut self) -> La {
        if self.scan(kind::FUNCTION)? {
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
        if self.jj_3R_expression_3867_5_574()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_pseudo_class_selector_3631_19_572(&mut self) -> La {
        if self.jj_3R_anplusb_2615_9_579()? {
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
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_pseudo_class_selector_3630_15_398(&mut self) -> La {
        let mut xsp;
        xsp = self.scanpos;
        if self.scan(kind::FUNCTIONNTHCOL)? {
            self.scanpos = xsp;
            if self.scan(kind::FUNCTIONNTHLASTCOL)? {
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
        xsp = self.scanpos;
        if self.jj_3R_pseudo_class_selector_3631_19_572()? {
            self.scanpos = xsp;
            if self.jj_3R_pseudo_class_selector_3631_49_573()? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_pseudo_class_selector_3617_19_570(&mut self) -> La {
        if self.jj_3R_anplusb_2615_9_579()? {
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
        if self.jj_3R_pseudo_class_selector_3617_47_580()? {
            self.scanpos = xsp;
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_pseudo_class_selector_3616_15_397(&mut self) -> La {
        let mut xsp;
        xsp = self.scanpos;
        if self.scan(kind::FUNCTIONNTHCHILD)? {
            self.scanpos = xsp;
            if self.scan(kind::FUNCTIONNTHLASTCHILD)? {
                self.scanpos = xsp;
                if self.scan(kind::FUNCTIONNTHOFTYPE)? {
                    self.scanpos = xsp;
                    if self.scan(kind::FUNCTIONNTHLASTOFTYPE)? {
                        return Ok(true);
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
        xsp = self.scanpos;
        if self.jj_3R_pseudo_class_selector_3617_19_570()? {
            self.scanpos = xsp;
            if self.jj_3R_pseudo_class_selector_3617_113_571()? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_pseudo_class_selector_3605_15_396(&mut self) -> La {
        let mut xsp;
        xsp = self.scanpos;
        if self.scan(kind::FUNCTIONHOST)? {
            self.scanpos = xsp;
            if self.scan(kind::FUNCTIONHOSTCONTEXT)? {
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
        if self.jj_3R_compound_selector_3182_9_295()? {
            return Ok(true);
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

    pub(in crate::parser) fn jj_3R_pseudo_class_selector_3596_15_395(&mut self) -> La {
        if self.scan(kind::FUNCTIONHAS)? {
            return Ok(true);
        }
        if self.jj_3R_relative_selector_list_2701_9_569()? {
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
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_pseudo_class_selector_3582_15_394(&mut self) -> La {
        if self.scan(kind::FUNCTIONWHERE)? {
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
        if self.jj_3R_selector_list_2680_9_358()? {
            return Ok(true);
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

    pub(in crate::parser) fn jj_3R_pseudo_class_selector_3573_15_393(&mut self) -> La {
        let mut xsp;
        xsp = self.scanpos;
        if self.scan(kind::FUNCTIONIS)? {
            self.scanpos = xsp;
            if self.scan(kind::FUNCTIONNOT)? {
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
        if self.jj_3R_selector_list_2680_9_358()? {
            return Ok(true);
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

    pub(in crate::parser) fn jj_3R_pseudo_class_selector_3563_17_392(&mut self) -> La {
        let mut xsp;
        xsp = self.scanpos;
        if self.scan(kind::FUNCTIONDIR)? {
            self.scanpos = xsp;
            if self.scan(kind::FUNCTIONLANG)? {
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
        if self.jj_3R_term_3962_5_305()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_pseudo_class_selector_3563_15_337(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_pseudo_class_selector_3563_17_392()? {
            self.scanpos = xsp;
            if self.jj_3R_pseudo_class_selector_3573_15_393()? {
                self.scanpos = xsp;
                if self.jj_3R_pseudo_class_selector_3582_15_394()? {
                    self.scanpos = xsp;
                    if self.jj_3R_pseudo_class_selector_3596_15_395()? {
                        self.scanpos = xsp;
                        if self.jj_3R_pseudo_class_selector_3605_15_396()? {
                            self.scanpos = xsp;
                            if self.jj_3R_pseudo_class_selector_3616_15_397()? {
                                self.scanpos = xsp;
                                if self.jj_3R_pseudo_class_selector_3630_15_398()? {
                                    self.scanpos = xsp;
                                    if self.jj_3R_pseudo_class_selector_3641_15_399()? {
                                        return Ok(true);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if self.scan(kind::RPAREN)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_pseudo_class_selector_3552_19_336(&mut self) -> La {
        if self.jj_3R_ident_1114_5_303()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_pseudo_class_selector_3552_9_297(&mut self) -> La {
        if self.scan(kind::COLON)? {
            return Ok(true);
        }
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_pseudo_class_selector_3552_19_336()? {
            self.scanpos = xsp;
            if self.jj_3R_pseudo_class_selector_3563_15_337()? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_pseudo_element_selector_3517_11_335(&mut self) -> La {
        if self.scan(kind::FUNCTION)? {
            return Ok(true);
        }
        self.la = 0;
        self.scanpos = self.lastpos;
        return Ok(false);
    }

    pub(in crate::parser) fn jj_3R_pseudo_element_selector_3490_31_333(&mut self) -> La {
        if self.jj_3R_ident_1114_5_303()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_pseudo_element_selector_3506_11_334(&mut self) -> La {
        if self.scan(kind::FUNCTIONSLOTTED)? {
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
        if self.jj_3R_compound_selector_3182_9_295()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_pseudo_element_selector_3490_9_296(&mut self) -> La {
        if self.scan(kind::PSEUDOELEMENT_SYM)? {
            return Ok(true);
        }
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_pseudo_element_selector_3490_31_333()? {
            self.scanpos = xsp;
            if self.jj_3R_pseudo_element_selector_3506_11_334()? {
                self.scanpos = xsp;
                if self.jj_3R_pseudo_element_selector_3517_11_335()? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}
