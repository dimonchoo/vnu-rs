//! v.Nu's `MediaQuery` datatype: the CSS validator parses `@media <value> {}`
//! and the first error it reports is the message.

const DEPRECATED_MEDIA_TYPES: &[&str] = &[
    "aural",
    "braille",
    "embossed",
    "handheld",
    "projection",
    "speech",
    "tty",
    "tv",
];
const DEPRECATED_FEATURES: &[&str] = &["device-width", "device-height", "device-aspect-ratio"];

/// The error message for a media query list, or `None` when it is valid.
pub fn media_query_list_error(val: &str) -> Option<String> {
    vnu_css::check_media_query(val).or_else(|| deprecated_media(val))
}

/// `AtRuleMedia.addMedia` and `MediaFeature.reportDeprecatedMediaFeature`
/// add these to the frame; `vnu_css` does not keep them, so the query has no
/// other error when this runs.
fn deprecated_media(val: &str) -> Option<String> {
    let lower = val.to_ascii_lowercase();
    for query in lower.split(',') {
        let query = query.trim_start();
        let query = ["not ", "only "]
            .iter()
            .find_map(|r| query.strip_prefix(r))
            .unwrap_or(query);
        let media = query.split([' ', '\t', '\n', '(']).next().unwrap_or("");
        if DEPRECATED_MEDIA_TYPES.contains(&media) {
            return Some(format!("The media “{media}” has been deprecated"));
        }
        for feature in query.split('(').skip(1) {
            let name = feature.split([':', ')']).next().unwrap_or("").trim();
            let base = name.trim_start_matches("min-").trim_start_matches("max-");
            if DEPRECATED_FEATURES.contains(&base) {
                return Some(format!(
                    "Deprecated media feature “{name}”. For guidance, see the Deprecated \
                     Media Features section in the current Media Queries specification."
                ));
            }
        }
    }
    None
}
