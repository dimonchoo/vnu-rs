//! Lookahead routines for `attr()`, `env()`, `var()`, `anchor()` and generic functions.

#![allow(non_snake_case, clippy::needless_late_init)]

use crate::lexer::kind;
use crate::parser::{La, Parser};

impl Parser {
    pub(in crate::parser) fn jj_3R_function_4573_5_507(&mut self) -> La {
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
        xsp = self.scanpos;
        if self.jj_3_34()? {
            self.scanpos = xsp;
            if self.jj_3R_function_4658_12_547()? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_functionanchor_4557_3_506(&mut self) -> La {
        let mut xsp;
        xsp = self.scanpos;
        if self.scan(kind::FUNCTIONANCHOR)? {
            self.scanpos = xsp;
            if self.scan(kind::FUNCTIONANCHORSIZE)? {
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
        if self.jj_3R_functionanchor_4557_62_546()? {
            self.scanpos = xsp;
        }
        if self.scan(kind::RPAREN)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_functionvar_4522_5_598(&mut self) -> La {
        if self.scan(kind::COMMA)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_functionvar_4519_3_471(&mut self) -> La {
        if self.scan(kind::FUNCTIONVAR)? {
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
        if self.scan(kind::DASHED_IDENT)? {
            return Ok(true);
        }
        loop {
            xsp = self.scanpos;
            if self.jj_3R_functionvar_4522_5_598()? {
                self.scanpos = xsp;
                break;
            }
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

    pub(in crate::parser) fn jj_3R_attr_4473_26_597(&mut self) -> La {
        if self.scan(kind::COMMA)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_functionenv_4493_5_600(&mut self) -> La {
        if self.scan(kind::COMMA)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_functionenv_4492_6_599(&mut self) -> La {
        if self.jj_3R_term_3962_5_305()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_functionenv_4488_3_472(&mut self) -> La {
        if self.scan(kind::FUNCTIONENV)? {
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
        if self.scan(kind::IDENT)? {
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
            if self.jj_3R_functionenv_4492_6_599()? {
                self.scanpos = xsp;
                break;
            }
        }
        xsp = self.scanpos;
        if self.jj_3R_functionenv_4493_5_600()? {
            self.scanpos = xsp;
        }
        if self.scan(kind::RPAREN)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_attr_4471_13_601(&mut self) -> La {
        if self.jj_3R_ident_1114_5_303()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_attr_4471_11_596(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_attr_4471_13_601()? {
            self.scanpos = xsp;
            if self.scan(167)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_attr_4467_5_505(&mut self) -> La {
        if self.scan(kind::FUNCTIONATTR)? {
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
        if self.jj_3R_ident_1114_5_303()? {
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
        if self.jj_3R_attr_4471_11_596()? {
            self.scanpos = xsp;
        }
        xsp = self.scanpos;
        if self.jj_3R_attr_4473_26_597()? {
            self.scanpos = xsp;
        }
        if self.scan(kind::RPAREN)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_hashident_4679_5_508(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.scan(kind::HASHIDENT)? {
            self.scanpos = xsp;
            if self.scan(kind::HASH)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_function_4658_12_547(&mut self) -> La {
        if self.jj_3R_ident_1114_5_303()? {
            return Ok(true);
        }
        if self.scan(kind::EQ)? {
            return Ok(true);
        }
        if self.scan(kind::NUMBER)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_functionanchor_4557_62_546(&mut self) -> La {
        if self.jj_3R_expr_3886_3_356()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_function_4573_45_313(&mut self) -> La {
        if self.jj_3R_expr_3886_3_356()? {
            return Ok(true);
        }
        Ok(false)
    }
}
