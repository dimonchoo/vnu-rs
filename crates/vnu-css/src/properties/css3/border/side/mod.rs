//! Physical side borders.

pub mod bottom;
pub mod left;
pub mod right;
pub mod top;

// Every property module stays reachable at its flat path through these
// re-exports.
pub use bottom::*;
pub use left::*;
pub use right::*;
pub use top::*;
