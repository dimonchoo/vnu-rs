use crate::context::{ElementContext, ValidationContext};
use crate::rule::Rule;
use crate::treebuilder::Ns;
use vnu_core::VNuMessage;

/// `UncheckedSubtreeWarner`, for documents the HTML parser built. Its RDF,
/// OpenMath and Inkscape warnings need elements or attributes in those
/// namespaces, which that parser never creates, so only the SVG version check
/// applies. It is not a schema check: it sees `template` contents too.
#[derive(Default)]
pub struct UncheckedSubtreeRule {
    warned_about_svg_version: bool,
}

impl Rule for UncheckedSubtreeRule {
    fn name(&self) -> &'static str {
        "unchecked-subtree"
    }

    fn reset(&mut self) {
        self.warned_about_svg_version = false;
    }

    fn interested_in_start_tag(&self, tag: &ElementContext) -> bool {
        !self.warned_about_svg_version && tag.ns == Some(Ns::Svg)
    }

    fn on_start_tag(&mut self, _ctx: &ValidationContext, tag: &ElementContext) -> Vec<VNuMessage> {
        if !matches!(tag.get_attr("version"), Some("1.0" | "1.2")) {
            return vec![];
        }
        self.warned_about_svg_version = true;
        vec![VNuMessage::warning(
            "Unsupported SVG version specified. This validator only supports SVG 1.1. The recommended way to suppress this warning is to remove the “version” attribute altogether.",
            tag.line,
            tag.col,
        )]
    }
}
