//! `org.w3c.css.atrules.css.media.MediaFeature` and `MediaRangeFeature`.
//!
//! One struct for both: `range` is true for features that extend
//! `MediaRangeFeature`. Values are kept as their printed text (Java
//! `CssValue.toString()`), which is all the at-rule needs once the feature is
//! checked.

use std::fmt;

use crate::util::InvalidParam;

#[derive(Clone, Debug, PartialEq)]
pub struct MediaFeature {
    /// `getFeatureName()`, without a `min-`/`max-` prefix.
    pub name: String,
    /// `value.toString()`, `None` for a feature with no value.
    pub value: Option<String>,
    pub combinator: Option<String>,
    /// True for `MediaRangeFeature`s.
    pub range: bool,
    pub other_value: Option<String>,
    pub comparator: Option<String>,
    pub other_comparator: Option<String>,
    /// `min` or `max`.
    pub modifier: Option<String>,
    pub comparator_name_first: bool,
}

impl MediaFeature {
    /// A feature that is not a range feature.
    pub fn new(name: &str) -> MediaFeature {
        MediaFeature {
            name: name.to_string(),
            value: None,
            combinator: None,
            range: false,
            other_value: None,
            comparator: None,
            other_comparator: None,
            modifier: None,
            comparator_name_first: true,
        }
    }

    /// A `MediaRangeFeature`.
    pub fn new_range(name: &str) -> MediaFeature {
        MediaFeature {
            range: true,
            ..MediaFeature::new(name)
        }
    }

    pub fn get_feature_name(&self) -> &str {
        &self.name
    }

    pub fn set_combinator(&mut self, combinator: Option<&str>) {
        self.combinator = combinator.map(str::to_string);
    }

    pub fn get_combinator(&self) -> Option<&str> {
        self.combinator.as_deref()
    }

    /// `MediaRangeFeature.setModifier`.
    pub fn set_modifier(&mut self, modifier: Option<&str>) {
        self.modifier = modifier.map(str::to_string);
    }

    /// The grammar sets `comparatorNameFirst` for `(width > 10px)` vs
    /// `(10px < width)`.
    pub fn set_comparator_name_first(&mut self, name_first: bool) {
        self.comparator_name_first = name_first;
    }

    /// `reportDeprecatedMediaFeature(ac, modifier)`: pushes
    /// `deprecatedmediafeature` for `modifier-name` or `name`.
    pub fn report_deprecated_media_feature(
        &self,
        modifier: Option<&str>,
        errors: &mut Vec<InvalidParam>,
    ) {
        let feature = match modifier {
            Some(m) => format!("{m}-{}", self.name),
            None => self.name.clone(),
        };
        errors.push(InvalidParam::new("deprecatedmediafeature", &[&feature]));
    }
}

impl fmt::Display for MediaFeature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = &self.name;
        let Some(value) = &self.value else {
            return f.write_str(name);
        };
        if !self.range {
            return write!(f, "{name}: {value}");
        }
        let other = super::super::or_null(&self.other_value);
        match (&self.modifier, &self.comparator, &self.other_comparator) {
            (Some(m), _, _) => write!(f, "{m}-{name}: {value}"),
            (None, Some(c), None) if self.comparator_name_first => {
                write!(f, "{name} {c} {value}")
            }
            (None, Some(c), None) => write!(f, "{value} {c} {name}"),
            (None, Some(c), Some(c2)) => write!(f, "{value} {c} {name} {c2} {other}"),
            (None, None, _) => write!(f, "{name}: {value}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display() {
        let mut f = MediaFeature::new("hover");
        assert_eq!(f.to_string(), "hover");
        f.value = Some("none".into());
        assert_eq!(f.to_string(), "hover: none");

        let mut r = MediaFeature::new_range("width");
        r.value = Some("10px".into());
        assert_eq!(r.to_string(), "width: 10px");
        r.comparator = Some(">".into());
        assert_eq!(r.to_string(), "width > 10px");
        r.set_comparator_name_first(false);
        assert_eq!(r.to_string(), "10px > width");
        r.other_comparator = Some(">".into());
        r.other_value = Some("5px".into());
        assert_eq!(r.to_string(), "10px > width > 5px");
        r.set_modifier(Some("min"));
        assert_eq!(r.to_string(), "min-width: 10px");
    }

    #[test]
    fn deprecated_feature() {
        let mut errors = Vec::new();
        let f = MediaFeature::new_range("device-width");
        f.report_deprecated_media_feature(Some("max"), &mut errors);
        f.report_deprecated_media_feature(None, &mut errors);
        assert_eq!(
            errors[0].message,
            "Deprecated media feature “max-device-width”. For guidance, see the Deprecated \
             Media Features section in the current Media Queries specification."
        );
        assert_eq!(errors[1].error_type, "deprecatedmediafeature");
    }
}
