//! Lookahead routines for class, id, type, attribute and nesting selectors.

#![allow(non_snake_case, clippy::needless_late_init)]

use crate::lexer::kind;
use crate::parser::{La, Parser};

impl Parser {
    pub(in crate::parser) fn jj_3R_id_selector_3724_5_537(&mut self) -> La {
        if self.scan(kind::HASH)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_id_selector_3662_3_536(&mut self) -> La {
        if self.scan(kind::HASHIDENT)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_id_selector_3662_3_498(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_id_selector_3662_3_536()? {
            self.scanpos = xsp;
            if self.jj_3R_id_selector_3724_5_537()? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_attribute_selector_3370_41_342(&mut self) -> La {
        if self.jj_3R_ident_1114_5_303()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_attribute_selector_3370_41_302(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_attribute_selector_3370_41_342()? {
            self.scanpos = xsp;
            if self.scan(kind::ANY)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_attribute_selector_3380_14_563(&mut self) -> La {
        if self.scan(kind::STRING)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_attribute_selector_3378_12_562(&mut self) -> La {
        if self.jj_3R_ident_1114_5_303()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_attribute_selector_3376_11_561(&mut self) -> La {
        if self.scan(kind::SUBSTRINGMATCH)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_attribute_selector_3375_11_560(&mut self) -> La {
        if self.scan(kind::SUFFIXMATCH)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_attribute_selector_3374_11_559(&mut self) -> La {
        if self.scan(kind::PREFIXMATCH)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_attribute_selector_3373_11_558(&mut self) -> La {
        if self.scan(kind::DASHMATCH)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_attribute_selector_3372_11_557(&mut self) -> La {
        if self.scan(kind::INCLUDES)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_attribute_selector_3371_12_556(&mut self) -> La {
        if self.scan(kind::EQ)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_attribute_selector_3371_11_540(&mut self) -> La {
        let mut xsp;
        xsp = self.scanpos;
        if self.jj_3R_attribute_selector_3371_12_556()? {
            self.scanpos = xsp;
            if self.jj_3R_attribute_selector_3372_11_557()? {
                self.scanpos = xsp;
                if self.jj_3R_attribute_selector_3373_11_558()? {
                    self.scanpos = xsp;
                    if self.jj_3R_attribute_selector_3374_11_559()? {
                        self.scanpos = xsp;
                        if self.jj_3R_attribute_selector_3375_11_560()? {
                            self.scanpos = xsp;
                            if self.jj_3R_attribute_selector_3376_11_561()? {
                                return Ok(true);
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
        xsp = self.scanpos;
        if self.jj_3R_attribute_selector_3378_12_562()? {
            self.scanpos = xsp;
            if self.jj_3R_attribute_selector_3380_14_563()? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_attribute_selector_3370_5_500(&mut self) -> La {
        if self.scan(kind::LBRACKET)? {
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
        if self.jj_3_22()? {
            self.scanpos = xsp;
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
        if self.jj_3R_attribute_selector_3371_11_540()? {
            self.scanpos = xsp;
        }
        if self.scan(kind::RBRACKET)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_type_selector_3343_7_401(&mut self) -> La {
        if self.scan(kind::ANY)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_type_selector_3340_7_400(&mut self) -> La {
        if self.jj_3R_ident_1114_5_303()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_type_selector_3311_21_341(&mut self) -> La {
        if self.jj_3R_ident_1114_5_303()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_type_selector_3311_21_301(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_type_selector_3311_21_341()? {
            self.scanpos = xsp;
            if self.scan(kind::ANY)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_type_selector_3311_5_338(&mut self) -> La {
        let mut xsp;
        xsp = self.scanpos;
        if self.jj_3_21()? {
            self.scanpos = xsp;
        }
        xsp = self.scanpos;
        if self.jj_3R_type_selector_3340_7_400()? {
            self.scanpos = xsp;
            if self.jj_3R_type_selector_3343_7_401()? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_deprecated_class_3288_5_555(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.scan(kind::RELFONTLENGTH)? {
            self.scanpos = xsp;
            if self.scan(kind::RELVIEWLENGTH)? {
                self.scanpos = xsp;
                if self.scan(kind::ABSOLUTLENGTH)? {
                    self.scanpos = xsp;
                    if self.scan(kind::ANGLE)? {
                        self.scanpos = xsp;
                        if self.scan(kind::TIME)? {
                            self.scanpos = xsp;
                            if self.scan(kind::FREQ)? {
                                self.scanpos = xsp;
                                if self.scan(kind::RESOLUTION)? {
                                    self.scanpos = xsp;
                                    if self.scan(kind::DIMEN)? {
                                        return Ok(true);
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

    pub(in crate::parser) fn jj_3R_class_selector_3223_7_539(&mut self) -> La {
        if self.jj_3R_deprecated_class_3288_5_555()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_class_selector_3211_5_538(&mut self) -> La {
        if self.scan(kind::DOT)? {
            return Ok(true);
        }
        if self.jj_3R_ident_1114_5_303()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_class_selector_3211_5_499(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_class_selector_3211_5_538()? {
            self.scanpos = xsp;
            if self.jj_3R_class_selector_3223_7_539()? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nesting_selector_3196_5_501(&mut self) -> La {
        if self.scan(168)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_subclass_selector_3083_11_406(&mut self) -> La {
        if self.jj_3R_nesting_selector_3196_5_501()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_subclass_selector_3082_11_405(&mut self) -> La {
        if self.jj_3R_pseudo_class_selector_3552_9_297()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_subclass_selector_3081_11_404(&mut self) -> La {
        if self.jj_3R_attribute_selector_3370_5_500()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_subclass_selector_3080_11_403(&mut self) -> La {
        if self.jj_3R_class_selector_3211_5_499()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_subclass_selector_3079_11_402(&mut self) -> La {
        if self.jj_3R_id_selector_3662_3_498()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_subclass_selector_3079_9_339(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_subclass_selector_3079_11_402()? {
            self.scanpos = xsp;
            if self.jj_3R_subclass_selector_3080_11_403()? {
                self.scanpos = xsp;
                if self.jj_3R_subclass_selector_3081_11_404()? {
                    self.scanpos = xsp;
                    if self.jj_3R_subclass_selector_3082_11_405()? {
                        self.scanpos = xsp;
                        if self.jj_3R_subclass_selector_3083_11_406()? {
                            return Ok(true);
                        }
                    }
                }
            }
        }
        Ok(false)
    }
}
