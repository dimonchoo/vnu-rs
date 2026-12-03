//! The `jj_3_*` syntactic lookahead routines of `CssParser`: a hand port of
//! the generated `CssParser.java` `jj_3_*` / `jj_3R_*` routines. `Ok(true)`
//! means the lookahead failed, as in JavaCC.
//!
//! This module holds the `jj_3_N` entry points; the `jj_3R_*` routines they
//! call live in the submodules, grouped by grammar area.

#![allow(clippy::needless_late_init)]

mod at_rules;
mod declarations;
mod functions;
mod math;
mod math_unit;
mod media;
mod pseudo;
mod selectors;
mod simple_selectors;
mod supports;
mod values;

use crate::lexer::kind;
use crate::parser::{La, Parser};

impl Parser {
    pub(in crate::parser) fn jj_3_3(&mut self) -> La {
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
        if self.jj_3R_mediacondition_1446_5_279()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_2(&mut self) -> La {
        if self.jj_3R_mediacondition_1446_5_279()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_13(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3_14()? {
            self.scanpos = xsp;
            if self.jj_3R_group_rule_body_2941_19_293()? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_14(&mut self) -> La {
        if self.jj_3R_ruleSet_2776_5_278()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_33(&mut self) -> La {
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.scan(kind::S)? {
                self.scanpos = xsp;
                break;
            }
        }
        xsp = self.scanpos;
        if self.scan(kind::DIV)? {
            self.scanpos = xsp;
            if self.scan(kind::ANY)? {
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
        if self.jj_3R_calcnumbervalue_4367_2_312()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_12(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        self.looking_ahead = true;
        let sem_la = self.is_nested_rule_ahead()?;
        self.looking_ahead = false;
        if !sem_la || self.jj_3R_nestedDeclarations_2866_11_287()? {
            self.scanpos = xsp;
            if self.jj_3R_nestedDeclarations_2870_11_288()? {
                self.scanpos = xsp;
                self.looking_ahead = true;
                let sem_la = self.in_scope_body
                    && matches!(self.kind_at(1)?, kind::KEYFRAMES_SYM | kind::FONT_FACE_SYM);
                self.looking_ahead = false;
                if !sem_la || self.jj_3R_nestedDeclarations_2875_11_289()? {
                    self.scanpos = xsp;
                    self.looking_ahead = true;
                    let sem_la = self.kind_at(1)? == kind::ATKEYWORD && self.is_block_ahead();
                    self.looking_ahead = false;
                    if !sem_la || self.jj_3R_nestedDeclarations_2884_11_290()? {
                        self.scanpos = xsp;
                        if self.jj_3R_nestedDeclarations_2885_11_291()? {
                            self.scanpos = xsp;
                            if self.jj_3R_nestedDeclarations_2897_11_292()? {
                                return Ok(true);
                            }
                        }
                    }
                }
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_32(&mut self) -> La {
        let mut xsp;
        xsp = self.scanpos;
        if self.scan(kind::PLUS)? {
            self.scanpos = xsp;
            if self.jj_3R_calcnumbersum_4387_37_311()? {
                return Ok(true);
            }
        }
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
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_31(&mut self) -> La {
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.scan(kind::S)? {
                self.scanpos = xsp;
                break;
            }
        }
        xsp = self.scanpos;
        if self.jj_3R_mathproduct_4327_13_309()? {
            self.scanpos = xsp;
            if self.jj_3R_mathproduct_4329_12_310()? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_30(&mut self) -> La {
        let mut xsp;
        xsp = self.scanpos;
        if self.scan(kind::PLUS)? {
            self.scanpos = xsp;
            if self.jj_3R_mathsum_4292_37_308()? {
                return Ok(true);
            }
        }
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
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_1(&mut self) -> La {
        if self.jj_3R_ruleSet_2776_5_278()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_8(&mut self) -> La {
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.scan(kind::S)? {
                self.scanpos = xsp;
                break;
            }
        }
        xsp = self.scanpos;
        if self.jj_3R_anplusb_2629_83_284()? {
            self.scanpos = xsp;
        }
        if self.scan(kind::NUMBER)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_9(&mut self) -> La {
        let mut xsp;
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

    pub(in crate::parser) fn jj_3_29(&mut self) -> La {
        if self.scan(kind::IDENT)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_11(&mut self) -> La {
        let mut xsp;
        xsp = self.scanpos;
        if self.jj_3R_anplusb_2629_28_286()? {
            self.scanpos = xsp;
        }
        if self.scan(kind::AN)? {
            return Ok(true);
        }
        xsp = self.scanpos;
        if self.jj_3_8()? {
            self.scanpos = xsp;
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_7(&mut self) -> La {
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.scan(kind::S)? {
                self.scanpos = xsp;
                break;
            }
        }
        xsp = self.scanpos;
        if self.jj_3R_anplusb_2615_49_283()? {
            self.scanpos = xsp;
        }
        if self.scan(kind::NUMBER)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_10(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_anplusb_2620_28_285()? {
            self.scanpos = xsp;
        }
        if self.scan(kind::NUMBER)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_23(&mut self) -> La {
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
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_22(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_attribute_selector_3370_41_302()? {
            self.scanpos = xsp;
        }
        if self.scan(172)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_28(&mut self) -> La {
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
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_21(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_type_selector_3311_21_301()? {
            self.scanpos = xsp;
        }
        if self.scan(172)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_27(&mut self) -> La {
        if self.scan(kind::S)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_17(&mut self) -> La {
        if self.jj_3R_pseudo_class_selector_3552_9_297()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_18(&mut self) -> La {
        if self.jj_3R_pseudo_class_selector_3552_9_297()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_16(&mut self) -> La {
        if self.jj_3R_pseudo_element_selector_3490_9_296()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_26(&mut self) -> La {
        if self.jj_3R_operator_2570_3_304()? {
            return Ok(true);
        }
        if self.jj_3R_mediaterm_4064_3_307()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_19(&mut self) -> La {
        if self.jj_3R_pseudo_element_selector_3490_9_296()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_20(&mut self) -> La {
        let mut xsp;
        xsp = self.scanpos;
        if self.jj_3R_compound_selector_3182_30_298()? {
            self.scanpos = xsp;
        }
        if self.jj_3R_compound_selector_3182_60_299()? {
            return Ok(true);
        }
        loop {
            xsp = self.scanpos;
            if self.jj_3R_compound_selector_3182_60_299()? {
                self.scanpos = xsp;
                break;
            }
        }
        loop {
            xsp = self.scanpos;
            if self.jj_3R_compound_selector_3182_108_300()? {
                self.scanpos = xsp;
                break;
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_25(&mut self) -> La {
        if self.jj_3R_ident_1114_5_303()? {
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
        if self.jj_3R_mediaexpr_3949_5_306()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_6(&mut self) -> La {
        if self.jj_3R_layerident_2336_4_282()? {
            return Ok(true);
        }
        let xsp;
        xsp = self.scanpos;
        if self.scan(kind::COMMA)? {
            self.scanpos = xsp;
            if self.scan(kind::SEMICOLON)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_5(&mut self) -> La {
        if self.jj_3R_supports_condition_1548_5_281()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_24(&mut self) -> La {
        if self.jj_3R_operator_2570_3_304()? {
            return Ok(true);
        }
        if self.jj_3R_term_3962_5_305()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_15(&mut self) -> La {
        if self.jj_3R_combinator_2582_6_294()? {
            return Ok(true);
        }
        if self.jj_3R_compound_selector_3182_9_295()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_4(&mut self) -> La {
        if self.jj_3R_mediarange_3908_5_280()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3_34(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_function_4573_45_313()? {
            self.scanpos = xsp;
        }
        if self.scan(kind::RPAREN)? {
            return Ok(true);
        }
        Ok(false)
    }
}
