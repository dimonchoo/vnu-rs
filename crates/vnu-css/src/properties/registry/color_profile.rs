//! `@color-profile` descriptors.

use crate::properties::PropertyFn;
use crate::properties::svg;

/// Key and parser, sorted by key.
pub(super) static PROPERTIES: &[(&str, PropertyFn)] = &[
    ("@color-profile.name", svg::colorprofile::css_name::parse),
    (
        "@color-profile.rendering-intent",
        svg::colorprofile::css_rendering_intent::parse,
    ),
    ("@color-profile.src", svg::colorprofile::css_src::parse),
];
