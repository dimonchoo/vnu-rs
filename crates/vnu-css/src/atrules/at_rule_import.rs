//! `org.w3c.css.atrules.css.AtRuleImport`.

use std::fmt;

use super::{AtRuleLayer, AtRuleMedia};

#[derive(Clone, Debug, PartialEq)]
pub struct AtRuleImport {
    pub is_url: bool,
    pub linkname: String,
    pub layer: Option<AtRuleLayer>,
    pub media: Option<AtRuleMedia>,
}

impl AtRuleImport {
    /// `new AtRuleImport(linkname, is_url, layer, media)`.
    pub fn new(
        linkname: &str,
        is_url: bool,
        layer: Option<AtRuleLayer>,
        media: Option<AtRuleMedia>,
    ) -> AtRuleImport {
        AtRuleImport {
            is_url,
            linkname: linkname.to_string(),
            layer,
            media,
        }
    }

    pub fn get_linkname(&self) -> &str {
        &self.linkname
    }

    pub fn get_media(&self) -> Option<&AtRuleMedia> {
        self.media.as_ref()
    }
}

impl fmt::Display for AtRuleImport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("@import ")?;
        if self.is_url {
            write!(f, "url('{}')", self.linkname)?;
        } else {
            write!(f, "\"{}\"", self.linkname)?;
        }
        if let Some(layer) = &self.layer {
            write!(f, " {}", layer.get_name_string())?;
        }
        if let Some(media) = &self.media {
            write!(f, " {}", media.get_value_string())?;
        }
        f.write_str(";")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display() {
        let mut errors = Vec::new();
        let mut media = AtRuleMedia::new();
        media.add_media(None, Some("print"), &mut errors).unwrap();
        let rule = AtRuleImport::new("a.css", true, None, Some(media));
        assert_eq!(rule.to_string(), "@import url('a.css') print;");
        let rule = AtRuleImport::new("b.css", false, Some(AtRuleLayer::new()), None);
        assert_eq!(rule.to_string(), "@import \"b.css\" layer(null);");
    }
}
