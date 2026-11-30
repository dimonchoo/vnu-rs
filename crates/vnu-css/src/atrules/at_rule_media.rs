//! `org.w3c.css.atrules.css.AtRuleMedia` with its `css3` subclass folded in.

use std::fmt;

use super::media::{Media, MediaFeature};
use crate::util::InvalidParam;

/// CSS3 media types.
const MEDIA_TYPE: [&str; 3] = ["all", "print", "screen"];

/// Media types Media Queries 4 deprecates: accepted, with an error.
const DEPRECATED_MEDIA: [&str; 8] = [
    "aural",
    "braille",
    "embossed",
    "handheld",
    "projection",
    "speech",
    "tty",
    "tv",
];

/// `@media` and the media list of `@import`: a list of media queries.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AtRuleMedia {
    pub all_media: Vec<Media>,
}

impl AtRuleMedia {
    pub fn new() -> AtRuleMedia {
        AtRuleMedia::default()
    }

    /// `addMedia(restrictor, medium, ac)`: start a media query. `restrictor`
    /// is `not` or `only` (any case). A `None` medium starts a query without
    /// a media type. A deprecated medium pushes `deprecatedmedia` to `errors`
    /// and drops the restrictor; an unknown one fails with `media`.
    pub fn add_media(
        &mut self,
        restrictor: Option<&str>,
        medium: Option<&str>,
        errors: &mut Vec<InvalidParam>,
    ) -> Result<(), InvalidParam> {
        let mut media = Media::new();
        if let Some(r) = restrictor {
            if r.eq_ignore_ascii_case("not") {
                media.set_not(true);
            } else if r.eq_ignore_ascii_case("only") {
                media.set_only(true);
            }
        }
        let Some(medium) = medium else {
            self.all_media.push(media);
            return Ok(());
        };
        let medium = medium.to_lowercase();
        if let Some(s) = MEDIA_TYPE.iter().find(|s| **s == medium) {
            media.set_media(s);
            self.all_media.push(media);
            return Ok(());
        }
        if let Some(s) = DEPRECATED_MEDIA.iter().find(|s| **s == medium) {
            errors.push(InvalidParam::new("deprecatedmedia", &[&medium]));
            self.all_media.push(Media::with_media(s));
            return Ok(());
        }
        Err(InvalidParam::new("media", &[&medium]))
    }

    /// `addMedia(Media)`: append an already built media query.
    pub fn add_media_query(&mut self, m: Media) {
        self.all_media.push(m);
    }

    /// `removeLastMedia()`.
    pub fn remove_last_media(&mut self) {
        self.all_media.pop();
    }

    /// `addMediaFeature(feature, ac)`: add to the last media query, starting
    /// one if there is none.
    pub fn add_media_feature(&mut self, feature: MediaFeature) {
        if self.all_media.is_empty() {
            self.all_media.push(Media::new());
        }
        if let Some(latest) = self.all_media.last_mut() {
            latest.add_feature(feature);
        }
    }

    /// `getMediaList()`.
    pub fn get_media_list(&self) -> &[Media] {
        &self.all_media
    }

    /// `getCurrentMedia()`: the media type of the last query.
    pub fn get_current_media(&self) -> Option<&str> {
        self.all_media.last().and_then(|m| m.get_media())
    }

    /// `getValueString()`: the queries joined by `", "`.
    pub fn get_value_string(&self) -> String {
        let parts: Vec<String> = self.all_media.iter().map(|m| m.to_string()).collect();
        parts.join(", ")
    }

    /// `isEmpty()`.
    pub fn is_empty(&self) -> bool {
        false
    }
}

impl fmt::Display for AtRuleMedia {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "@media {}", self.get_value_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_types() {
        let mut errors = Vec::new();
        let mut rule = AtRuleMedia::new();
        rule.add_media(Some("ONLY"), Some("Screen"), &mut errors)
            .unwrap();
        rule.add_media(Some("not"), Some("print"), &mut errors)
            .unwrap();
        rule.add_media(None, None, &mut errors).unwrap();
        assert!(errors.is_empty());
        assert_eq!(rule.get_current_media(), None);
        assert_eq!(rule.to_string(), "@media only screen, not print, null");
    }

    #[test]
    fn deprecated_media_is_an_error_but_kept() {
        let mut errors = Vec::new();
        let mut rule = AtRuleMedia::new();
        rule.add_media(Some("not"), Some("TV"), &mut errors)
            .unwrap();
        assert_eq!(errors[0].message, "The media “tv” has been deprecated");
        assert_eq!(rule.to_string(), "@media tv");
    }

    #[test]
    fn unknown_media() {
        let mut errors = Vec::new();
        let mut rule = AtRuleMedia::new();
        let err = rule.add_media(None, Some("Foo"), &mut errors).unwrap_err();
        // v.Nu prints it with a trailing `.` (the parser's report adds it).
        assert_eq!(err.message, "unrecognized media “foo”");
        assert!(rule.get_media_list().is_empty());
    }

    #[test]
    fn feature_starts_a_query() {
        let mut rule = AtRuleMedia::new();
        rule.add_media_feature(MediaFeature::new("color"));
        let mut f = MediaFeature::new("hover");
        f.set_combinator(Some("and"));
        rule.add_media_feature(f);
        assert_eq!(rule.to_string(), "@media  (color) and (hover)");
        rule.remove_last_media();
        assert_eq!(rule.to_string(), "@media ");
    }
}
