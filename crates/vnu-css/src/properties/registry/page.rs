//! `@page` descriptors (`CSS3.page.atrule`).

use crate::properties::PropertyFn;
use crate::properties::{css3, paged};

/// Key and parser, sorted by key.
pub(super) static PROPERTIES: &[(&str, PropertyFn)] = &[
    ("@page.background", css3::background::css_background::parse),
    (
        "@page.background-attachment",
        css3::background::css_background_attachment::parse,
    ),
    (
        "@page.background-color",
        css3::background::css_background_color::parse,
    ),
    (
        "@page.background-image",
        css3::background::css_background_image::parse,
    ),
    (
        "@page.background-position",
        css3::background::css_background_position::parse,
    ),
    (
        "@page.background-repeat",
        css3::background::css_background_repeat::parse,
    ),
    ("@page.border", css3::border::css_border::parse),
    (
        "@page.border-bottom",
        css3::border::side::bottom::css_border_bottom::parse,
    ),
    (
        "@page.border-bottom-color",
        css3::border::side::bottom::css_border_bottom_color::parse,
    ),
    (
        "@page.border-bottom-style",
        css3::border::side::bottom::css_border_bottom_style::parse,
    ),
    (
        "@page.border-bottom-width",
        css3::border::side::bottom::css_border_bottom_width::parse,
    ),
    ("@page.border-color", css3::border::css_border_color::parse),
    (
        "@page.border-left",
        css3::border::side::left::css_border_left::parse,
    ),
    (
        "@page.border-left-color",
        css3::border::side::left::css_border_left_color::parse,
    ),
    (
        "@page.border-left-style",
        css3::border::side::left::css_border_left_style::parse,
    ),
    (
        "@page.border-left-width",
        css3::border::side::left::css_border_left_width::parse,
    ),
    (
        "@page.border-right",
        css3::border::side::right::css_border_right::parse,
    ),
    (
        "@page.border-right-color",
        css3::border::side::right::css_border_right_color::parse,
    ),
    (
        "@page.border-right-style",
        css3::border::side::right::css_border_right_style::parse,
    ),
    (
        "@page.border-right-width",
        css3::border::side::right::css_border_right_width::parse,
    ),
    ("@page.border-style", css3::border::css_border_style::parse),
    (
        "@page.border-top",
        css3::border::side::top::css_border_top::parse,
    ),
    (
        "@page.border-top-color",
        css3::border::side::top::css_border_top_color::parse,
    ),
    (
        "@page.border-top-style",
        css3::border::side::top::css_border_top_style::parse,
    ),
    (
        "@page.border-top-width",
        css3::border::side::top::css_border_top_width::parse,
    ),
    ("@page.border-width", css3::border::css_border_width::parse),
    ("@page.color", css3::color::css_color::parse),
    ("@page.content", css3::content::css_content::parse),
    (
        "@page.counter-increment",
        css3::content::css_counter_increment::parse,
    ),
    (
        "@page.counter-reset",
        css3::content::css_counter_reset::parse,
    ),
    ("@page.direction", css3::writing::css_direction::parse),
    ("@page.font", css3::font::css_font::parse),
    ("@page.font-family", css3::font::css_font_family::parse),
    ("@page.font-size", css3::font::css_font_size::parse),
    ("@page.font-style", css3::font::css_font_style::parse),
    (
        "@page.font-variant",
        css3::font::variant::css_font_variant::parse,
    ),
    ("@page.font-weight", css3::font::css_font_weight::parse),
    ("@page.height", css3::box_model::sizing::css_height::parse),
    (
        "@page.letter-spacing",
        css3::text::spacing::css_letter_spacing::parse,
    ),
    ("@page.line-height", css3::inline::css_line_height::parse),
    ("@page.margin", css3::box_model::margin::css_margin::parse),
    (
        "@page.margin-bottom",
        css3::box_model::margin::css_margin_bottom::parse,
    ),
    (
        "@page.margin-left",
        css3::box_model::margin::css_margin_left::parse,
    ),
    (
        "@page.margin-right",
        css3::box_model::margin::css_margin_right::parse,
    ),
    (
        "@page.margin-top",
        css3::box_model::margin::css_margin_top::parse,
    ),
    ("@page.marks", css3::page::css_marks::parse),
    (
        "@page.max-height",
        css3::box_model::sizing::css_max_height::parse,
    ),
    (
        "@page.max-width",
        css3::box_model::sizing::css_max_width::parse,
    ),
    (
        "@page.min-height",
        css3::box_model::sizing::css_min_height::parse,
    ),
    (
        "@page.min-width",
        css3::box_model::sizing::css_min_width::parse,
    ),
    ("@page.outline", css3::outline::css_outline::parse),
    (
        "@page.outline-color",
        css3::outline::css_outline_color::parse,
    ),
    (
        "@page.outline-style",
        css3::outline::css_outline_style::parse,
    ),
    (
        "@page.outline-width",
        css3::outline::css_outline_width::parse,
    ),
    ("@page.overflow", css3::overflow::css_overflow::parse),
    (
        "@page.padding",
        css3::box_model::padding::css_padding::parse,
    ),
    (
        "@page.padding-bottom",
        css3::box_model::padding::css_padding_bottom::parse,
    ),
    (
        "@page.padding-left",
        css3::box_model::padding::css_padding_left::parse,
    ),
    (
        "@page.padding-right",
        css3::box_model::padding::css_padding_right::parse,
    ),
    (
        "@page.padding-top",
        css3::box_model::padding::css_padding_top::parse,
    ),
    ("@page.page", paged::page::parse),
    ("@page.quotes", css3::content::css_quotes::parse),
    ("@page.size", css3::page::css_size::parse),
    ("@page.text-align", css3::text::css_text_align::parse),
    (
        "@page.text-decoration",
        css3::text::decoration::css_text_decoration::parse,
    ),
    ("@page.text-indent", css3::text::css_text_indent::parse),
    (
        "@page.text-transform",
        css3::text::css_text_transform::parse,
    ),
    ("@page.unicode-bidi", css3::writing::css_unicode_bidi::parse),
    (
        "@page.vertical-align",
        css3::inline::css_vertical_align::parse,
    ),
    ("@page.visibility", css3::display::css_visibility::parse),
    (
        "@page.white-space",
        css3::text::wrap::css_white_space::parse,
    ),
    ("@page.width", css3::box_model::sizing::css_width::parse),
    (
        "@page.word-spacing",
        css3::text::spacing::css_word_spacing::parse,
    ),
    ("@page.z-index", css3::position::css_z_index::parse),
];
