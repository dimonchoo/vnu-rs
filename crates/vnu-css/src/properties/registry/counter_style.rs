//! `@counter-style` descriptors.

use crate::properties::PropertyFn;
use crate::properties::css3;

/// Key and parser, sorted by key.
pub(super) static PROPERTIES: &[(&str, PropertyFn)] = &[
    (
        "@counter-style.additive-symbols",
        css3::counterstyle::css_additive_symbols::parse,
    ),
    (
        "@counter-style.fallback",
        css3::counterstyle::css_fallback::parse,
    ),
    (
        "@counter-style.negative",
        css3::counterstyle::css_negative::parse,
    ),
    ("@counter-style.pad", css3::counterstyle::css_pad::parse),
    (
        "@counter-style.prefix",
        css3::counterstyle::css_prefix::parse,
    ),
    ("@counter-style.range", css3::counterstyle::css_range::parse),
    (
        "@counter-style.speak-as",
        css3::counterstyle::css_speak_as::parse,
    ),
    (
        "@counter-style.suffix",
        css3::counterstyle::css_suffix::parse,
    ),
    (
        "@counter-style.symbols",
        css3::counterstyle::css_symbols::parse,
    ),
    (
        "@counter-style.system",
        css3::counterstyle::css_system::parse,
    ),
];
