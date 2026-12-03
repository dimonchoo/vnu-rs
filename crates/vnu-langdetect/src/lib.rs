//! Port of the Cybozu Labs `langdetect` library (Nakatani Shuyo, Apache License 2.0)
//! as the Nu Html Checker uses it: the 116 profiles it ships, the n-gram
//! normalization, and `java.util.Random` so a seed gives Java's exact results.

mod detector;
mod java_random;
mod key;
mod ngram;
mod profiles;

mod tables {
    include!(concat!(env!("OUT_DIR"), "/tables.rs"));
}

pub use detector::Detector;

/// A detected language tag, as in the profile list, and its probability.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Language {
    pub tag: &'static str,
    pub prob: f64,
}

/// The text has no known n-gram (Java `LangDetectException`, "no features in text").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoFeatures;

impl std::fmt::Display for NoFeatures {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("no features in text")
    }
}

impl std::error::Error for NoFeatures {}
