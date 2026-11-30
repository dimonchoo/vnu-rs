pub mod colorprofile;
pub mod css_clip_path;
pub mod css_clip_rule;
pub mod css_enable_background;
pub mod css_pointer_events;
pub mod marker;
pub mod mask;
pub mod paint;
pub mod rendering;
pub mod text;

// Every property module stays reachable at its flat path
// (`properties::svg::css_foo`) through these re-exports.
pub use marker::*;
pub use mask::*;
pub use paint::*;
pub use rendering::*;
pub use text::*;
