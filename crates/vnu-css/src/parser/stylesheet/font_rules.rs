//! `@font-face`, `@font-feature-values`, `@font-palette-values`,
//! `@position-try`, `@color-profile`, `@viewport` and `@counter-style`.

use crate::atrules::{
    AtRule, AtRuleCounterStyle, AtRuleFontFace, AtRuleFontFeatureValues, AtRuleFontPaletteValues,
    AtRulePositionTry, AtRuleViewport, svg,
};
use crate::lexer::kind;
use crate::parser::{PErr, PResult, Parser};
use crate::util::InvalidParam;

impl Parser {
    pub(in crate::parser) fn font_face(&mut self) -> PResult<()> {
        let old = self
            .at_rule
            .replace(AtRule::FontFace(AtRuleFontFace::new()));
        let r = (|| {
            self.consume(kind::FONT_FACE_SYM)?;
            self.s_star()?;
            self.declaration_block()
        })();
        let r = self.opened_at_rule_catch(r, true);
        self.at_rule = old;
        r
    }

    fn font_feature_values_at_rule(&mut self) -> PResult<()> {
        let r = match self.ntk() {
            Ok(k) if (kind::STYLISTIC_SYM..=kind::ANNOTATION_SYM).contains(&k) => {
                self.consume(k).and_then(|_| self.declaration_block())
            }
            Ok(_) => self.fail(),
            Err(e) => Err(e),
        };
        self.at_rule_catch(r)
    }

    pub(super) fn font_feature_values(&mut self) -> PResult<()> {
        let old = self
            .at_rule
            .replace(AtRule::FontFeatureValues(AtRuleFontFeatureValues::new()));
        let r = self.font_feature_values_body();
        let r = self.at_rule_catch(r);
        self.at_rule = old;
        r
    }

    fn font_feature_values_body(&mut self) -> PResult<()> {
        self.consume(kind::FONT_FEATURE_VALUES_SYM)?;
        self.s_star()?;
        let mut exp = self.expr()?;
        self.s_star()?;
        // `setTarget`: the target has the syntax of `font-family`.
        if let Some(font_family) = crate::properties::registry::lookup("font-family")
            && font_family(&mut self.ac, &mut exp, false).is_err()
        {
            return Err(PErr::Invalid(InvalidParam::new(
                "value",
                &[&exp.to_string_from_start(), "font-feature-values"],
            )));
        }
        self.consume(kind::LBRACE)?;
        self.s_star()?;
        self.declarations()?;
        while (kind::STYLISTIC_SYM..=kind::ANNOTATION_SYM).contains(&self.ntk()?) {
            self.font_feature_values_at_rule()?;
            self.declarations()?;
        }
        self.consume(kind::RBRACE)?;
        self.s_star()
    }

    pub(super) fn font_palette_values(&mut self) -> PResult<()> {
        let old = self
            .at_rule
            .replace(AtRule::FontPaletteValues(AtRuleFontPaletteValues::new()));
        let r = (|| {
            self.consume(kind::FONT_PALETTE_VALUES_SYM)?;
            self.s_star()?;
            self.consume(kind::DASHED_IDENT)?;
            self.s_star()?;
            self.declaration_block()
        })();
        let r = self.at_rule_catch(r);
        self.at_rule = old;
        r
    }

    // ---- other at-rules -------------------------------------------------

    pub(super) fn position_try(&mut self) -> PResult<()> {
        let old = self
            .at_rule
            .replace(AtRule::PositionTry(AtRulePositionTry::new()));
        let r = (|| {
            self.consume(kind::POSITION_TRY_SYM)?;
            self.s_star()?;
            let n = self.consume(kind::DASHED_IDENT)?;
            self.s_star()?;
            let name = self.image(n).to_string();
            if let Some(AtRule::PositionTry(rule)) = &mut self.at_rule {
                rule.set_name(&name);
            }
            self.declaration_block()
        })();
        let r = self.at_rule_catch(r);
        self.at_rule = old;
        r
    }

    pub(super) fn colorprofile(&mut self) -> PResult<()> {
        let old = self
            .at_rule
            .replace(AtRule::ColorProfile(svg::AtRuleColorProfile::new()));
        let r = (|| {
            self.consume(kind::COLOR_PROFILE)?;
            self.s_star()?;
            self.declaration_block()
        })();
        let r = self.at_rule_catch(r);
        self.at_rule = old;
        r
    }

    /// `viewport()`: in CSS3 its `catch` swallows a `ParseException`
    /// without a skip.
    pub(super) fn viewport(&mut self) -> PResult<()> {
        let old = self
            .at_rule
            .replace(AtRule::Viewport(AtRuleViewport::new()));
        let r = (|| {
            self.consume(kind::VIEWPORT_SYM)?;
            self.s_star()?;
            self.declaration_block()
        })();
        self.at_rule = old;
        match r {
            Err(e) if e.is_parse() => Ok(()),
            r => r,
        }
    }

    pub(super) fn counterstyle(&mut self) -> PResult<()> {
        let old = self
            .at_rule
            .replace(AtRule::CounterStyle(AtRuleCounterStyle::new()));
        let r = (|| {
            self.consume(kind::COUNTER_STYLE_SYM)?;
            self.s_plus()?;
            let n = self.ident()?;
            self.s_star()?;
            let image = self.image(n).to_string();
            let name = self.convert_ident(&image)?;
            if let Some(AtRule::CounterStyle(rule)) = &mut self.at_rule {
                rule.set_name(&name);
            }
            self.declaration_block()
        })();
        let r = self.at_rule_catch(r);
        self.at_rule = old;
        r
    }
}
