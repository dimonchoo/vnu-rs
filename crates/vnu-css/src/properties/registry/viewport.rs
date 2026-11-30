//! `@viewport` descriptors.

use crate::properties::PropertyFn;
use crate::properties::css3;

/// Key and parser, sorted by key.
pub(super) static PROPERTIES: &[(&str, PropertyFn)] = &[
    ("@viewport.height", css3::viewport::css_height::parse),
    (
        "@viewport.max-height",
        css3::viewport::css_max_height::parse,
    ),
    ("@viewport.max-width", css3::viewport::css_max_width::parse),
    ("@viewport.max-zoom", css3::viewport::css_max_zoom::parse),
    (
        "@viewport.min-height",
        css3::viewport::css_min_height::parse,
    ),
    ("@viewport.min-width", css3::viewport::css_min_width::parse),
    ("@viewport.min-zoom", css3::viewport::css_min_zoom::parse),
    (
        "@viewport.orientation",
        css3::viewport::css_orientation::parse,
    ),
    ("@viewport.user-zoom", css3::viewport::css_user_zoom::parse),
    ("@viewport.width", css3::viewport::css_width::parse),
    ("@viewport.zoom", css3::viewport::css_zoom::parse),
];
