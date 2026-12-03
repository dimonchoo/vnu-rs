//! Lookahead routines for selectors, combinators and `an+b`.

#![allow(non_snake_case, clippy::needless_late_init)]

use crate::lexer::kind;
use crate::parser::{La, Parser};

impl Parser {
    pub(in crate::parser) fn jj_3R_relative_selector_3010_11_582(&mut self) -> La {
        if self.jj_3R_combinator_2582_6_294()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_relative_selector_3010_9_577(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_relative_selector_3010_11_582()? {
            self.scanpos = xsp;
        }
        if self.jj_3R_complex_selector_3096_9_475()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_relative_selector_2753_13_552(&mut self) -> La {
        if self.scan(kind::TWOPIPES)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_relative_selector_2752_13_551(&mut self) -> La {
        if self.scan(kind::TILDE)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_relative_selector_2751_13_550(&mut self) -> La {
        if self.scan(kind::GREATER)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_relative_selector_2750_13_549(&mut self) -> La {
        if self.scan(kind::PLUS)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_relative_selector_2750_11_525(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_nested_relative_selector_2750_13_549()? {
            self.scanpos = xsp;
            if self.jj_3R_nested_relative_selector_2751_13_550()? {
                self.scanpos = xsp;
                if self.jj_3R_nested_relative_selector_2752_13_551()? {
                    self.scanpos = xsp;
                    if self.jj_3R_nested_relative_selector_2753_13_552()? {
                        return Ok(true);
                    }
                }
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_relative_selector_2750_9_474(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_nested_relative_selector_2750_11_525()? {
            self.scanpos = xsp;
        }
        if self.jj_3R_complex_selector_3096_9_475()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_selector_list_2728_9_357(&mut self) -> La {
        if self.jj_3R_nested_relative_selector_2750_9_474()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_relative_selector_list_2706_11_578(&mut self) -> La {
        if self.scan(kind::COMMA)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_anplusb_2629_83_284(&mut self) -> La {
        if self.jj_3R_unaryOperator_2601_5_322()? {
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

    pub(in crate::parser) fn jj_3R_relative_selector_list_2701_9_569(&mut self) -> La {
        if self.jj_3R_relative_selector_3010_9_577()? {
            return Ok(true);
        }
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.jj_3R_relative_selector_list_2706_11_578()? {
                self.scanpos = xsp;
                break;
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_selector_list_2685_11_576(&mut self) -> La {
        if self.scan(kind::COMMA)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_selector_list_2680_9_358(&mut self) -> La {
        if self.jj_3R_complex_selector_3096_9_475()? {
            return Ok(true);
        }
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.jj_3R_selector_list_2685_11_576()? {
                self.scanpos = xsp;
                break;
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_anplusb_2615_49_283(&mut self) -> La {
        if self.jj_3R_unaryOperator_2601_5_322()? {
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

    pub(in crate::parser) fn jj_3R_anplusb_2629_28_286(&mut self) -> La {
        if self.jj_3R_unaryOperator_2601_5_322()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_anplusb_2634_15_592(&mut self) -> La {
        if self.jj_3R_unaryOperator_2601_5_322()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_anplusb_2620_28_285(&mut self) -> La {
        if self.jj_3R_unaryOperator_2601_5_322()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_anplusb_2634_11_584(&mut self) -> La {
        let mut xsp;
        xsp = self.scanpos;
        if self.jj_3R_anplusb_2634_15_592()? {
            self.scanpos = xsp;
        }
        if self.scan(kind::DIMEN)? {
            return Ok(true);
        }
        xsp = self.scanpos;
        if self.jj_3_9()? {
            self.scanpos = xsp;
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_anplusb_2615_9_583(&mut self) -> La {
        if self.jj_3R_ident_1114_5_303()? {
            return Ok(true);
        }
        let xsp;
        xsp = self.scanpos;
        if self.jj_3_7()? {
            self.scanpos = xsp;
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_anplusb_2615_9_579(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_anplusb_2615_9_583()? {
            self.scanpos = xsp;
            if self.jj_3_10()? {
                self.scanpos = xsp;
                if self.jj_3_11()? {
                    self.scanpos = xsp;
                    if self.jj_3R_anplusb_2634_11_584()? {
                        return Ok(true);
                    }
                }
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_unaryOperator_2602_7_364(&mut self) -> La {
        if self.scan(kind::PLUS)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_unaryOperator_2601_5_363(&mut self) -> La {
        if self.scan(kind::MINUS)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_unaryOperator_2601_5_322(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_unaryOperator_2601_5_363()? {
            self.scanpos = xsp;
            if self.jj_3R_unaryOperator_2602_7_364()? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_combinator_2585_11_391(&mut self) -> La {
        if self.scan(kind::TWOPIPES)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_combinator_2584_11_390(&mut self) -> La {
        if self.scan(kind::TILDE)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_combinator_2587_7_330(&mut self) -> La {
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
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_combinator_2583_11_389(&mut self) -> La {
        if self.scan(kind::GREATER)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_combinator_2582_11_388(&mut self) -> La {
        if self.scan(kind::PLUS)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_combinator_2582_8_329(&mut self) -> La {
        let mut xsp;
        xsp = self.scanpos;
        if self.jj_3R_combinator_2582_11_388()? {
            self.scanpos = xsp;
            if self.jj_3R_combinator_2583_11_389()? {
                self.scanpos = xsp;
                if self.jj_3R_combinator_2584_11_390()? {
                    self.scanpos = xsp;
                    if self.jj_3R_combinator_2585_11_391()? {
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
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_combinator_2582_6_294(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_combinator_2582_8_329()? {
            self.scanpos = xsp;
            if self.jj_3R_combinator_2587_7_330()? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_operator_2570_5_343(&mut self) -> La {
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
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_operator_2570_3_304(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_operator_2570_5_343()? {
            self.scanpos = xsp;
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_compound_selector_3182_157_340(&mut self) -> La {
        if self.jj_3R_pseudo_class_selector_3552_9_297()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_compound_selector_3182_108_300(&mut self) -> La {
        if self.jj_3R_pseudo_element_selector_3490_9_296()? {
            return Ok(true);
        }
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.jj_3R_compound_selector_3182_157_340()? {
                self.scanpos = xsp;
                break;
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_compound_selector_3182_60_299(&mut self) -> La {
        if self.jj_3R_subclass_selector_3079_9_339()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_compound_selector_3182_30_298(&mut self) -> La {
        if self.jj_3R_type_selector_3311_5_338()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_compound_selector_3184_11_332(&mut self) -> La {
        let mut xsp;
        if self.jj_3_19()? {
            return Ok(true);
        }
        loop {
            xsp = self.scanpos;
            if self.jj_3_19()? {
                self.scanpos = xsp;
                break;
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_compound_selector_3183_11_331(&mut self) -> La {
        if self.jj_3R_type_selector_3311_5_338()? {
            return Ok(true);
        }
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.jj_3_16()? {
                self.scanpos = xsp;
                break;
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_compound_selector_3182_9_295(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3_20()? {
            self.scanpos = xsp;
            if self.jj_3R_compound_selector_3183_11_331()? {
                self.scanpos = xsp;
                if self.jj_3R_compound_selector_3184_11_332()? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_complex_selector_3096_9_475(&mut self) -> La {
        if self.jj_3R_compound_selector_3182_9_295()? {
            return Ok(true);
        }
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.jj_3_15()? {
                self.scanpos = xsp;
                break;
            }
        }
        Ok(false)
    }
}
