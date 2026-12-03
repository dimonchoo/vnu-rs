//! Lookahead routines for media queries and media expressions.

#![allow(non_snake_case, clippy::needless_late_init)]

use crate::lexer::kind;
use crate::parser::{La, Parser};

impl Parser {
    pub(in crate::parser) fn jj_3R_mediaexpression_1484_7_553(&mut self) -> La {
        if self.scan(kind::COLON)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaexpression_1477_5_526(&mut self) -> La {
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
        xsp = self.scanpos;
        if self.jj_3R_mediaexpression_1484_7_553()? {
            self.scanpos = xsp;
        }
        if self.scan(kind::RPAREN)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediainparens_1467_5_359(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3_3()? {
            self.scanpos = xsp;
            if self.jj_3_4()? {
                self.scanpos = xsp;
                if self.jj_3R_mediainparens_1467_166_476()? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediacondition_1447_9_317(&mut self) -> La {
        if self.jj_3R_mediainparens_1467_5_359()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediacondition_1446_5_316(&mut self) -> La {
        if self.scan(kind::NOT)? {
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
        if self.jj_3R_mediainparens_1467_5_359()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediacondition_1446_5_279(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_mediacondition_1446_5_316()? {
            self.scanpos = xsp;
            if self.jj_3R_mediacondition_1447_9_317()? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_ratio_1414_4_548(&mut self) -> La {
        if self.scan(kind::NUMBER)? {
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
        if self.scan(kind::DIV)? {
            return Ok(true);
        }
        loop {
            xsp = self.scanpos;
            if self.scan(kind::S)? {
                self.scanpos = xsp;
                break;
            }
        }
        if self.scan(kind::NUMBER)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_media_1363_5_483(&mut self) -> La {
        if self.scan(kind::MEDIA_SYM)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4141_7_461(&mut self) -> La {
        if self.scan(kind::UNICODERANGE)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4136_7_460(&mut self) -> La {
        if self.scan(kind::URL)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4135_7_459(&mut self) -> La {
        if self.jj_3R_hashident_4679_5_508()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4110_9_457(&mut self) -> La {
        if self.scan(kind::STRING)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4111_6_458(&mut self) -> La {
        if self.jj_3R_ident_1114_5_303()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4108_9_514(&mut self) -> La {
        if self.jj_3R_mathclamp_4237_5_504()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4110_6_347(&mut self) -> La {
        let mut xsp;
        xsp = self.scanpos;
        if self.jj_3R_mediaterm_4110_9_457()? {
            self.scanpos = xsp;
            if self.jj_3R_mediaterm_4111_6_458()? {
                self.scanpos = xsp;
                if self.jj_3R_mediaterm_4135_7_459()? {
                    self.scanpos = xsp;
                    if self.jj_3R_mediaterm_4136_7_460()? {
                        self.scanpos = xsp;
                        if self.jj_3R_mediaterm_4141_7_461()? {
                            return Ok(true);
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

    pub(in crate::parser) fn jj_3R_mediaterm_4107_9_513(&mut self) -> La {
        if self.jj_3R_mathfunction_4151_9_503()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4106_9_512(&mut self) -> La {
        if self.jj_3R_mathcalc_4256_5_502()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4105_9_511(&mut self) -> La {
        if self.jj_3R_function_4573_5_507()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4105_6_456(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_mediaterm_4105_9_511()? {
            self.scanpos = xsp;
            if self.jj_3R_mediaterm_4106_9_512()? {
                self.scanpos = xsp;
                if self.jj_3R_mediaterm_4107_9_513()? {
                    self.scanpos = xsp;
                    if self.jj_3R_mediaterm_4108_9_514()? {
                        return Ok(true);
                    }
                }
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4097_7_455(&mut self) -> La {
        if self.scan(kind::DIMEN_9)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4089_7_454(&mut self) -> La {
        if self.scan(kind::IMPORTANT_NOT)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4080_7_453(&mut self) -> La {
        if self.scan(kind::DIMEN)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4079_7_452(&mut self) -> La {
        if self.scan(kind::SPL)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4078_7_451(&mut self) -> La {
        if self.scan(kind::ST)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4077_7_450(&mut self) -> La {
        if self.scan(kind::RESOLUTION)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4076_7_449(&mut self) -> La {
        if self.scan(kind::FREQ)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4075_7_448(&mut self) -> La {
        if self.scan(kind::TIME)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4074_7_447(&mut self) -> La {
        if self.scan(kind::ANGLE)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4073_7_446(&mut self) -> La {
        if self.scan(kind::FLEX)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4072_7_445(&mut self) -> La {
        if self.scan(kind::ABSOLUTLENGTH)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4071_7_444(&mut self) -> La {
        if self.scan(kind::RELVIEWLENGTH)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4070_7_443(&mut self) -> La {
        if self.scan(kind::RELFONTLENGTH)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4068_7_442(&mut self) -> La {
        if self.scan(kind::PERCENTAGE)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4065_10_509(&mut self) -> La {
        if self.jj_3R_ratio_1414_4_548()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4066_9_510(&mut self) -> La {
        if self.scan(kind::NUMBER)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4065_8_441(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_mediaterm_4065_10_509()? {
            self.scanpos = xsp;
            if self.jj_3R_mediaterm_4066_9_510()? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4064_7_440(&mut self) -> La {
        if self.jj_3R_unaryOperator_2601_5_322()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4064_3_346(&mut self) -> La {
        let mut xsp;
        xsp = self.scanpos;
        if self.jj_3R_mediaterm_4064_7_440()? {
            self.scanpos = xsp;
        }
        xsp = self.scanpos;
        if self.jj_3R_mediaterm_4065_8_441()? {
            self.scanpos = xsp;
            if self.jj_3R_mediaterm_4068_7_442()? {
                self.scanpos = xsp;
                if self.jj_3R_mediaterm_4070_7_443()? {
                    self.scanpos = xsp;
                    if self.jj_3R_mediaterm_4071_7_444()? {
                        self.scanpos = xsp;
                        if self.jj_3R_mediaterm_4072_7_445()? {
                            self.scanpos = xsp;
                            if self.jj_3R_mediaterm_4073_7_446()? {
                                self.scanpos = xsp;
                                if self.jj_3R_mediaterm_4074_7_447()? {
                                    self.scanpos = xsp;
                                    if self.jj_3R_mediaterm_4075_7_448()? {
                                        self.scanpos = xsp;
                                        if self.jj_3R_mediaterm_4076_7_449()? {
                                            self.scanpos = xsp;
                                            if self.jj_3R_mediaterm_4077_7_450()? {
                                                self.scanpos = xsp;
                                                if self.jj_3R_mediaterm_4078_7_451()? {
                                                    self.scanpos = xsp;
                                                    if self.jj_3R_mediaterm_4079_7_452()? {
                                                        self.scanpos = xsp;
                                                        if self.jj_3R_mediaterm_4080_7_453()? {
                                                            self.scanpos = xsp;
                                                            if self.jj_3R_mediaterm_4089_7_454()? {
                                                                self.scanpos = xsp;
                                                                if self
                                                                    .jj_3R_mediaterm_4097_7_455()?
                                                                {
                                                                    self.scanpos = xsp;
                                                                    if self
                                                                        .jj_3R_mediaterm_4105_6_456(
                                                                        )?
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
        loop {
            xsp = self.scanpos;
            if self.scan(kind::S)? {
                self.scanpos = xsp;
                break;
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaterm_4064_3_307(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_mediaterm_4064_3_346()? {
            self.scanpos = xsp;
            if self.jj_3R_mediaterm_4110_6_347()? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediarange_3910_121_360(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.scan(kind::GREATER)? {
            self.scanpos = xsp;
            if self.scan(kind::GREATEREQ)? {
                self.scanpos = xsp;
                if self.scan(kind::EQ)? {
                    self.scanpos = xsp;
                    if self.scan(171)? {
                        self.scanpos = xsp;
                        if self.scan(173)? {
                            return Ok(true);
                        }
                    }
                }
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediaexpr_3949_5_306(&mut self) -> La {
        if self.jj_3R_mediaterm_4064_3_307()? {
            return Ok(true);
        }
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.jj_3_26()? {
                self.scanpos = xsp;
                break;
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediainparens_1467_166_476(&mut self) -> La {
        if self.jj_3R_mediaexpression_1477_5_526()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediarange_3910_9_318(&mut self) -> La {
        if self.jj_3R_mediaexpr_3949_5_306()? {
            return Ok(true);
        }
        let mut xsp;
        xsp = self.scanpos;
        if self.scan(kind::GREATER)? {
            self.scanpos = xsp;
            if self.scan(kind::GREATEREQ)? {
                self.scanpos = xsp;
                if self.scan(kind::EQ)? {
                    self.scanpos = xsp;
                    if self.scan(171)? {
                        self.scanpos = xsp;
                        if self.scan(173)? {
                            return Ok(true);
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
        if self.jj_3R_mediarange_3910_121_360()? {
            self.scanpos = xsp;
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_mediarange_3908_5_280(&mut self) -> La {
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
        xsp = self.scanpos;
        if self.jj_3_25()? {
            self.scanpos = xsp;
            if self.jj_3R_mediarange_3910_9_318()? {
                return Ok(true);
            }
        }
        if self.scan(kind::RPAREN)? {
            return Ok(true);
        }
        Ok(false)
    }
}
