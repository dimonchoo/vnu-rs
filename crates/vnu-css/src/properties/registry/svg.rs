//! Plain property names that `CSS3SVGProperties` adds.

use crate::properties::PropertyFn;
use crate::properties::svg;

/// Key and parser, sorted by key.
pub(super) static PROPERTIES: &[(&str, PropertyFn)] = &[
    ("baseline-shift", svg::text::css_baseline_shift::parse),
    ("clip-path", svg::css_clip_path::parse),
    ("clip-rule", svg::css_clip_rule::parse),
    (
        "color-interpolation",
        svg::rendering::css_color_interpolation::parse,
    ),
    ("color-profile", svg::rendering::css_color_profile::parse),
    (
        "color-rendering",
        svg::rendering::css_color_rendering::parse,
    ),
    ("dominant-baseline", svg::text::css_dominant_baseline::parse),
    ("enable-background", svg::css_enable_background::parse),
    ("fill", svg::paint::css_fill::parse),
    ("fill-opacity", svg::paint::css_fill_opacity::parse),
    ("fill-rule", svg::paint::css_fill_rule::parse),
    (
        "glyph-orientation-horizontal",
        svg::text::css_glyph_orientation_horizontal::parse,
    ),
    ("kerning", svg::text::css_kerning::parse),
    ("marker", svg::marker::css_marker::parse),
    ("marker-end", svg::marker::css_marker_end::parse),
    ("marker-mid", svg::marker::css_marker_mid::parse),
    ("marker-start", svg::marker::css_marker_start::parse),
    ("mask", svg::mask::css_mask::parse),
    ("mask-border-mode", svg::mask::css_mask_border_mode::parse),
    (
        "mask-border-outset",
        svg::mask::css_mask_border_outset::parse,
    ),
    (
        "mask-border-repeat",
        svg::mask::css_mask_border_repeat::parse,
    ),
    ("mask-border-slice", svg::mask::css_mask_border_slice::parse),
    (
        "mask-border-source",
        svg::mask::css_mask_border_source::parse,
    ),
    ("mask-border-width", svg::mask::css_mask_border_width::parse),
    ("mask-clip", svg::mask::css_mask_clip::parse),
    ("mask-composite", svg::mask::css_mask_composite::parse),
    ("mask-image", svg::mask::css_mask_image::parse),
    ("mask-mode", svg::mask::css_mask_mode::parse),
    ("mask-origin", svg::mask::css_mask_origin::parse),
    ("mask-position", svg::mask::css_mask_position::parse),
    ("mask-repeat", svg::mask::css_mask_repeat::parse),
    ("mask-size", svg::mask::css_mask_size::parse),
    ("mask-type", svg::mask::css_mask_type::parse),
    ("pointer-events", svg::css_pointer_events::parse),
    (
        "shape-rendering",
        svg::rendering::css_shape_rendering::parse,
    ),
    ("stop-color", svg::paint::css_stop_color::parse),
    ("stop-opacity", svg::paint::css_stop_opacity::parse),
    ("stroke", svg::paint::css_stroke::parse),
    ("stroke-dasharray", svg::paint::css_stroke_dasharray::parse),
    (
        "stroke-dashoffset",
        svg::paint::css_stroke_dashoffset::parse,
    ),
    ("stroke-linecap", svg::paint::css_stroke_linecap::parse),
    ("stroke-linejoin", svg::paint::css_stroke_linejoin::parse),
    (
        "stroke-miterlimit",
        svg::paint::css_stroke_miterlimit::parse,
    ),
    ("stroke-opacity", svg::paint::css_stroke_opacity::parse),
    ("stroke-width", svg::paint::css_stroke_width::parse),
    ("text-anchor", svg::text::css_text_anchor::parse),
    ("text-rendering", svg::rendering::css_text_rendering::parse),
];
