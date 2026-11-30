//! `@font-face` descriptors.

use crate::properties::PropertyFn;
use crate::properties::css3;

/// Key and parser, sorted by key.
pub(super) static PROPERTIES: &[(&str, PropertyFn)] = &[
    (
        "@font-face.ascent-override",
        css3::fontface::css_ascent_override::parse,
    ),
    (
        "@font-face.descent-override",
        css3::fontface::css_descent_override::parse,
    ),
    (
        "@font-face.font-display",
        css3::fontface::css_font_display::parse,
    ),
    (
        "@font-face.font-family",
        css3::fontface::css_font_family::parse,
    ),
    (
        "@font-face.font-feature-settings",
        css3::fontface::css_font_feature_settings::parse,
    ),
    (
        "@font-face.font-language-override",
        css3::fontface::css_font_language_override::parse,
    ),
    (
        "@font-face.font-named-instance",
        css3::fontface::css_font_named_instance::parse,
    ),
    (
        "@font-face.font-stretch",
        css3::fontface::css_font_width::parse,
    ),
    (
        "@font-face.font-style",
        css3::fontface::css_font_style::parse,
    ),
    (
        "@font-face.font-variation-settings",
        css3::fontface::css_font_variation_settings::parse,
    ),
    (
        "@font-face.font-weight",
        css3::fontface::css_font_weight::parse,
    ),
    (
        "@font-face.font-width",
        css3::fontface::css_font_width::parse,
    ),
    (
        "@font-face.line-gap-override",
        css3::fontface::css_line_gap_override::parse,
    ),
    (
        "@font-face.size-adjust",
        css3::fontface::css_size_adjust::parse,
    ),
    ("@font-face.src", css3::fontface::css_src::parse),
    (
        "@font-face.subscript-position-override",
        css3::fontface::css_subscript_position_override::parse,
    ),
    (
        "@font-face.subscript-size-override",
        css3::fontface::css_subscript_size_override::parse,
    ),
    (
        "@font-face.superscript-position-override",
        css3::fontface::css_superscript_position_override::parse,
    ),
    (
        "@font-face.superscript-size-override",
        css3::fontface::css_superscript_size_override::parse,
    ),
    (
        "@font-face.unicode-range",
        css3::fontface::css_unicode_range::parse,
    ),
];
