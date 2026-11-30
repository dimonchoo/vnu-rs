//! `@font-palette-values` descriptors.

use crate::properties::PropertyFn;
use crate::properties::css3;

/// Key and parser, sorted by key.
pub(super) static PROPERTIES: &[(&str, PropertyFn)] = &[
    (
        "@font-palette-values.base-palette",
        css3::fontpalettevalues::css_base_palette::parse,
    ),
    (
        "@font-palette-values.font-family",
        css3::fontpalettevalues::css_font_family::parse,
    ),
    (
        "@font-palette-values.override-colors",
        css3::fontpalettevalues::css_override_colors::parse,
    ),
];
