//! CSS properties of the `css3svg` profile.

use crate::util::{ApplContext, InvalidParam};
use crate::values::CssExpression;

pub mod common;
pub mod css3;
pub mod factory;
pub mod paged;
pub mod registry;
pub mod svg;

/// Java property constructor `(ApplContext, CssExpression, boolean check)`.
pub type PropertyFn = fn(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam>;
