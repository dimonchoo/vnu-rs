use crate::context::{ElementContext, ValidationContext};
use crate::rule::Rule;
use vnu_core::VNuMessage;

#[derive(Default)]
pub struct HyperlinksRule;

impl Rule for HyperlinksRule {
    fn skips_template_contents(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "hyperlinks"
    }

    fn on_start_tag(&mut self, ctx: &ValidationContext, tag: &ElementContext) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        let name_lower = tag.name.to_ascii_lowercase();
        // The schema checks everything else on links; the "map" ancestor is
        // an Assertions check.
        if name_lower == "area" && !ctx.is_descendant_of("map") {
            msgs.push(VNuMessage::error(
                "The “area” element must have a “map” ancestor.",
                tag.line,
                tag.col,
            ));
        }
        msgs
    }
}
