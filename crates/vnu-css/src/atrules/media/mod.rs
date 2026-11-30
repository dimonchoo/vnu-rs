//! `org.w3c.css.atrules.css.media` and the `css3.media` features.

mod factory;
#[allow(clippy::module_inception)]
mod media;
mod media_feature;

pub use factory::{CLASS_CAST, create_media_feature};
pub use media::Media;
pub use media_feature::MediaFeature;
