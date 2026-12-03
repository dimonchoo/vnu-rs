//! Lookahead routines for `@supports` conditions.

#![allow(non_snake_case, clippy::needless_late_init)]

use crate::lexer::kind;
use crate::parser::{La, Parser};

impl Parser {
    pub(in crate::parser) fn jj_3R_supports_1513_5_484(&mut self) -> La {
        if self.scan(kind::SUPPORTS_SYM)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_supports_condition_in_parens_1618_7_480(&mut self) -> La {
        if self.jj_3R_function_4573_5_507()? {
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

    pub(in crate::parser) fn jj_3R_supports_condition_in_parens_1617_7_479(&mut self) -> La {
        if self.scan(kind::FUNCTIONATRULE)? {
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
        if self.jj_3R_at_keyword_1579_4_531()? {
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

    pub(in crate::parser) fn jj_3R_supports_condition_in_parens_1616_7_478(&mut self) -> La {
        if self.scan(kind::FUNCTIONSELECTOR)? {
            return Ok(true);
        }
        if self.jj_3R_complex_selector_3096_9_475()? {
            return Ok(true);
        }
        if self.scan(kind::RPAREN)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_supports_condition_in_parens_1610_11_530(&mut self) -> La {
        if self.jj_3R_function_4573_5_507()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_supports_condition_in_parens_1609_11_529(&mut self) -> La {
        if self.scan(kind::FUNCTIONATRULE)? {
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
        if self.jj_3R_at_keyword_1579_4_531()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_supports_condition_in_parens_1608_11_528(&mut self) -> La {
        if self.scan(kind::FUNCTIONSELECTOR)? {
            return Ok(true);
        }
        if self.jj_3R_complex_selector_3096_9_475()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_supports_condition_in_parens_1607_11_527(&mut self) -> La {
        if self.jj_3R_declaration_3788_1_327()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_supports_condition_1557_59_533(&mut self) -> La {
        if self.scan(kind::OR)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_supports_condition_1557_57_482(&mut self) -> La {
        let mut xsp;
        if self.jj_3R_supports_condition_1557_59_533()? {
            return Ok(true);
        }
        loop {
            xsp = self.scanpos;
            if self.jj_3R_supports_condition_1557_59_533()? {
                self.scanpos = xsp;
                break;
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_supports_condition_in_parens_1605_5_361(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_supports_condition_in_parens_1605_5_477()? {
            self.scanpos = xsp;
            if self.jj_3R_supports_condition_in_parens_1616_7_478()? {
                self.scanpos = xsp;
                if self.jj_3R_supports_condition_in_parens_1617_7_479()? {
                    self.scanpos = xsp;
                    if self.jj_3R_supports_condition_in_parens_1618_7_480()? {
                        return Ok(true);
                    }
                }
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_supports_condition_in_parens_1605_5_477(&mut self) -> La {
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
        if self.jj_3_5()? {
            self.scanpos = xsp;
            if self.jj_3R_supports_condition_in_parens_1607_11_527()? {
                self.scanpos = xsp;
                if self.jj_3R_supports_condition_in_parens_1608_11_528()? {
                    self.scanpos = xsp;
                    if self.jj_3R_supports_condition_in_parens_1609_11_529()? {
                        self.scanpos = xsp;
                        if self.jj_3R_supports_condition_in_parens_1610_11_530()? {
                            return Ok(true);
                        }
                    }
                }
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_supports_condition_1549_60_532(&mut self) -> La {
        if self.scan(kind::AND)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_supports_condition_1549_58_362(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_supports_condition_1549_58_481()? {
            self.scanpos = xsp;
            if self.jj_3R_supports_condition_1557_57_482()? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_supports_condition_1549_58_481(&mut self) -> La {
        let mut xsp;
        if self.jj_3R_supports_condition_1549_60_532()? {
            return Ok(true);
        }
        loop {
            xsp = self.scanpos;
            if self.jj_3R_supports_condition_1549_60_532()? {
                self.scanpos = xsp;
                break;
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_at_keyword_1579_4_531(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.scan(kind::PAGE_SYM)? {
            self.scanpos = xsp;
            if self.scan(kind::PAGE_TOP_LEFT_CORNER)? {
                self.scanpos = xsp;
                if self.scan(82)? {
                    self.scanpos = xsp;
                    if self.scan(83)? {
                        self.scanpos = xsp;
                        if self.scan(84)? {
                            self.scanpos = xsp;
                            if self.scan(85)? {
                                self.scanpos = xsp;
                                if self.scan(86)? {
                                    self.scanpos = xsp;
                                    if self.scan(87)? {
                                        self.scanpos = xsp;
                                        if self.scan(88)? {
                                            self.scanpos = xsp;
                                            if self.scan(89)? {
                                                self.scanpos = xsp;
                                                if self.scan(90)? {
                                                    self.scanpos = xsp;
                                                    if self.scan(91)? {
                                                        self.scanpos = xsp;
                                                        if self.scan(92)? {
                                                            self.scanpos = xsp;
                                                            if self.scan(93)? {
                                                                self.scanpos = xsp;
                                                                if self.scan(94)? {
                                                                    self.scanpos = xsp;
                                                                    if self.scan(95)? {
                                                                        self.scanpos = xsp;
                                                                        if self.scan(
                                                                            kind::PAGE_RIGHT_BOTTOM,
                                                                        )? {
                                                                            self.scanpos = xsp;
                                                                            if self.scan(
                                                                                kind::FONT_FACE_SYM,
                                                                            )? {
                                                                                self.scanpos = xsp;
                                                                                if self.scan(kind::FONT_FEATURE_VALUES_SYM)? {
                                                                                    self.scanpos = xsp;
                                                                                    if self.scan(kind::FONT_PALETTE_VALUES_SYM)? {
                                                                                        self.scanpos = xsp;
                                                                                        if self.scan(kind::POSITION_TRY_SYM)? {
                                                                                            self.scanpos = xsp;
                                                                                            if self.scan(kind::STYLISTIC_SYM)? {
                                                                                                self.scanpos = xsp;
                                                                                                if self.scan(kind::HISTORICAL_FORMS_SYM)? {
                                                                                                    self.scanpos = xsp;
                                                                                                    if self.scan(kind::STYLESET_SYM)? {
                                                                                                        self.scanpos = xsp;
                                                                                                        if self.scan(kind::CHARACTER_VARIANT_SYM)? {
                                                                                                            self.scanpos = xsp;
                                                                                                            if self.scan(kind::SWASH_SYM)? {
                                                                                                                self.scanpos = xsp;
                                                                                                                if self.scan(kind::ORNAMENTS_SYM)? {
                                                                                                                    self.scanpos = xsp;
                                                                                                                    if self.scan(kind::ANNOTATION_SYM)? {
                                                                                                                        self.scanpos = xsp;
                                                                                                                        if self.scan(kind::IMPORT_SYM)? {
                                                                                                                            self.scanpos = xsp;
                                                                                                                            if self.scan(kind::NAMESPACE_SYM)? {
                                                                                                                                self.scanpos = xsp;
                                                                                                                                if self.scan(kind::MEDIA_SYM)? {
                                                                                                                                    self.scanpos = xsp;
                                                                                                                                    if self.scan(kind::KEYFRAMES_SYM)? {
                                                                                                                                        self.scanpos = xsp;
                                                                                                                                        if self.scan(kind::PREF_SYM)? {
                                                                                                                                            self.scanpos = xsp;
                                                                                                                                            if self.scan(kind::COLOR_PROFILE)? {
                                                                                                                                                self.scanpos = xsp;
                                                                                                                                                if self.scan(kind::A_COUNTER)? {
                                                                                                                                                    self.scanpos = xsp;
                                                                                                                                                    if self.scan(kind::COUNTER_STYLE_SYM)? {
                                                                                                                                                        self.scanpos = xsp;
                                                                                                                                                        if self.scan(kind::LAYER_SYM)? {
                                                                                                                                                            self.scanpos = xsp;
                                                                                                                                                            if self.scan(kind::SCOPE_SYM)? {
                                                                                                                                                                self.scanpos = xsp;
                                                                                                                                                                if self.scan(kind::PHONETIC_ALPHABET_SYM)? {
                                                                                                                                                                    self.scanpos = xsp;
                                                                                                                                                                    if self.scan(kind::SUPPORTS_SYM)? {
                                                                                                                                                                        self.scanpos = xsp;
                                                                                                                                                                        if self.scan(kind::VIEWPORT_SYM)? {
                                                                                                                                                                            self.scanpos = xsp;
                                                                                                                                                                            if self.scan(kind::ATKEYWORD)? {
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

    pub(in crate::parser) fn jj_3R_supports_condition_1549_8_320(&mut self) -> La {
        if self.jj_3R_supports_condition_in_parens_1605_5_361()? {
            return Ok(true);
        }
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_supports_condition_1549_58_362()? {
            self.scanpos = xsp;
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_supports_condition_1548_5_319(&mut self) -> La {
        if self.scan(kind::NOT)? {
            return Ok(true);
        }
        let mut xsp;
        if self.scan(kind::S)? {
            return Ok(true);
        }
        loop {
            xsp = self.scanpos;
            if self.scan(kind::S)? {
                self.scanpos = xsp;
                break;
            }
        }
        if self.jj_3R_supports_condition_in_parens_1605_5_361()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_supports_condition_1548_5_281(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_supports_condition_1548_5_319()? {
            self.scanpos = xsp;
            if self.jj_3R_supports_condition_1549_8_320()? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
