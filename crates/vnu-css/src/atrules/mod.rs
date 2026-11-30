//! `org.w3c.css.atrules`: the at-rules the grammar builds, as profile `css3svg`
//! uses them. The `css` base classes and their `css3` subclasses are folded
//! into one struct each (`AtRuleMedia`, `AtRulePage`); `svg` stays a submodule.
//!
//! Hierarchy: Java's abstract `org.w3c.css.parser.AtRule` is the enum
//! [`AtRule`], one variant per concrete at-rule, so the parser can hold "the
//! current at-rule" and still match on its kind instead of casting. Each
//! variant's struct carries its own `Display` (Java `toString`).
//!
//! Where a Java at-rule keeps an object owned by another module only to print
//! it (`CssSelectors` in `@scope`, `CssProperty` in `@supports`), the Rust port
//! keeps its printed text instead, so this module does not depend on them.
//!
//! Errors Java throws are `Err(InvalidParam)`. Errors Java adds to the frame
//! without throwing (`deprecatedmedia`, `deprecatedmediafeature`) are pushed
//! to an `errors: &mut Vec<InvalidParam>` sink the caller reports.
//!
//! Not ported: `canApply`, `canMatch`, `equals`, `hashCode` (used only to merge
//! rules for the style sheet output, never for errors), `MediaFeature`
//! line, source file and origin.

use std::fmt;

pub mod media;
pub mod supports;
pub mod svg;

mod at_rule_counter_style;
mod at_rule_font_face;
mod at_rule_font_feature_values;
mod at_rule_font_palette_values;
mod at_rule_import;
mod at_rule_keyframes;
mod at_rule_layer;
mod at_rule_media;
mod at_rule_namespace;
mod at_rule_page;
mod at_rule_phonetic_alphabet;
mod at_rule_position_try;
mod at_rule_preference;
mod at_rule_scope;
mod at_rule_supports;
mod at_rule_viewport;

pub use at_rule_counter_style::AtRuleCounterStyle;
pub use at_rule_font_face::AtRuleFontFace;
pub use at_rule_font_feature_values::AtRuleFontFeatureValues;
pub use at_rule_font_palette_values::AtRuleFontPaletteValues;
pub use at_rule_import::AtRuleImport;
pub use at_rule_keyframes::AtRuleKeyframes;
pub use at_rule_layer::AtRuleLayer;
pub use at_rule_media::AtRuleMedia;
pub use at_rule_namespace::AtRuleNamespace;
pub use at_rule_page::AtRulePage;
pub use at_rule_phonetic_alphabet::AtRulePhoneticAlphabet;
pub use at_rule_position_try::AtRulePositionTry;
pub use at_rule_preference::AtRulePreference;
pub use at_rule_scope::AtRuleScope;
pub use at_rule_supports::AtRuleSupports;
pub use at_rule_viewport::AtRuleViewport;

/// `org.w3c.css.parser.AtRule`: any at-rule the parser is inside.
#[derive(Clone, Debug, PartialEq)]
pub enum AtRule {
    ColorProfile(svg::AtRuleColorProfile),
    CounterStyle(AtRuleCounterStyle),
    FontFace(AtRuleFontFace),
    FontFeatureValues(AtRuleFontFeatureValues),
    FontPaletteValues(AtRuleFontPaletteValues),
    Import(AtRuleImport),
    Keyframes(AtRuleKeyframes),
    Layer(AtRuleLayer),
    Media(AtRuleMedia),
    Namespace(AtRuleNamespace),
    Page(AtRulePage),
    PhoneticAlphabet(AtRulePhoneticAlphabet),
    PositionTry(AtRulePositionTry),
    Preference(AtRulePreference),
    Scope(AtRuleScope),
    Supports(AtRuleSupports),
    Viewport(AtRuleViewport),
}

impl AtRule {
    /// `keyword()`: the at-rule name without `@`.
    pub fn keyword(&self) -> &'static str {
        match self {
            AtRule::ColorProfile(_) => "color-profile",
            AtRule::CounterStyle(_) => "counter-style",
            AtRule::FontFace(_) => "font-face",
            AtRule::FontFeatureValues(_) => "font-feature-values",
            AtRule::FontPaletteValues(_) => "font-palette-values",
            AtRule::Import(_) => "import",
            AtRule::Keyframes(_) => "keyframes",
            AtRule::Layer(_) => "layer",
            AtRule::Media(_) => "media",
            AtRule::Namespace(_) => "namespace",
            AtRule::Page(_) => "page",
            AtRule::PhoneticAlphabet(_) => "phonetic-alphabet",
            AtRule::PositionTry(_) => "position-try",
            AtRule::Preference(_) => "preference",
            AtRule::Scope(_) => "scope",
            AtRule::Supports(_) => "supports",
            AtRule::Viewport(_) => "viewport",
        }
    }

    /// `isEmpty()`: true for rules that never hold declarations.
    pub fn is_empty(&self) -> bool {
        match self {
            AtRule::Import(_) | AtRule::Namespace(_) | AtRule::PhoneticAlphabet(_) => true,
            AtRule::Layer(r) => r.is_empty(),
            _ => false,
        }
    }

    /// `lookupPrefix()`: the prefix for at-rule specific properties
    /// (`font-face` for `@font-face src`), empty for rules whose
    /// declarations are plain properties.
    pub fn lookup_prefix(&self) -> &'static str {
        match self {
            AtRule::Keyframes(_)
            | AtRule::Layer(_)
            | AtRule::Media(_)
            | AtRule::Scope(_)
            | AtRule::Supports(_) => "",
            _ => self.keyword(),
        }
    }

    /// `isPropertyLookupStrict()`: true for every at-rule ported here.
    pub fn is_property_lookup_strict(&self) -> bool {
        true
    }
}

impl fmt::Display for AtRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AtRule::ColorProfile(r) => r.fmt(f),
            AtRule::CounterStyle(r) => r.fmt(f),
            AtRule::FontFace(r) => r.fmt(f),
            AtRule::FontFeatureValues(r) => r.fmt(f),
            AtRule::FontPaletteValues(r) => r.fmt(f),
            AtRule::Import(r) => r.fmt(f),
            AtRule::Keyframes(r) => r.fmt(f),
            AtRule::Layer(r) => r.fmt(f),
            AtRule::Media(r) => r.fmt(f),
            AtRule::Namespace(r) => r.fmt(f),
            AtRule::Page(r) => r.fmt(f),
            AtRule::PhoneticAlphabet(r) => r.fmt(f),
            AtRule::PositionTry(r) => r.fmt(f),
            AtRule::Preference(r) => r.fmt(f),
            AtRule::Scope(r) => r.fmt(f),
            AtRule::Supports(r) => r.fmt(f),
            AtRule::Viewport(r) => r.fmt(f),
        }
    }
}

/// Java string concatenation of a possibly null `String`.
fn or_null(s: &Option<String>) -> &str {
    s.as_deref().unwrap_or("null")
}
