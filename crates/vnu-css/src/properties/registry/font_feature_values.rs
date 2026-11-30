//! `@font-feature-values` descriptors.

use crate::properties::PropertyFn;
use crate::properties::css3;

/// Key and parser, sorted by key.
pub(super) static PROPERTIES: &[(&str, PropertyFn)] = &[
    (
        "@font-feature-values.*catchall*",
        css3::fontfeaturevalues::css_catchall_property::parse,
    ),
    (
        "@font-feature-values.font-display",
        css3::fontfeaturevalues::css_font_display::parse,
    ),
];
