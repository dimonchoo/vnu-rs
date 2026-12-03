//! Lookahead routines for the generic at-rules (`@page`, `@font-face`, `@layer`, ...).

#![allow(non_snake_case, clippy::needless_late_init)]

use crate::lexer::kind;
use crate::parser::{La, Parser};

impl Parser {
    pub(in crate::parser) fn jj_3R_viewport_2252_5_494(&mut self) -> La {
        if self.scan(kind::VIEWPORT_SYM)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_colorprofile_2206_5_495(&mut self) -> La {
        if self.scan(kind::COLOR_PROFILE)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_positionTry_2156_5_491(&mut self) -> La {
        if self.scan(kind::POSITION_TRY_SYM)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_fontPaletteValues_2109_5_490(&mut self) -> La {
        if self.scan(kind::FONT_PALETTE_VALUES_SYM)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_at_rules_1190_97_378(&mut self) -> La {
        if self.jj_3R_keyframes_1876_3_369()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_fontFeatureValues_2046_5_492(&mut self) -> La {
        if self.scan(kind::FONT_FEATURE_VALUES_SYM)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_at_rules_1190_75_377(&mut self) -> La {
        if self.jj_3R_fontFeatureValues_2046_5_492()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_at_rules_1192_73_387(&mut self) -> La {
        if self.jj_3R_scope_2407_3_486()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_at_rules_1192_63_386(&mut self) -> La {
        if self.jj_3R_layer_2358_3_485()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_at_rules_1190_59_376(&mut self) -> La {
        if self.jj_3R_positionTry_2156_5_491()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_at_rules_1191_52_382(&mut self) -> La {
        if self.jj_3R_counterstyle_2299_3_496()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_at_rules_1192_41_385(&mut self) -> La {
        if self.jj_3R_atRuleDeclaration_2544_5_326()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_at_rules_1190_37_375(&mut self) -> La {
        if self.jj_3R_fontPaletteValues_2109_5_490()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_at_rules_1191_35_381(&mut self) -> La {
        if self.jj_3R_colorprofile_2206_5_495()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_at_rules_1192_28_384(&mut self) -> La {
        if self.jj_3R_supports_1513_5_484()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_at_rules_1190_24_374(&mut self) -> La {
        if self.jj_3R_fontFace_1964_5_370()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_at_rules_1191_22_380(&mut self) -> La {
        if self.jj_3R_viewport_2252_5_494()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_at_rules_1190_15_373(&mut self) -> La {
        if self.jj_3R_page_1664_5_489()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_fontFace_1964_5_370(&mut self) -> La {
        if self.scan(kind::FONT_FACE_SYM)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_at_rules_1192_7_383(&mut self) -> La {
        if self.jj_3R_phoneticAlphabet_2512_5_497()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_at_rules_1191_7_379(&mut self) -> La {
        if self.jj_3R_preference_2467_5_493()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_at_rules_1190_5_372(&mut self) -> La {
        if self.jj_3R_media_1363_5_483()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_nested_at_rules_1190_3_328(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.jj_3R_nested_at_rules_1190_5_372()? {
            self.scanpos = xsp;
            if self.jj_3R_nested_at_rules_1190_15_373()? {
                self.scanpos = xsp;
                if self.jj_3R_nested_at_rules_1190_24_374()? {
                    self.scanpos = xsp;
                    if self.jj_3R_nested_at_rules_1190_37_375()? {
                        self.scanpos = xsp;
                        if self.jj_3R_nested_at_rules_1190_59_376()? {
                            self.scanpos = xsp;
                            if self.jj_3R_nested_at_rules_1190_75_377()? {
                                self.scanpos = xsp;
                                if self.jj_3R_nested_at_rules_1190_97_378()? {
                                    self.scanpos = xsp;
                                    if self.jj_3R_nested_at_rules_1191_7_379()? {
                                        self.scanpos = xsp;
                                        if self.jj_3R_nested_at_rules_1191_22_380()? {
                                            self.scanpos = xsp;
                                            if self.jj_3R_nested_at_rules_1191_35_381()? {
                                                self.scanpos = xsp;
                                                if self.jj_3R_nested_at_rules_1191_52_382()? {
                                                    self.scanpos = xsp;
                                                    if self.jj_3R_nested_at_rules_1192_7_383()? {
                                                        self.scanpos = xsp;
                                                        if self
                                                            .jj_3R_nested_at_rules_1192_28_384()?
                                                        {
                                                            self.scanpos = xsp;
                                                            if self
                                                                .jj_3R_nested_at_rules_1192_41_385(
                                                                )?
                                                            {
                                                                self.scanpos = xsp;
                                                                if self.jj_3R_nested_at_rules_1192_63_386()? {
                                                                    self.scanpos = xsp;
                                                                    if self.jj_3R_nested_at_rules_1192_73_387()? {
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

    pub(in crate::parser) fn jj_3R_ident_1114_5_303(&mut self) -> La {
        let xsp;
        xsp = self.scanpos;
        if self.scan(kind::IDENT)? {
            self.scanpos = xsp;
            if self.scan(kind::AND)? {
                self.scanpos = xsp;
                if self.scan(kind::OR)? {
                    self.scanpos = xsp;
                    if self.scan(kind::NOT)? {
                        self.scanpos = xsp;
                        if self.scan(kind::ONLY)? {
                            return Ok(true);
                        }
                    }
                }
            }
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_keyframes_1876_3_369(&mut self) -> La {
        if self.scan(kind::KEYFRAMES_SYM)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_atRuleDeclaration_2544_5_326(&mut self) -> La {
        if self.scan(kind::ATKEYWORD)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_phoneticAlphabet_2512_5_497(&mut self) -> La {
        if self.scan(kind::PHONETIC_ALPHABET_SYM)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_preference_2467_5_493(&mut self) -> La {
        if self.scan(kind::PREF_SYM)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_page_1664_5_489(&mut self) -> La {
        if self.scan(kind::PAGE_SYM)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_scope_2407_3_486(&mut self) -> La {
        if self.scan(kind::SCOPE_SYM)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_layer_2358_3_485(&mut self) -> La {
        if self.scan(kind::LAYER_SYM)? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_layerident_2339_6_321(&mut self) -> La {
        if self.scan(kind::DOT)? {
            return Ok(true);
        }
        if self.jj_3R_ident_1114_5_303()? {
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_layerident_2336_4_282(&mut self) -> La {
        if self.jj_3R_ident_1114_5_303()? {
            return Ok(true);
        }
        let mut xsp;
        loop {
            xsp = self.scanpos;
            if self.jj_3R_layerident_2339_6_321()? {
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
        Ok(false)
    }

    pub(in crate::parser) fn jj_3R_counterstyle_2299_3_496(&mut self) -> La {
        if self.scan(kind::COUNTER_STYLE_SYM)? {
            return Ok(true);
        }
        Ok(false)
    }
}
