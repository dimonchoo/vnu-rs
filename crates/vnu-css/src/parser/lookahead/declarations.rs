//! Lookahead routines for rule sets, nested declarations and properties.

#![allow(non_snake_case, clippy::needless_late_init)]

use crate::lexer::kind;
use crate::parser::{La, Parser};

impl Parser {
    pub(in crate::parser) fn jj_3R_declaration_3788_1_327(&mut self) -> La {
        if self.jj_3R_property_2648_5_371()? {
            return Ok(true);
        }
        if self.scan(kind::COLON)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_group_rule_body_2941_19_293(&mut self) -> La {
        if self.jj_3R_nested_at_rules_1190_3_328()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_group_rule_2917_40_368(&mut self) -> La {
        if self.jj_3R_scope_2407_3_486()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_group_rule_2917_30_367(&mut self) -> La {
        if self.jj_3R_layer_2358_3_485()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_group_rule_2917_17_366(&mut self) -> La {
        if self.jj_3R_supports_1513_5_484()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_group_rule_2917_7_365(&mut self) -> La {
        if self.jj_3R_media_1363_5_483()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_group_rule_2917_5_323(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_nested_group_rule_2917_7_365()? {
            self.scanpos = xsp;
            if self.jj_3R_nested_group_rule_2917_17_366()? {
                self.scanpos = xsp;
                if self.jj_3R_nested_group_rule_2917_30_367()? {
                    self.scanpos = xsp;
                    if self.jj_3R_nested_group_rule_2917_40_368()? {
                        return Ok(true);
                    }
                }
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nestedDeclarations_2882_29_325(&mut self) -> La {
        if self.jj_3R_fontFace_1964_5_370()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nestedDeclarations_2897_11_292(&mut self) -> La {
        if self.scan(kind::SEMICOLON)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nestedDeclarations_2882_15_324(&mut self) -> La {
        if self.jj_3R_keyframes_1876_3_369()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nestedDeclarations_2885_11_291(&mut self) -> La {
        if self.jj_3R_declaration_3788_1_327()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nestedDeclarations_2884_11_290(&mut self) -> La {
        if self.jj_3R_atRuleDeclaration_2544_5_326()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nestedDeclarations_2875_11_289(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_nestedDeclarations_2882_15_324()? {
            self.scanpos = xsp;
            if self.jj_3R_nestedDeclarations_2882_29_325()? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nestedDeclarations_2870_11_288(&mut self) -> La {
        if self.jj_3R_nested_group_rule_2917_5_323()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nestedDeclarations_2866_11_287(&mut self) -> La {
        if self.jj_3R_ruleSet_2776_5_278()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_ruleSet_2779_11_315(&mut self) -> La {
        if self.jj_3R_selector_list_2680_9_358()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_ruleSet_2777_11_314(&mut self) -> La {
        if self.jj_3R_nested_selector_list_2728_9_357()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_ruleSet_2776_5_278(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        self.looking_ahead = true;
        let sem_la = self.nesting_parents;
        self.looking_ahead = false;
        if !sem_la || self.jj_3R_ruleSet_2777_11_314()? {
            self.scanpos = xsp;
            if self.jj_3R_ruleSet_2779_11_315()? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_property_2662_23_535(&mut self) -> La {
        if self.scan(kind::DOT)? {
            return Ok(true);
        }
        if self.jj_3R_ident_1114_5_303()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_property_2662_5_488(&mut self) -> La {
        let mut xsp;
        xsp = self.scanpos;
        if self.scan(kind::HASHIDENT)? {
            self.scanpos = xsp;
            if self.jj_3R_property_2662_23_535()? {
                self.scanpos = xsp;
                if self.scan(kind::ATKEYWORD)? {
                    return Ok(true);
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

    pub(in crate::parser) fn jj_3R_property_2648_8_554(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.scan(165)? {
            self.scanpos = xsp;
            if self.scan(166)? {
                self.scanpos = xsp;
                if self.scan(167)? {
                    self.scanpos = xsp;
                    if self.scan(168)? {
                        self.scanpos = xsp;
                        if self.scan(169)? {
                            self.scanpos = xsp;
                            if self.scan(170)? {
                                self.scanpos = xsp;
                                if self.scan(171)? {
                                    self.scanpos = xsp;
                                    if self.scan(172)? {
                                        self.scanpos = xsp;
                                        if self.scan(kind::ANY)? {
                                            self.scanpos = xsp;
                                            if self.scan(kind::EQ)? {
                                                self.scanpos = xsp;
                                                if self.scan(kind::RBRACKET)? {
                                                    self.scanpos = xsp;
                                                    if self.scan(kind::LBRACKET)? {
                                                        self.scanpos = xsp;
                                                        if self.scan(kind::RPAREN)? {
                                                            self.scanpos = xsp;
                                                            if self.scan(kind::LPAREN)? {
                                                                self.scanpos = xsp;
                                                                if self.scan(kind::COLON)? {
                                                                    self.scanpos = xsp;
                                                                    if self.scan(kind::TILDE)? {
                                                                        self.scanpos = xsp;
                                                                        if self.scan(kind::PLUS)? {
                                                                            self.scanpos = xsp;
                                                                            if self
                                                                                .scan(kind::COMMA)?
                                                                            {
                                                                                self.scanpos = xsp;
                                                                                if self.scan(
                                                                                    kind::GREATER,
                                                                                )? {
                                                                                    self.scanpos =
                                                                                        xsp;
                                                                                    if self.scan(
                                                                                        kind::DIV,
                                                                                    )? {
                                                                                        return Ok(
                                                                                            true,
                                                                                        );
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

    pub(in crate::parser) fn jj_3R_property_2648_7_534(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_property_2648_8_554()? {
            self.scanpos = xsp;
        }
        if self.jj_3R_ident_1114_5_303()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_property_2648_5_371(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_property_2648_5_487()? {
            self.scanpos = xsp;
            if self.jj_3R_property_2662_5_488()? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_property_2648_5_487(&mut self) -> La {
        let mut xsp;
        xsp = self.scanpos;
        if self.jj_3R_property_2648_7_534()? {
            self.scanpos = xsp;
            if self.scan(kind::DASHED_IDENT)? {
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
        Ok(false)
    }
}
