//! Assertions.java: the summary of a `details` element (its first `summary`
//! child) must not carry `role` or a non-global ARIA attribute.

use crate::context::{ElementContext, ValidationContext};
use std::collections::HashSet;
use vnu_core::VNuMessage;

/// Java `ARIA_GLOBAL_ATTRIBUTES`, sorted (Java binary-searches it).
const ARIA_GLOBAL_ATTRIBUTES: &[&str] = &[
    "aria-atomic",
    "aria-braillelabel",
    "aria-brailleroledescription",
    "aria-busy",
    "aria-controls",
    "aria-current",
    "aria-describedby",
    "aria-description",
    "aria-details",
    "aria-disabled",
    "aria-errormessage",
    "aria-flowto",
    "aria-haspopup",
    "aria-hidden",
    "aria-invalid",
    "aria-keyshortcuts",
    "aria-label",
    "aria-labelledby",
    "aria-live",
    "aria-owns",
    "aria-relevant",
    "aria-roledescription",
];

/// The `details` elements (by start-tag line and column) that already have an
/// HTML `summary` child: Java's `collectedChildren`.
#[derive(Default)]
pub struct SummaryState {
    details_with_summary: HashSet<(usize, usize)>,
}

impl SummaryState {
    /// Whether `tag` (an HTML element not yet pushed) is the first `summary`
    /// child of its `details` parent, recording it.
    pub fn is_details_summary(&mut self, ctx: &ValidationContext, tag: &ElementContext) -> bool {
        if tag.name != "summary" {
            return false;
        }
        match ctx.parent() {
            Some(parent) if parent.name == "details" => {
                self.details_with_summary.insert((parent.line, parent.col))
            }
            _ => false,
        }
    }
}

/// One error per `role` or non-global ARIA attribute (except `aria-haspopup`
/// and `aria-disabled`) of a details summary, in attribute order.
pub fn validate_details_summary(tag: &ElementContext, msgs: &mut Vec<VNuMessage>) {
    for (name, _) in tag.attrs.iter() {
        let name = name.as_str();
        let reported = name == "role"
            || (name.starts_with("aria-")
                && ARIA_GLOBAL_ATTRIBUTES.binary_search(&name).is_err()
                && name != "aria-haspopup"
                && name != "aria-disabled");
        if reported {
            msgs.push(VNuMessage::error(
                format!(
                    "The “{name}” attribute must not be used on any “summary” element that is a summary for its parent “details” element."
                ),
                tag.line,
                tag.col,
            ));
        }
    }
}
