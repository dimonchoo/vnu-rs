//! `org.w3c.css.atrules.css.media.Media`: one media query.

use std::fmt;

use super::MediaFeature;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Media {
    pub only: bool,
    pub not: bool,
    pub media: Option<String>,
    pub features: Option<Vec<MediaFeature>>,
}

impl Media {
    pub fn new() -> Media {
        Media::default()
    }

    /// `new Media(media)`.
    pub fn with_media(media: &str) -> Media {
        Media {
            media: Some(media.to_string()),
            ..Media::default()
        }
    }

    pub fn set_only(&mut self, only: bool) {
        self.only = only;
    }

    /// `getOnly()`: Java returns `not` here; kept.
    pub fn get_only(&self) -> bool {
        self.not
    }

    pub fn set_not(&mut self, not: bool) {
        self.not = not;
    }

    pub fn get_not(&self) -> bool {
        self.not
    }

    pub fn set_media(&mut self, media: &str) {
        self.media = Some(media.to_string());
    }

    pub fn get_media(&self) -> Option<&str> {
        self.media.as_deref()
    }

    pub fn add_feature(&mut self, mf: MediaFeature) {
        self.features.get_or_insert_with(Vec::new).push(mf);
    }
}

impl fmt::Display for Media {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.only && !self.not && self.features.is_none() {
            return f.write_str(super::super::or_null(&self.media));
        }
        if self.only {
            f.write_str("only ")?;
        } else if self.not {
            f.write_str("not ")?;
        }
        if let Some(media) = &self.media {
            f.write_str(media)?;
        }
        for mf in self.features.iter().flatten() {
            if let Some(combinator) = mf.get_combinator() {
                write!(f, " {combinator}")?;
            }
            write!(f, " ({mf})")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display() {
        assert_eq!(Media::new().to_string(), "null");
        assert_eq!(Media::with_media("print").to_string(), "print");
        let mut m = Media::with_media("screen");
        m.set_not(true);
        assert!(m.get_only());
        let mut feature = MediaFeature::new("color");
        feature.set_combinator(Some("and"));
        m.add_feature(feature);
        assert_eq!(m.to_string(), "not screen and (color)");
    }
}
