//! The property table of the `css3svg` profile (`CSS3Properties`,
//! `CSS3.page.atrule` and `CSS3SVGProperties`), generated from the Java
//! property files.
//!
//! Keys are `name` for plain properties and `@keyword.name` for at-rule
//! descriptors; each table holds one group and is sorted by key.

use super::PropertyFn;

mod color_profile;
mod counter_style;
mod css3;
mod font_face;
mod font_feature_values;
mod font_palette_values;
mod other_profiles;
mod page;
mod position_try;
mod svg;
mod viewport;

type Table = &'static [(&'static str, PropertyFn)];

/// The descriptor table of an at-rule keyword such as `@page`.
fn at_rule_table(at_rule: &str) -> Option<Table> {
    Some(match at_rule {
        "@color-profile" => color_profile::PROPERTIES,
        "@counter-style" => counter_style::PROPERTIES,
        "@font-face" => font_face::PROPERTIES,
        "@font-feature-values" => font_feature_values::PROPERTIES,
        "@font-palette-values" => font_palette_values::PROPERTIES,
        "@page" => page::PROPERTIES,
        "@position-try" => position_try::PROPERTIES,
        "@viewport" => viewport::PROPERTIES,
        _ => return None,
    })
}

fn find(table: Table, key: &str) -> Option<PropertyFn> {
    table
        .binary_search_by(|(k, _)| (*k).cmp(key))
        .ok()
        .map(|i| table[i].1)
}

/// `PropertiesLoader.getProfile("css3svg").getProperty(key)`: `None` when
/// the key is unknown.
pub fn lookup(key: &str) -> Option<PropertyFn> {
    match key.split_once('.') {
        Some((at_rule, _)) if key.starts_with('@') => find(at_rule_table(at_rule)?, key),
        _ => find(css3::PROPERTIES, key).or_else(|| find(svg::PROPERTIES, key)),
    }
}

/// The other CSS profiles that define `name`, e.g. `[css2, css21]`, for the
/// `noexistence` error.
pub fn other_profiles(name: &str) -> Option<&'static str> {
    let table = other_profiles::OTHER_PROFILES;
    table
        .binary_search_by(|(k, _)| (*k).cmp(name))
        .ok()
        .map(|i| table[i].1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLES: &[Table] = &[
        css3::PROPERTIES,
        svg::PROPERTIES,
        color_profile::PROPERTIES,
        counter_style::PROPERTIES,
        font_face::PROPERTIES,
        font_feature_values::PROPERTIES,
        font_palette_values::PROPERTIES,
        page::PROPERTIES,
        position_try::PROPERTIES,
        viewport::PROPERTIES,
    ];

    #[test]
    fn tables_are_sorted() {
        for table in TABLES {
            assert!(table.windows(2).all(|w| w[0].0 < w[1].0));
        }
        let profiles = other_profiles::OTHER_PROFILES;
        assert!(profiles.windows(2).all(|w| w[0].0 < w[1].0));
    }

    #[test]
    fn every_key_is_found_in_its_table() {
        for table in TABLES {
            for (key, _) in *table {
                assert!(lookup(key).is_some(), "{key}");
            }
        }
        assert!(lookup("@page").is_none());
        assert!(lookup("@unknown.color").is_none());
    }

    #[test]
    fn lookups() {
        assert!(lookup("color").is_some());
        assert!(lookup("@font-face.src").is_some());
        assert!(lookup("colour").is_none());
        assert!(lookup("fill").is_some());
        assert_eq!(other_profiles("marker-offset"), Some("[css2]"));
    }
}
